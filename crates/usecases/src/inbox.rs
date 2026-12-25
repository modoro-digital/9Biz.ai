//! M03-M05 orchestration for one workspace: verified inbound, agent route,
//! model intent, policy price, human approval and delivery receipts.
//!
//! The inbox holds conversation state in memory for the local slice. A
//! durable store can replace `threads` later without changing the boundaries:
//! permissions come from M01, prices from `Tool` + M07 policy, and every
//! customer message leaves through `Channel`.
use ninebiz_domain::{
    Fault, Result,
    agent::{self, Agent, Binding, Intent, SessionKey},
    care::{Case, Owner, Reason},
    identity::Role,
    knowledge::{History, Rule},
    tools::{self, Delivery, Draft, PluginSpec, Receipt, Revisions},
};
use ninebiz_ports::integrations::{Channel, Model, Tool};
use std::collections::{BTreeSet, HashMap};

pub const CAP_CATALOG: &str = "catalog.read";
pub const CAP_SEND: &str = "channel.send";
pub const CAP_OVER_LIMIT: &str = "channel.send.discount_over_limit";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Replied {
        action_id: String,
        text: String,
        amount_vnd: u64,
    },
    Uncertain {
        action_id: String,
    },
    DeliveryFailed {
        action_id: String,
    },
    NeedsApproval {
        action_id: String,
        case_revision: u64,
        text: String,
        amount_vnd: u64,
    },
    HandedOver {
        case_revision: u64,
        reason: Reason,
    },
    Blocked {
        action_id: String,
    },
    Deferred,
    Duplicate,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub action_id: Option<String>,
    pub case_revision: u64,
    pub approved: bool,
    pub text: Option<String>,
    pub amount_vnd: Option<u64>,
}

#[derive(Clone, Debug)]
struct PendingProposal {
    action_id: String,
    text: String,
    amount_vnd: u64,
    agent_revision: u32,
    binding_revision: u32,
    knowledge_revision: u32,
    policy_revision: u32,
}

#[derive(Clone, Debug)]
struct DecisionRecord {
    key: SessionKey,
    expected: u64,
    approve: bool,
    result: Decision,
}

struct Thread {
    case: Case,
    seen: BTreeSet<String>,
    drafts: HashMap<String, Draft>,
    deliveries: HashMap<String, Delivery>,
    /// Action currently sending or unresolved. Blocks a second customer reply.
    active: Option<String>,
    pending: Option<PendingProposal>,
}

impl Thread {
    fn new() -> Self {
        Self {
            case: Case::default(),
            seen: BTreeSet::new(),
            drafts: HashMap::new(),
            deliveries: HashMap::new(),
            active: None,
            pending: None,
        }
    }
}

/// Fixed setup for an in-memory workspace inbox. Routes, installed agents,
/// policy history and plugin manifests are assembled once by the caller.
pub struct InboxSetup {
    pub channel_plugin: PluginSpec,
    pub catalog_plugin: PluginSpec,
    pub routes: Vec<Binding>,
    pub agents: Vec<Agent>,
    pub history: History,
}

pub struct Inbox<C, M, T> {
    channel: C,
    model: M,
    tool: T,
    channel_plugin: PluginSpec,
    catalog_plugin: PluginSpec,
    routes: Vec<Binding>,
    agents: HashMap<String, Agent>,
    history: History,
    threads: HashMap<SessionKey, Thread>,
    decisions: HashMap<String, DecisionRecord>,
    next_action: u64,
}

impl<C, M, T> Inbox<C, M, T>
where
    C: Channel,
    M: Model,
    T: Tool,
{
    pub fn new(channel: C, model: M, tool: T, setup: InboxSetup) -> Self {
        Self {
            channel,
            model,
            tool,
            channel_plugin: setup.channel_plugin,
            catalog_plugin: setup.catalog_plugin,
            routes: setup.routes,
            agents: setup
                .agents
                .into_iter()
                .map(|a| (a.spec.id.clone(), a))
                .collect(),
            history: setup.history,
            threads: HashMap::new(),
            decisions: HashMap::new(),
            next_action: 0,
        }
    }

    pub fn publish_rules(&mut self, actor: Role, rules: Vec<Rule>) -> Result<u32> {
        self.history.publish(actor, rules)
    }

    pub fn owner(&self, key: &SessionKey) -> Option<(Owner, u64)> {
        self.threads
            .get(key)
            .map(|t| (t.case.owner().clone(), t.case.revision()))
    }

    pub fn active_action(&self, key: &SessionKey) -> Option<&str> {
        self.threads.get(key).and_then(|t| t.active.as_deref())
    }

    pub fn agent(&self, id: &str) -> Option<&Agent> {
        self.agents.get(id)
    }

    pub fn channel(&self) -> &C {
        &self.channel
    }

    fn next_action_id(&mut self) -> String {
        self.next_action += 1;
        format!("AR-{:06}", self.next_action)
    }

    fn handoff(&mut self, key: &SessionKey, reason: Reason) -> Result<Outcome> {
        let thread = self.threads.get_mut(key).ok_or(Fault::NotFound)?;
        thread.pending = None;
        thread.case.handoff(reason)?;
        Ok(Outcome::HandedOver {
            case_revision: thread.case.revision(),
            reason,
        })
    }

    /// M03 entry: the adapter has already verified authentication and account
    /// binding before handing a normalized `Inbound` to the orchestrator.
    pub async fn handle_inbound(&mut self, raw: &[u8], now: i64) -> Result<Outcome> {
        let inbound = self.channel.receive(raw)?;
        let key = inbound.key.clone();
        let binding = agent::resolve(&self.routes, &key)?.clone();

        let (agent_revision, enabled, policy_revision, requires_over_limit, may_catalog, may_send) = {
            let agent = self.agents.get(&binding.agent).ok_or(Fault::NotFound)?;
            let catalog = tools::authorize(agent, &self.catalog_plugin, CAP_CATALOG).is_ok();
            let send = tools::authorize(agent, &self.channel_plugin, CAP_SEND).is_ok();
            (
                agent.spec.revision,
                agent.enabled,
                agent.policy_revision,
                agent.spec.requires_approval.contains(CAP_OVER_LIMIT),
                catalog,
                send,
            )
        };
        if binding.revision != agent_revision {
            return Err(Fault::VersionConflict);
        }
        if !enabled {
            return Err(Fault::Forbidden);
        }

        {
            let thread = self.threads.entry(key.clone()).or_insert_with(Thread::new);
            if !thread.seen.insert(inbound.event.clone()) {
                return Ok(Outcome::Duplicate);
            }
            if thread.case.owner() != &Owner::Agent {
                return Ok(Outcome::Deferred);
            }
            if let Some(active) = &thread.active {
                return Ok(Outcome::Blocked {
                    action_id: active.clone(),
                });
            }
            // An approved draft waiting for its outbox send also blocks a
            // second automatic reply in the same conversation.
            if let Some((ready, _)) = thread
                .deliveries
                .iter()
                .find(|(_, delivery)| matches!(delivery, Delivery::Ready))
            {
                return Ok(Outcome::Blocked {
                    action_id: ready.clone(),
                });
            }
        }

        // A model call costs one budget unit, charged before the call. A
        // failed or unusable call never refunds authority or creates a send.
        let reserved = self
            .agents
            .get_mut(&binding.agent)
            .ok_or(Fault::NotFound)?
            .reserve(1);
        if !reserved {
            return self.handoff(&key, Reason::Budget);
        }

        let intent = match self.model.infer(&inbound.text) {
            Ok(intent) => intent,
            Err(Fault::Unavailable) => return self.handoff(&key, Reason::ToolUnavailable),
            Err(error) => return Err(error),
        };

        let (sku, quantity, requested_percent) = match &intent {
            Intent::AskHuman => return self.handoff(&key, Reason::Requested),
            Intent::Unknown => return self.handoff(&key, Reason::Unsupported),
            Intent::Quote { sku, quantity } => (sku.clone(), *quantity, None),
            Intent::Discount {
                sku,
                quantity,
                percent,
            } => (sku.clone(), *quantity, Some(*percent)),
        };
        if !ninebiz_domain::valid_id(&sku)
            || sku.len() > 64
            || quantity == 0
            || quantity > 10_000
            || requested_percent.is_some_and(|p| p > 100)
        {
            return self.handoff(&key, Reason::Unsupported);
        }
        if !may_catalog || !may_send {
            return self.handoff(&key, Reason::ToolUnavailable);
        }

        let price = match self.tool.unit_price(&sku).await {
            Ok(Some(price)) if price > 0 => price,
            _ => return self.handoff(&key, Reason::MissingPrice),
        };
        let allowed_total = match self
            .history
            .quote(&sku, Some(price), quantity, &key.peer, now)
        {
            Ok(total) => total,
            Err(reason) => return self.handoff(&key, reason),
        };

        let gross = u128::from(price) * u128::from(quantity);
        let allowed_bps = if gross == 0 {
            0
        } else {
            (gross.saturating_sub(u128::from(allowed_total)) * 10_000 / gross) as u16
        };

        let over_limit = requested_percent.is_some_and(|percent| percent * 100 > allowed_bps);
        let (needs_approval, amount_vnd) = if over_limit {
            if !requires_over_limit {
                return self.handoff(&key, Reason::Requested);
            }
            let percent = requested_percent.unwrap_or(0);
            let Some(amount) = discounted(price, quantity, percent * 100) else {
                return self.handoff(&key, Reason::Unsupported);
            };
            if amount == 0 {
                return self.handoff(&key, Reason::Unsupported);
            }
            (true, amount)
        } else {
            (false, allowed_total)
        };
        let text = reply_text(&sku, quantity, amount_vnd);

        if needs_approval {
            let action_id = self.next_action_id();
            let knowledge_revision = self.history.revision();
            let thread = self.threads.get_mut(&key).ok_or(Fault::NotFound)?;
            thread.case.handoff(Reason::NeedsApproval)?;
            let case_revision = thread.case.revision();
            thread.pending = Some(PendingProposal {
                action_id: action_id.clone(),
                text: text.clone(),
                amount_vnd,
                agent_revision,
                binding_revision: binding.revision,
                knowledge_revision,
                policy_revision,
            });
            return Ok(Outcome::NeedsApproval {
                action_id,
                case_revision,
                text,
                amount_vnd,
            });
        }

        let action_id = self.next_action_id();
        let revisions = Revisions {
            owner: self
                .threads
                .get(&key)
                .ok_or(Fault::NotFound)?
                .case
                .revision(),
            agent: agent_revision,
            binding: binding.revision,
            knowledge: self.history.revision(),
            policy: policy_revision,
        };
        let draft = Draft {
            action: action_id.clone(),
            target: key.clone(),
            revisions,
            text: text.clone(),
            amount_vnd,
        };
        {
            let thread = self.threads.get_mut(&key).ok_or(Fault::NotFound)?;
            thread.deliveries.insert(action_id.clone(), Delivery::Ready);
            thread.drafts.insert(action_id.clone(), draft);
        }
        match self.dispatch(&key, &action_id)? {
            Receipt::Accepted => Ok(Outcome::Replied {
                action_id,
                text,
                amount_vnd,
            }),
            Receipt::Unknown => Ok(Outcome::Uncertain { action_id }),
            Receipt::Failed => Ok(Outcome::DeliveryFailed { action_id }),
        }
    }

    /// A human decides a pending conversation. Only Owner or Manager may
    /// decide, and only once per `decision_id`. Approval creates the draft
    /// with the new owner revision; the caller then requests `send_approved`.
    pub fn decide(
        &mut self,
        actor_id: &str,
        role: Role,
        key: &SessionKey,
        expected_case_revision: u64,
        decision_id: &str,
        approve: bool,
    ) -> Result<Decision> {
        if !ninebiz_domain::valid_id(actor_id)
            || !ninebiz_domain::valid_id(decision_id)
            || !matches!(role, Role::Owner | Role::Manager)
        {
            return Err(Fault::Forbidden);
        }
        if let Some(previous) = self.decisions.get(decision_id) {
            if previous.key == *key
                && previous.expected == expected_case_revision
                && previous.approve == approve
            {
                return Ok(previous.result.clone());
            }
            return Err(Fault::Conflict);
        }
        let thread = self.threads.get_mut(key).ok_or(Fault::NotFound)?;
        let pending = thread.pending.clone().ok_or(Fault::NotFound)?;
        thread.case.decide(expected_case_revision, approve)?;
        let case_revision = thread.case.revision();
        let decision = if approve {
            let draft = Draft {
                action: pending.action_id.clone(),
                target: key.clone(),
                revisions: Revisions {
                    owner: case_revision,
                    agent: pending.agent_revision,
                    binding: pending.binding_revision,
                    knowledge: pending.knowledge_revision,
                    policy: pending.policy_revision,
                },
                text: pending.text.clone(),
                amount_vnd: pending.amount_vnd,
            };
            thread.drafts.insert(pending.action_id.clone(), draft);
            thread
                .deliveries
                .insert(pending.action_id.clone(), Delivery::Ready);
            Decision {
                action_id: Some(pending.action_id.clone()),
                case_revision,
                approved: true,
                text: Some(pending.text.clone()),
                amount_vnd: Some(pending.amount_vnd),
            }
        } else {
            Decision {
                action_id: Some(pending.action_id.clone()),
                case_revision,
                approved: false,
                text: None,
                amount_vnd: None,
            }
        };
        thread.pending = None;
        self.decisions.insert(
            decision_id.into(),
            DecisionRecord {
                key: key.clone(),
                expected: expected_case_revision,
                approve,
                result: decision.clone(),
            },
        );
        Ok(decision)
    }

    /// Issue the approved command exactly once. Live permissions, route,
    /// agent, knowledge and case revisions are rechecked at this point.
    pub fn send_approved(&mut self, key: &SessionKey, action_id: &str) -> Result<Receipt> {
        self.dispatch(key, action_id)
    }

    /// Claim a waiting conversation for a human. Clears a pending proposal so
    /// an old approval cannot be sent after the new owner takes over.
    pub fn takeover(
        &mut self,
        key: &SessionKey,
        actor_id: &str,
        role: Role,
        assigned: bool,
        expected_case_revision: u64,
    ) -> Result<u64> {
        let thread = self.threads.get_mut(key).ok_or(Fault::NotFound)?;
        thread
            .case
            .claim(expected_case_revision, actor_id, role, assigned)?;
        thread.pending = None;
        Ok(thread.case.revision())
    }

    pub fn hand_back(
        &mut self,
        key: &SessionKey,
        actor_id: &str,
        expected_case_revision: u64,
    ) -> Result<u64> {
        let thread = self.threads.get_mut(key).ok_or(Fault::NotFound)?;
        if thread.active.is_some() {
            return Err(Fault::Conflict);
        }
        thread.case.hand_back(actor_id, expected_case_revision)?;
        Ok(thread.case.revision())
    }

    /// Bot asks for a human (or policy forces a handover).
    pub fn request_human(&mut self, key: &SessionKey, reason: Reason) -> Result<u64> {
        let thread = self.threads.get_mut(key).ok_or(Fault::NotFound)?;
        thread.pending = None;
        thread.case.handoff(reason)?;
        Ok(thread.case.revision())
    }

    /// Receive trusted provider evidence for an uncertain delivery. A second
    /// final receipt conflicts instead of being counted twice.
    pub fn apply_receipt(
        &mut self,
        key: &SessionKey,
        action_id: &str,
        receipt: Receipt,
    ) -> Result<()> {
        let thread = self.threads.get_mut(key).ok_or(Fault::NotFound)?;
        if thread.active.as_deref() != Some(action_id) {
            return Err(Fault::Conflict);
        }
        let delivery = thread
            .deliveries
            .get_mut(action_id)
            .ok_or(Fault::NotFound)?;
        delivery.complete(receipt)?;
        if receipt != Receipt::Unknown {
            thread.active = None;
        }
        Ok(())
    }

    /// Ask the adapter to reconcile a sending/unknown action with the provider.
    pub fn reconcile(&mut self, key: &SessionKey, action_id: &str) -> Result<Receipt> {
        let receipt = self.channel.reconcile(action_id)?;
        if receipt != Receipt::Unknown {
            self.apply_receipt(key, action_id, receipt)?;
        }
        Ok(receipt)
    }

    fn dispatch(&mut self, key: &SessionKey, action_id: &str) -> Result<Receipt> {
        let binding = agent::resolve(&self.routes, key)?.clone();
        let (agent_revision, policy_revision) = {
            let agent = self.agents.get(&binding.agent).ok_or(Fault::NotFound)?;
            if !agent.enabled {
                return Err(Fault::Forbidden);
            }
            tools::authorize(agent, &self.channel_plugin, CAP_SEND)?;
            (agent.spec.revision, agent.policy_revision)
        };
        let (case_revision, draft, mut delivery) = {
            let thread = self.threads.get(key).ok_or(Fault::NotFound)?;
            if thread.case.owner() != &Owner::Agent {
                return Err(Fault::Forbidden);
            }
            if let Some(active) = &thread.active
                && active != action_id
            {
                return Err(Fault::Conflict);
            }
            let draft = thread
                .drafts
                .get(action_id)
                .cloned()
                .ok_or(Fault::NotFound)?;
            let delivery = thread
                .deliveries
                .get(action_id)
                .copied()
                .ok_or(Fault::NotFound)?;
            (thread.case.revision(), draft, delivery)
        };
        let current = Revisions {
            owner: case_revision,
            agent: agent_revision,
            binding: binding.revision,
            knowledge: self.history.revision(),
            policy: policy_revision,
        };
        // This is the commit point: a crash after it is treated as `sending`.
        delivery.start(&draft, &current)?;
        {
            let thread = self.threads.get_mut(key).ok_or(Fault::NotFound)?;
            thread.deliveries.insert(action_id.into(), delivery);
            thread.active = Some(action_id.into());
        }
        let sent = self.channel.send(&draft);
        let thread = self.threads.get_mut(key).ok_or(Fault::NotFound)?;
        let delivery = thread
            .deliveries
            .get_mut(action_id)
            .ok_or(Fault::NotFound)?;
        match sent {
            Ok(receipt) => {
                delivery.complete(receipt)?;
                if receipt != Receipt::Unknown {
                    thread.active = None;
                }
                Ok(receipt)
            }
            Err(error) => {
                // The adapter rejected the call before a provider accepted it.
                // Treat as failed, not unknown, so the next step is explicit.
                let _ = delivery.complete(Receipt::Failed);
                thread.active = None;
                Err(error)
            }
        }
    }
}

fn discounted(price: u64, quantity: u32, bps: u16) -> Option<u64> {
    if bps > 10_000 {
        return None;
    }
    let total = u128::from(price) * u128::from(quantity) * u128::from(10_000 - bps) / 10_000;
    u64::try_from(total).ok()
}

fn grouped(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push('.');
        }
        out.push(ch);
    }
    out
}

fn reply_text(sku: &str, quantity: u32, amount_vnd: u64) -> String {
    format!(
        "The price for {quantity} units of {sku} is {} VND.",
        grouped(amount_vnd)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use ninebiz_domain::{
        agent::{AgentSpec, PeerKind},
        identity::Role,
    };
    use std::future::Future;
    use std::pin::Pin;

    struct TestChannel {
        key: SessionKey,
        receipt: Receipt,
        sent: Vec<String>,
        received: std::cell::RefCell<Vec<(String, String)>>,
    }

    impl TestChannel {
        fn new() -> Self {
            Self {
                key: SessionKey {
                    workspace: "A".into(),
                    channel: "fake".into(),
                    connection: "C1".into(),
                    peer_kind: PeerKind::Person,
                    peer: "P1".into(),
                    thread: "T".into(),
                },
                receipt: Receipt::Accepted,
                sent: vec![],
                received: std::cell::RefCell::new(vec![]),
            }
        }
    }

    impl Channel for TestChannel {
        fn receive(&self, raw: &[u8]) -> Result<ninebiz_domain::agent::Inbound> {
            let text = std::str::from_utf8(raw).map_err(|_| Fault::InvalidRequest)?;
            let (event, message) = text.split_once('|').ok_or(Fault::InvalidRequest)?;
            self.received
                .borrow_mut()
                .push((event.into(), message.into()));
            Ok(ninebiz_domain::agent::Inbound {
                key: self.key.clone(),
                event: event.into(),
                text: message.into(),
            })
        }
        fn online(&self, target: &SessionKey) -> bool {
            target == &self.key
        }
        fn send(&mut self, draft: &Draft) -> Result<Receipt> {
            self.sent.push(draft.action.clone());
            Ok(self.receipt)
        }
        fn reconcile(&self, _action_id: &str) -> Result<Receipt> {
            Ok(self.receipt)
        }
    }

    struct TestModel;
    impl Model for TestModel {
        fn id(&self) -> &str {
            "fake-model-v1"
        }
        fn infer(&self, text: &str) -> Result<Intent> {
            if text.contains("human") {
                return Ok(Intent::AskHuman);
            }
            if text.contains("GH-01") {
                if text.contains("12%") {
                    return Ok(Intent::Discount {
                        sku: "GH-01".into(),
                        quantity: 30,
                        percent: 12,
                    });
                }
                return Ok(Intent::Quote {
                    sku: "GH-01".into(),
                    quantity: 30,
                });
            }
            Ok(Intent::Unknown)
        }
    }

    struct TestTool(Option<u64>);
    impl Tool for TestTool {
        fn plugin_id(&self) -> &str {
            "catalog-mcp-v1"
        }
        fn unit_price<'a>(
            &'a self,
            _sku: &'a str,
        ) -> Pin<Box<dyn Future<Output = Result<Option<u64>>> + Send + 'a>> {
            let price = self.0;
            Box::pin(async move { Ok(price) })
        }
    }

    fn spec(kind: &str, capabilities: &[&str]) -> PluginSpec {
        PluginSpec {
            id: format!("{kind}-v1"),
            kind: ninebiz_domain::tools::PluginKind::Mcp,
            revision: 1,
            capabilities: capabilities.iter().map(|c| c.to_string()).collect(),
        }
    }

    fn agent() -> Agent {
        let tools: BTreeSet<String> = ["catalog.read", "channel.send"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        Agent {
            spec: AgentSpec {
                id: "sales".into(),
                revision: 1,
                title: "Sales".into(),
                role: "sales".into(),
                skills: vec![],
                knowledge: vec![],
                model: "fake-model-v1".into(),
                tools: tools.clone(),
                requires_approval: BTreeSet::from([CAP_OVER_LIMIT.to_string()]),
            },
            enabled: true,
            grants: tools,
            budget_units: 100,
            policy_revision: 1,
        }
    }

    fn route() -> Binding {
        Binding {
            workspace: "A".into(),
            channel: "fake".into(),
            connection: "C1".into(),
            exact: None,
            agent: "sales".into(),
            revision: 1,
        }
    }

    fn history() -> History {
        let mut history = History::default();
        history
            .publish(
                Role::Trainer,
                vec![Rule {
                    sku: "GH-01".into(),
                    min_quantity: 30,
                    discount_bps: 500,
                    starts_at: 0,
                    ends_at: 1_000,
                    peer: None,
                }],
            )
            .unwrap();
        history
    }

    fn inbox(channel: TestChannel, tool: TestTool) -> Inbox<TestChannel, TestModel, TestTool> {
        Inbox::new(
            channel,
            TestModel,
            tool,
            InboxSetup {
                channel_plugin: spec("channel", &["channel.receive", "channel.send"]),
                catalog_plugin: spec("catalog", &["catalog.read"]),
                routes: vec![route()],
                agents: vec![agent()],
                history: history(),
            },
        )
    }

    fn key() -> SessionKey {
        route_key()
    }
    fn route_key() -> SessionKey {
        SessionKey {
            workspace: "A".into(),
            channel: "fake".into(),
            connection: "C1".into(),
            peer_kind: PeerKind::Person,
            peer: "P1".into(),
            thread: "T".into(),
        }
    }

    #[tokio::test]
    async fn quote_within_policy_sends_once_and_duplicate_event_is_ignored() {
        let mut inbox = inbox(TestChannel::new(), TestTool(Some(400_000)));
        let first = inbox.handle_inbound(b"E1|GH-01", 100).await.unwrap();
        match first {
            Outcome::Replied {
                action_id,
                amount_vnd,
                ..
            } => {
                assert_eq!(action_id, "AR-000001");
                assert_eq!(amount_vnd, 11_400_000);
            }
            other => panic!("unexpected outcome {other:?}"),
        }
        assert_eq!(
            inbox.handle_inbound(b"E1|GH-01", 100).await.unwrap(),
            Outcome::Duplicate
        );
        assert_eq!(inbox.channel.sent.len(), 1);
        assert_eq!(inbox.agent("sales").unwrap().budget_units, 99);
    }

    #[tokio::test]
    async fn over_limit_requires_approval_and_old_draft_dies_after_handoff() {
        let mut inbox = inbox(TestChannel::new(), TestTool(Some(400_000)));
        let action = match inbox.handle_inbound(b"E1|GH-01 12%", 100).await.unwrap() {
            Outcome::NeedsApproval {
                action_id,
                case_revision,
                amount_vnd,
                ..
            } => {
                assert_eq!(case_revision, 2);
                assert_eq!(amount_vnd, 10_560_000);
                action_id
            }
            other => panic!("unexpected outcome {other:?}"),
        };
        assert_eq!(
            inbox
                .decide("U1", Role::Sales, &key(), 2, "D1", true)
                .unwrap_err(),
            Fault::Forbidden
        );
        let decision = inbox
            .decide("O1", Role::Owner, &key(), 2, "D1", true)
            .unwrap();
        assert!(decision.approved);
        assert_eq!(
            inbox
                .decide("O1", Role::Owner, &key(), 2, "D1", true)
                .unwrap(),
            decision
        );
        assert_eq!(
            inbox
                .decide("O1", Role::Owner, &key(), 2, "D1", false)
                .unwrap_err(),
            Fault::Conflict
        );
        // A newer customer message must wait while the approved draft is ready.
        assert_eq!(
            inbox.handle_inbound(b"E2|GH-01", 101).await.unwrap(),
            Outcome::Blocked {
                action_id: action.clone()
            }
        );
        // Customer asks for a human before the outbox sends: the approved
        // draft becomes stale once a person takes over and hands back.
        assert_eq!(inbox.request_human(&key(), Reason::Requested).unwrap(), 4);
        let claimed = inbox.takeover(&key(), "U1", Role::Sales, true, 4).unwrap();
        assert_eq!(claimed, 5);
        assert_eq!(
            inbox.send_approved(&key(), &action).unwrap_err(),
            Fault::Forbidden
        );
        let back = inbox.hand_back(&key(), "U1", 5).unwrap();
        assert_eq!(back, 6);
        // Even after handing back, the old approved draft cannot be sent.
        assert_eq!(
            inbox.send_approved(&key(), &action).unwrap_err(),
            Fault::VersionConflict
        );
        assert!(inbox.channel.sent.is_empty());
    }

    #[tokio::test]
    async fn rejected_proposal_cannot_be_sent() {
        let mut inbox = inbox(TestChannel::new(), TestTool(Some(400_000)));
        let action = match inbox.handle_inbound(b"E1|GH-01 12%", 100).await.unwrap() {
            Outcome::NeedsApproval { action_id, .. } => action_id,
            other => panic!("unexpected outcome {other:?}"),
        };
        let rejected = inbox
            .decide("O1", Role::Owner, &key(), 2, "D1", false)
            .unwrap();
        assert!(!rejected.approved);
        assert_eq!(
            inbox.send_approved(&key(), &action).unwrap_err(),
            Fault::NotFound
        );
        assert_eq!(inbox.owner(&key()).unwrap().0, Owner::Agent);
        assert!(inbox.channel.sent.is_empty());
    }

    #[tokio::test]
    async fn unknown_receipt_blocks_next_reply_until_trusted_receipt() {
        let mut channel = TestChannel::new();
        channel.receipt = Receipt::Unknown;
        let mut inbox = inbox(channel, TestTool(Some(400_000)));
        let action = match inbox.handle_inbound(b"E1|GH-01", 100).await.unwrap() {
            Outcome::Uncertain { action_id } => action_id,
            other => panic!("unexpected outcome {other:?}"),
        };
        assert_eq!(
            inbox.handle_inbound(b"E2|GH-01", 101).await.unwrap(),
            Outcome::Blocked {
                action_id: action.clone()
            }
        );
        assert_eq!(
            inbox.apply_receipt(&key(), &action, Receipt::Accepted),
            Ok(())
        );
        assert_eq!(
            inbox.apply_receipt(&key(), &action, Receipt::Accepted),
            Err(Fault::Conflict)
        );
        inbox.channel.receipt = Receipt::Accepted;
        assert!(matches!(
            inbox.handle_inbound(b"E3|GH-01", 102).await.unwrap(),
            Outcome::Replied { .. }
        ));
        assert_eq!(inbox.channel.sent.len(), 2);
    }

    #[tokio::test]
    async fn missing_price_hands_over_instead_of_inventing_a_quote() {
        let mut inbox = inbox(TestChannel::new(), TestTool(None));
        assert_eq!(
            inbox.handle_inbound(b"E1|GH-01", 100).await,
            Ok(Outcome::HandedOver {
                case_revision: 2,
                reason: Reason::MissingPrice
            })
        );
        assert!(inbox.channel.sent.is_empty());
        assert!(inbox.publish_rules(Role::Sales, vec![]).is_err());
    }
}

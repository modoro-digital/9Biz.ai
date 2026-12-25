//! Scripted day-7 flow using the fake channel/model and the synthetic catalog.
//! It prints stable internal IDs, not customer data, and makes no network call.
use ninebiz_adapters::{
    channels::FakeChannel, mcp::CatalogTool, models::FakeModel, plugins::PluginRegistry,
};
use ninebiz_domain::{
    Fault, Result,
    agent::{Agent, AgentSpec, Binding, PeerKind, SessionKey},
    identity::Role,
    knowledge::{History, Rule},
};
use ninebiz_usecases::inbox::{Decision, Inbox, InboxSetup, Outcome};
use std::collections::BTreeSet;

const SALES_AGENT: &str = include_str!("../../../agents/sales.agent.json");
const NOW: i64 = 1_800_000_000;
const EVENT_ONE: &str = r#"{"workspace":"A","channel":"fake","connection":"C1","peerKind":"person","peer":"P1","thread":"T","event":"E1","text":"Báo giá GH-01 30 chiếc"}"#;
const EVENT_TWO: &str = r#"{"workspace":"A","channel":"fake","connection":"C1","peerKind":"person","peer":"P1","thread":"T","event":"E2","text":"Cho tôi giảm 12% GH-01 30 chiếc"}"#;

fn key() -> SessionKey {
    SessionKey {
        workspace: "A".into(),
        channel: "fake".into(),
        connection: "C1".into(),
        peer_kind: PeerKind::Person,
        peer: "P1".into(),
        thread: "T".into(),
    }
}

fn build_agent(spec: AgentSpec) -> Agent {
    let grants: BTreeSet<String> = spec.tools.clone();
    Agent {
        spec,
        enabled: true,
        grants,
        budget_units: 100,
        policy_revision: 1,
    }
}

pub async fn run() -> Result<()> {
    let registry = PluginRegistry::builtin()?;
    let channel_plugin = registry.get("fake-channel-v1")?.clone();
    let catalog_plugin = registry.get("catalog-mcp-v1")?.clone();
    let spec: AgentSpec = serde_json::from_str(SALES_AGENT).map_err(|_| Fault::Unavailable)?;
    let routes = vec![Binding {
        workspace: "A".into(),
        channel: "fake".into(),
        connection: "C1".into(),
        exact: None,
        agent: "sales".into(),
        revision: spec.revision,
    }];
    let mut history = History::default();
    history.publish(
        Role::Trainer,
        vec![Rule {
            sku: "GH-01".into(),
            min_quantity: 30,
            discount_bps: 500,
            starts_at: 0,
            ends_at: 2_000_000_000,
            peer: None,
        }],
    )?;
    let mut inbox = Inbox::new(
        FakeChannel::new("A", "C1"),
        FakeModel::default(),
        CatalogTool::default(),
        InboxSetup {
            channel_plugin,
            catalog_plugin,
            routes,
            agents: vec![build_agent(spec)],
            history,
        },
    );

    println!("1) Trong hạn mức chính sách (5% cho 30 chiếc):");
    println!(
        "   {:?}",
        inbox.handle_inbound(EVENT_ONE.as_bytes(), NOW).await?
    );
    println!(
        "   Gửi lặp E1: {:?}",
        inbox.handle_inbound(EVENT_ONE.as_bytes(), NOW).await?
    );

    println!("2) Khách xin giảm 12% (vượt hạn mức):");
    let action = match inbox.handle_inbound(EVENT_TWO.as_bytes(), NOW).await? {
        Outcome::NeedsApproval {
            action_id,
            case_revision,
            text,
            amount_vnd,
        } => {
            println!(
                "   chờ duyệt {} rev={} {} VND | {}",
                action_id, case_revision, amount_vnd, text
            );
            action_id
        }
        _other => return Err(Fault::Conflict),
    };
    let decision: Decision = inbox.decide("O1", Role::Owner, &key(), 2, "D1", true)?;
    println!(
        "   Owner duyệt D1: approved={} rev={}",
        decision.approved, decision.case_revision
    );
    let receipt = inbox.send_approved(&key(), &action)?;
    println!("   Lệnh {} -> biên nhận {:?}", action, receipt);

    println!(
        "3) Kênh giả đã nhận {} lệnh đã gửi (outbox); sự kiện trùng không tạo thêm.",
        inbox.channel().outbox().len()
    );
    Ok(())
}

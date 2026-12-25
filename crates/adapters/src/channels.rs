//! Fake customer channel used by local tests and the day-7 flow.
//! It verifies the account binding before trusting a session key. Real
//! providers (Zalo personal, Messenger) must add their own signature verification
//! in an adapter with the same `Channel` contract.
use ninebiz_domain::{
    Fault, Result,
    agent::{Inbound, PeerKind, SessionKey},
    tools::{Draft, Receipt},
};
use ninebiz_ports::integrations::Channel;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct WireInbound {
    workspace: String,
    channel: String,
    connection: String,
    peer_kind: PeerKind,
    peer: String,
    thread: String,
    event: String,
    text: String,
}

#[derive(Debug)]
pub struct FakeChannel {
    workspace: String,
    channel: String,
    connection: String,
    sent: BTreeMap<String, Receipt>,
    outbox: Vec<(String, String, String)>,
}

impl FakeChannel {
    pub fn new(workspace: &str, connection: &str) -> Self {
        Self {
            workspace: workspace.into(),
            channel: "fake".into(),
            connection: connection.into(),
            sent: BTreeMap::new(),
            outbox: vec![],
        }
    }

    /// Synthetic delivery markers used by the recovery tests.
    fn receipt_for(text: &str) -> Receipt {
        if text.contains("[unknown]") {
            Receipt::Unknown
        } else if text.contains("[fail]") {
            Receipt::Failed
        } else {
            Receipt::Accepted
        }
    }

    fn bound_to(&self, key: &SessionKey) -> bool {
        key.workspace == self.workspace
            && key.channel == self.channel
            && key.connection == self.connection
            && key.peer_kind == PeerKind::Person
    }

    /// Accepted messages only. A failed or unknown attempt is not evidence
    /// that the customer received anything.
    pub fn outbox(&self) -> &[(String, String, String)] {
        &self.outbox
    }

    pub fn attempts(&self) -> &BTreeMap<String, Receipt> {
        &self.sent
    }
}

impl Channel for FakeChannel {
    fn receive(&self, raw: &[u8]) -> Result<Inbound> {
        let wire: WireInbound = serde_json::from_slice(raw).map_err(|_| Fault::InvalidRequest)?;
        let key = SessionKey {
            workspace: wire.workspace,
            channel: wire.channel,
            connection: wire.connection,
            peer_kind: wire.peer_kind,
            peer: wire.peer,
            thread: wire.thread,
        };
        if !key.workspace.eq(&self.workspace)
            || !key.channel.eq(&self.channel)
            || !key.connection.eq(&self.connection)
            || key.peer_kind != PeerKind::Person
        {
            // Wrong account, workspace or an internal group is indistinguishable
            // from an unknown route to the caller.
            return Err(Fault::NotFound);
        }
        if !ninebiz_domain::valid_id(&key.peer)
            || !ninebiz_domain::valid_id(&key.thread)
            || !ninebiz_domain::valid_id(&wire.event)
        {
            return Err(Fault::ValidationFailed);
        }
        if wire.text.trim().is_empty() || wire.text.chars().count() > 4000 {
            return Err(Fault::ValidationFailed);
        }
        Ok(Inbound {
            key,
            event: wire.event,
            text: wire.text,
        })
    }

    fn online(&self, target: &SessionKey) -> bool {
        self.bound_to(target) && target.peer != "offline"
    }

    fn send(&mut self, draft: &Draft) -> Result<Receipt> {
        if !self.bound_to(&draft.target) || !ninebiz_domain::valid_id(&draft.action) {
            return Err(Fault::Forbidden);
        }
        // Retrying the same action is idempotent and returns the first result.
        if let Some(receipt) = self.sent.get(&draft.action) {
            return Ok(*receipt);
        }
        let receipt = Self::receipt_for(&draft.text);
        self.sent.insert(draft.action.clone(), receipt);
        if receipt == Receipt::Accepted {
            self.outbox.push((
                draft.action.clone(),
                draft.target.peer.clone(),
                draft.amount_vnd.to_string(),
            ));
        }
        Ok(receipt)
    }

    fn reconcile(&self, action_id: &str) -> Result<Receipt> {
        Ok(self
            .sent
            .get(action_id)
            .copied()
            .unwrap_or(Receipt::Unknown))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ninebiz_domain::tools::Revisions;

    fn key(peer: &str) -> SessionKey {
        SessionKey {
            workspace: "A".into(),
            channel: "fake".into(),
            connection: "C1".into(),
            peer_kind: PeerKind::Person,
            peer: peer.into(),
            thread: "T".into(),
        }
    }
    fn draft(action: &str, peer: &str, amount: u64) -> Draft {
        Draft {
            action: action.into(),
            target: key(peer),
            revisions: Revisions {
                owner: 1,
                agent: 1,
                binding: 1,
                knowledge: 1,
                policy: 1,
            },
            text: "Price GH-01".into(),
            amount_vnd: amount,
        }
    }

    #[test]
    fn rejects_other_workspace_and_internal_group() {
        let ch = FakeChannel::new("A", "C1");
        let raw = br#"{"workspace":"B","channel":"fake","connection":"C1","peerKind":"person","peer":"P1","thread":"T","event":"E1","text":"hi"}"#;
        assert_eq!(ch.receive(raw).unwrap_err(), Fault::NotFound);
        let raw = br#"{"workspace":"A","channel":"fake","connection":"C1","peerKind":"group","peer":"G1","thread":"T","event":"E1","text":"hi"}"#;
        assert_eq!(ch.receive(raw).unwrap_err(), Fault::NotFound);
        let raw = br#"{"workspace":"A","channel":"fake","connection":"C1","peerKind":"person","peer":"P1","thread":"T","event":"E1","text":"hi","role":"owner"}"#;
        assert_eq!(ch.receive(raw).unwrap_err(), Fault::InvalidRequest);
    }

    #[test]
    fn retry_same_action_does_not_double_send() {
        let mut ch = FakeChannel::new("A", "C1");
        let d = draft("A1", "P1", 12_000_000);
        assert_eq!(ch.send(&d).unwrap(), Receipt::Accepted);
        assert_eq!(ch.send(&d).unwrap(), Receipt::Accepted);
        assert_eq!(ch.outbox().len(), 1);
        let other = draft("A2", "P1", 0);
        assert_eq!(ch.send(&other).unwrap(), Receipt::Accepted);
        assert_eq!(ch.outbox().len(), 2);
    }

    #[test]
    fn unknown_and_failed_are_not_delivered() {
        let mut ch = FakeChannel::new("A", "C1");
        let mut uncertain = draft("A3", "P1", 1);
        uncertain.text = "Price [unknown]".into();
        assert_eq!(ch.send(&uncertain).unwrap(), Receipt::Unknown);
        assert_eq!(ch.reconcile("A3").unwrap(), Receipt::Unknown);
        assert!(ch.outbox().is_empty());
        let mut failed = draft("A4", "P1", 1);
        failed.text = "Price [fail]".into();
        assert_eq!(ch.send(&failed).unwrap(), Receipt::Failed);
        assert!(ch.outbox().is_empty());
    }
}

//! M03. A conversation is bound to an account and peer, not to a model or bot.
use crate::{Fault, Result, valid_id};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PeerKind {
    Person,
    Group,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SessionKey {
    pub workspace: String,
    pub channel: String,
    pub connection: String,
    pub peer_kind: PeerKind,
    pub peer: String,
    pub thread: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Inbound {
    pub key: SessionKey,
    pub event: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AgentSpec {
    pub id: String,
    pub revision: u32,
    pub title: String,
    pub role: String,
    pub skills: Vec<String>,
    pub knowledge: Vec<String>,
    pub model: String,
    pub tools: BTreeSet<String>,
    pub requires_approval: BTreeSet<String>,
}

#[derive(Clone, Debug)]
pub struct Binding {
    pub workspace: String,
    pub channel: String,
    pub connection: String,
    /// None means account fallback. A match at the peer/thread level takes precedence.
    pub exact: Option<(PeerKind, String, String)>,
    pub agent: String,
    pub revision: u32,
}

pub fn resolve<'a>(routes: &'a [Binding], key: &SessionKey) -> Result<&'a Binding> {
    if ![&key.workspace, &key.connection, &key.peer, &key.thread]
        .iter()
        .all(|s| valid_id(s))
    {
        return Err(Fault::InvalidRequest);
    }
    let matching = routes.iter().filter(|r| {
        r.workspace == key.workspace && r.channel == key.channel && r.connection == key.connection
    });
    for exact in [true, false] {
        let mut candidates = matching.clone().filter(|r| match &r.exact {
            Some((k, p, t)) => exact && k == &key.peer_kind && p == &key.peer && t == &key.thread,
            None => !exact,
        });
        if let Some(first) = candidates.next() {
            if candidates.next().is_some() {
                return Err(Fault::Conflict);
            }
            return Ok(first);
        }
    }
    Err(Fault::NotFound)
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum Intent {
    Quote {
        sku: String,
        quantity: u32,
    },
    /// Customer explicitly asks for a discount percentage. Policy still decides
    /// whether the agent may offer it or must ask a person.
    Discount {
        sku: String,
        quantity: u32,
        percent: u16,
    },
    AskHuman,
    Unknown,
}

/// One local agent instance per workspace. A package alone never enables tools.
#[derive(Clone, Debug)]
pub struct Agent {
    pub spec: AgentSpec,
    pub enabled: bool,
    pub grants: BTreeSet<String>,
    pub budget_units: u32,
    pub policy_revision: u32,
}

impl Agent {
    pub fn reserve(&mut self, max_cost: u32) -> bool {
        if !self.enabled || max_cost == 0 || self.budget_units < max_cost {
            return false;
        }
        self.budget_units -= max_cost;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn precise_match_beats_account_but_ambiguity_is_rejected() {
        let k = SessionKey {
            workspace: "A".into(),
            channel: "fake".into(),
            connection: "C1".into(),
            peer_kind: PeerKind::Person,
            peer: "P1".into(),
            thread: "T".into(),
        };
        let account = Binding {
            workspace: "A".into(),
            channel: "fake".into(),
            connection: "C1".into(),
            exact: None,
            agent: "sales".into(),
            revision: 1,
        };
        let exact = Binding {
            exact: Some((PeerKind::Person, "P1".into(), "T".into())),
            agent: "care".into(),
            ..account.clone()
        };
        let mut rows = vec![account, exact.clone()];
        assert_eq!(resolve(&rows, &k).unwrap().agent, "care");
        rows.push(exact);
        assert_eq!(resolve(&rows, &k).unwrap_err(), Fault::Conflict);
        assert_eq!(
            resolve(
                &rows,
                &SessionKey {
                    workspace: "B".into(),
                    ..k
                }
            )
            .unwrap_err(),
            Fault::NotFound
        );
    }
}

//! M05. The agent requests a tool. The workspace policy and installed plugin decide.
use crate::{
    Fault, Result,
    agent::{Agent, SessionKey},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginKind {
    Model,
    Channel,
    Mcp,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PluginSpec {
    pub id: String,
    pub kind: PluginKind,
    pub revision: u32,
    pub capabilities: BTreeSet<String>,
}

pub fn authorize(agent: &Agent, plugin: &PluginSpec, capability: &str) -> Result<()> {
    if !agent.enabled
        || !agent.spec.tools.contains(capability)
        || !agent.grants.contains(capability)
        || !plugin.capabilities.contains(capability)
        || agent.spec.requires_approval.contains(capability)
    {
        return Err(Fault::Forbidden);
    }
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Revisions {
    pub owner: u64,
    pub agent: u32,
    pub binding: u32,
    pub knowledge: u32,
    pub policy: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Draft {
    pub action: String,
    pub target: SessionKey,
    pub revisions: Revisions,
    /// Immutable content shown to the approver and sent as-is.
    pub text: String,
    pub amount_vnd: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Receipt {
    Accepted,
    Failed,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    Ready,
    Sending,
    Done(Receipt),
}

impl Delivery {
    pub fn start(&mut self, draft: &Draft, current: &Revisions) -> Result<()> {
        if *self != Self::Ready {
            return Err(Fault::Conflict);
        }
        if &draft.revisions != current {
            return Err(Fault::VersionConflict);
        }
        *self = Self::Sending;
        Ok(())
    }
    pub fn complete(&mut self, receipt: Receipt) -> Result<()> {
        if !matches!(self, Self::Sending | Self::Done(Receipt::Unknown)) {
            return Err(Fault::Conflict);
        }
        *self = Self::Done(receipt);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_requires_reconciliation() {
        let mut d = Delivery::Sending;
        d.complete(Receipt::Unknown).unwrap();
        d.complete(Receipt::Accepted).unwrap();
        assert!(d.complete(Receipt::Failed).is_err());
        assert_eq!(d, Delivery::Done(Receipt::Accepted));
    }
}

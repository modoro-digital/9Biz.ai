//! M04. A revision invalidates bot drafts even when a human later hands back.
use crate::{Fault, Result, identity::Role, valid_id};
use serde::Serialize;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    Requested,
    MissingPrice,
    ConflictingPolicy,
    Budget,
    NeedsApproval,
    Unsupported,
    ToolUnavailable,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Owner {
    Agent,
    Waiting(Reason),
    Human(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Case {
    owner: Owner,
    revision: u64,
}

impl Default for Case {
    fn default() -> Self {
        Self {
            owner: Owner::Agent,
            revision: 1,
        }
    }
}

impl Case {
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn owner(&self) -> &Owner {
        &self.owner
    }
    pub fn may_send(&self, revision: u64) -> bool {
        self.owner == Owner::Agent && self.revision == revision
    }
    pub fn handoff(&mut self, why: Reason) -> Result<()> {
        if self.owner != Owner::Agent {
            return Err(Fault::Conflict);
        }
        self.owner = Owner::Waiting(why);
        self.revision += 1;
        Ok(())
    }
    /// Caller resolves workspace and case membership before submitting the command.
    pub fn claim(&mut self, expected: u64, id: &str, role: Role, assigned: bool) -> Result<()> {
        if !valid_id(id)
            || !(matches!(role, Role::Owner | Role::Manager) || role.frontline() && assigned)
        {
            return Err(Fault::Forbidden);
        }
        if self.revision != expected || !matches!(self.owner, Owner::Waiting(_)) {
            return Err(Fault::VersionConflict);
        }
        self.owner = Owner::Human(id.into());
        self.revision += 1;
        Ok(())
    }
    /// A pending approval is decided once. Approval releases the conversation
    /// back to the agent with a new revision; rejection lets the agent answer
    /// without the requested exception. Both invalidate earlier drafts.
    pub fn decide(&mut self, expected: u64, approve: bool) -> Result<()> {
        if self.revision != expected {
            return Err(Fault::VersionConflict);
        }
        if !matches!(self.owner, Owner::Waiting(Reason::NeedsApproval)) {
            return Err(Fault::Conflict);
        }
        let _ = approve;
        self.owner = Owner::Agent;
        self.revision += 1;
        Ok(())
    }
    pub fn hand_back(&mut self, id: &str, expected: u64) -> Result<()> {
        if self.revision != expected {
            return Err(Fault::VersionConflict);
        }
        if !matches!(&self.owner, Owner::Human(owner) if owner == id) {
            return Err(Fault::Forbidden);
        }
        self.owner = Owner::Agent;
        self.revision += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_one_claim_and_no_stale_draft_after_handback() {
        let mut case = Case::default();
        case.handoff(Reason::Requested).unwrap();
        assert_eq!(
            case.claim(2, "U3", Role::Trainer, true),
            Err(Fault::Forbidden)
        );
        case.claim(2, "U1", Role::Sales, true).unwrap();
        assert_eq!(
            case.claim(2, "U2", Role::Care, true),
            Err(Fault::VersionConflict)
        );
        case.hand_back("U1", 3).unwrap();
        assert!(!case.may_send(1));
        assert!(case.may_send(4));
    }
    #[test]
    fn approval_is_decided_once_and_requires_current_revision() {
        let mut case = Case::default();
        case.handoff(Reason::NeedsApproval).unwrap();
        assert_eq!(case.decide(1, true), Err(Fault::VersionConflict));
        assert_eq!(case.decide(2, true), Ok(()));
        assert_eq!(case.owner(), &Owner::Agent);
        assert_eq!(case.decide(3, true), Err(Fault::Conflict));
        assert!(!case.may_send(2));
        assert!(case.may_send(3));
    }
}

//! M06. Room messages have no conversion to an external channel command.
use crate::{Fault, Result};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InternalNote {
    pub author: String,
    pub text: String,
}

pub struct Room {
    members: BTreeSet<String>,
    notes: Vec<InternalNote>,
}

impl Room {
    pub fn new(members: impl IntoIterator<Item = String>) -> Self {
        Self {
            members: members.into_iter().collect(),
            notes: vec![],
        }
    }
    pub fn revoke(&mut self, id: &str) {
        self.members.remove(id);
    }
    pub fn read(&self, id: &str) -> Result<&[InternalNote]> {
        if !self.members.contains(id) {
            return Err(Fault::Forbidden);
        }
        Ok(&self.notes)
    }
    pub fn post(&mut self, id: &str, text: &str) -> Result<()> {
        self.read(id)?;
        if text.trim().is_empty() || text.len() > 4096 {
            return Err(Fault::ValidationFailed);
        }
        self.notes.push(InternalNote {
            author: id.into(),
            text: text.into(),
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn even_managers_must_be_members() {
        let mut room = Room::new(["mai".into(), "lan".into()]);
        room.post("mai", "internal").unwrap();
        assert_eq!(room.read("owner"), Err(Fault::Forbidden));
        room.revoke("lan");
        assert!(room.post("lan", "test").is_err());
        assert_eq!(room.read("lan"), Err(Fault::Forbidden));
        assert_eq!(room.read("mai").unwrap().len(), 1);
    }
}

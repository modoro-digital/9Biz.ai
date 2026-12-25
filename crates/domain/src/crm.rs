//! M02. A member sees a workspace-wide, assigned or explicitly granted subset.
use crate::identity::Role;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Visibility {
    Workspace,
    Assigned,
    Granted,
}

impl From<Role> for Visibility {
    fn from(role: Role) -> Self {
        match role {
            Role::Owner | Role::Manager => Self::Workspace,
            Role::Sales | Role::Care => Self::Assigned,
            Role::Trainer => Self::Granted,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lead {
    pub id: String,
    pub name: String,
    pub contact: Option<String>,
    pub version: i64,
    pub sample: bool,
}

#[derive(Debug)]
pub struct LeadPage {
    pub items: Vec<Lead>,
    pub next_after_id: Option<String>,
    pub cursor: String,
    pub scope_valid_until: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Change {
    pub v: u8,
    pub event_id: String,
    pub workspace_id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub resource_id: String,
    pub revision: i64,
    pub cursor: String,
}

#[derive(Debug)]
pub struct Changes {
    pub items: Vec<Change>,
    pub cursor: String,
    pub more: bool,
    pub scope_valid_until: Option<i64>,
}

/// Input supplied by a verified channel, never bound to an HTTP test endpoint.
pub struct Ingest<'a> {
    pub connection_id: &'a str,
    pub event_id: &'a str,
    pub name: &'a str,
    pub contact: Option<&'a str>,
}

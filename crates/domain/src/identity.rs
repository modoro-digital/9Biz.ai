//! M01. Roles belong to the current workspace. A job title is not an access grant.
use crate::{Fault, Result};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Owner,
    Manager,
    Sales,
    Care,
    Trainer,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Manager => "manager",
            Self::Sales => "sales",
            Self::Care => "care",
            Self::Trainer => "trainer",
        }
    }

    pub fn from_storage(raw: &str) -> Result<Self> {
        match raw {
            "owner" => Ok(Self::Owner),
            "manager" => Ok(Self::Manager),
            "sales" => Ok(Self::Sales),
            "care" => Ok(Self::Care),
            "trainer" => Ok(Self::Trainer),
            _ => Err(Fault::Unavailable),
        }
    }

    pub fn frontline(self) -> bool {
        matches!(self, Self::Sales | Self::Care)
    }

    /// Delegation must already have been checked for issuer, resource and expiry.
    pub fn may_manage(self, target: Self, delegated: bool) -> bool {
        target != Self::Owner
            && (self == Self::Owner || (self == Self::Manager && delegated && target.frontline()))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Actor {
    pub id: String,
    pub role: Role,
    pub auth_epoch: i64,
    pub scope_epoch: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub workspace_id: String,
    pub actor: Actor,
    pub expires_at: i64,
}

#[derive(Clone, Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MemberState {
    pub member_id: String,
    pub state: String,
    pub epoch: i64,
}

#[derive(Clone, Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Accepted {
    pub id: String,
    pub role: Role,
    pub email_verified: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preview {
    pub workspace_name: String,
    pub role: Role,
    pub expires_at: i64,
}

/// Only the initial issuance may contain a token. Never derive Debug or Serialize.
pub struct Issued {
    pub id: String,
    pub expires_at: i64,
    pub token: Option<String>,
}

pub fn normalize_email(input: &str) -> Result<String> {
    let value = input.trim().to_ascii_lowercase();
    let Some((user, domain)) = value.split_once('@') else {
        return Err(Fault::ValidationFailed);
    };
    let valid = value.len() <= 254
        && !user.is_empty()
        && user.len() <= 64
        && !user.starts_with('.')
        && !user.ends_with('.')
        && !user.contains("..")
        && user
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".!#$%&'*+/=?^_`{|}~-".contains(&b))
        && domain.contains('.')
        && domain.split('.').all(|part| {
            !part.is_empty()
                && part.len() <= 63
                && !part.starts_with('-')
                && !part.ends_with('-')
                && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        });
    valid.then_some(value).ok_or(Fault::ValidationFailed)
}

pub fn validate_new_password(raw: &str) -> Result<()> {
    (15..=128)
        .contains(&raw.chars().count())
        .then_some(())
        .ok_or(Fault::ValidationFailed)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn delegated_manager_cannot_promote_peers() {
        assert!(Role::Owner.may_manage(Role::Manager, false));
        assert!(!Role::Owner.may_manage(Role::Owner, true));
        assert!(Role::Manager.may_manage(Role::Care, true));
        assert!(!Role::Manager.may_manage(Role::Care, false));
        assert!(!Role::Manager.may_manage(Role::Manager, true));
        assert!(!Role::Sales.may_manage(Role::Care, true));
    }
    #[test]
    fn mailbox_does_not_fold_tags_or_dots() {
        assert_eq!(
            normalize_email(" A.B+test@demo.INVALID ").unwrap(),
            "a.b+test@demo.invalid"
        );
        for raw in [
            "a@@b.invalid",
            "a..b@host.invalid",
            "user@",
            " user name@host.invalid",
        ] {
            assert!(normalize_email(raw).is_err());
        }
    }
}

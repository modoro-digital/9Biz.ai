//! Business rules only. The SAD numbers remain stable when adapters change.
pub mod agent; // M03
pub mod care; // M04
pub mod crm; // M02
pub mod identity; // M01
pub mod knowledge;
pub mod team; // M06
pub mod tools; // M05 // M07

pub type Result<T> = std::result::Result<T, Fault>;

/// Stable public codes. Keep paths, SQL, user input and credentials out of errors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error, serde::Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[error("{self:?}")]
pub enum Fault {
    InvalidRequest,
    ValidationFailed,
    SessionInvalid,
    Forbidden,
    OriginDenied,
    NotFound,
    LoginRequired,
    LeadConflict,
    Conflict,
    VersionConflict,
    InviteUnavailable,
    CursorReset,
    RateLimited,
    Unavailable,
}

pub fn valid_id(value: &str) -> bool {
    (1..=100).contains(&value.len())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

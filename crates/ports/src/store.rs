//! M01 + M02 application transactions on a single pre-resolved workspace.
use ninebiz_domain::{
    Result,
    crm::{Changes, Ingest, Lead, LeadPage},
    identity::{Accepted, Actor, MemberState, Preview, Role, Session},
};

pub struct Candidate {
    pub actor: Actor,
    pub phc: String,
}

pub struct Auth<'a> {
    pub digest: &'a str,
    pub now: i64,
    pub request_id: &'a str,
}

pub struct Issue<'a> {
    pub key: &'a str,
    pub role: Role,
    pub lead: Option<&'a str>,
    pub token_digest: &'a str,
}

pub struct IssueReceipt {
    pub id: String,
    pub expires_at: i64,
    pub fresh: bool,
}

pub struct NewMember<'a> {
    pub token_digest: &'a str,
    pub email: &'a str,
    pub password_phc: &'a str,
    pub now: i64,
    pub request_id: &'a str,
}

/// Each method rechecks the active actor and scope at the point of use.
/// A mutating method owns a short transaction. No model or HTTP IO inside.
pub trait Store: Send + Sync {
    fn workspace_id(&self) -> &str;
    fn candidate(&self, email: &str) -> Result<Option<Candidate>>;
    fn login(&self, auth: &Auth<'_>, expected: &Actor) -> Result<Session>;
    fn current(&self, auth: &Auth<'_>) -> Result<Session>;
    fn logout(&self, auth: &Auth<'_>) -> Result<()>;
    fn issue(&self, auth: &Auth<'_>, input: Issue<'_>) -> Result<IssueReceipt>;
    fn preview(&self, digest: &str, now: i64) -> Result<Preview>;
    fn accept(&self, input: NewMember<'_>) -> Result<Accepted>;
    fn revoke(&self, auth: &Auth<'_>, id: &str) -> Result<()>;
    fn member(&self, auth: &Auth<'_>, id: &str, lock: bool) -> Result<MemberState>;
    fn lead(&self, auth: &Auth<'_>, id: &str) -> Result<Lead>;
    fn leads(&self, auth: &Auth<'_>, after: Option<&str>) -> Result<LeadPage>;
    fn changes(&self, auth: &Auth<'_>, cursor: &str, heartbeat: bool) -> Result<Changes>;
    /// Trusted inbound only. Returns the original ID for a duplicate event.
    fn ingest(&self, input: Ingest<'_>, now: i64) -> Result<String>;
}

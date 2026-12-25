//! Boundary contracts. Implementations live outside the domain.
pub mod integrations;
pub mod store;

use ninebiz_domain::Result;

pub trait Clock: Send + Sync {
    /// Unix seconds, UTC. No user-supplied time for authentication.
    fn now(&self) -> i64;
}

pub trait Secrets: Send + Sync {
    fn random(&self) -> Result<String>;
    fn digest(&self, value: &str) -> String;
    fn password_hash(&self, password: &str) -> Result<String>;
    fn verify(&self, password: &str, hash: Option<&str>) -> bool;
    fn csrf(&self, token: &str) -> String;
    fn csrf_valid(&self, token: &str, proof: &str) -> bool;
}

/// A wakeup contains no object IDs. Subscribers must fetch through the scoped store.
pub trait EventSink: Send + Sync {
    fn changed(&self);
}

//! M03–M05. Capability-specific ports. No shell, path or arbitrary URL parameter.
use ninebiz_domain::{
    Result,
    agent::{Inbound, Intent, SessionKey},
    tools::{Draft, Receipt},
};
use std::{future::Future, pin::Pin};

pub trait Channel {
    fn receive(&self, raw: &[u8]) -> Result<Inbound>;
    fn online(&self, target: &SessionKey) -> bool;
    fn send(&mut self, draft: &Draft) -> Result<Receipt>;
    fn reconcile(&self, action_id: &str) -> Result<Receipt>;
}

pub trait Model {
    fn id(&self) -> &str;
    fn infer(&self, text: &str) -> Result<Intent>;
}

/// Only a catalog read is allowed through this port. The provider cannot set
/// the recipient, quantity, agent, workspace, discount or delivery status.
/// Boxed futures keep the port object-safe for adapters and MCP servers.
pub trait Tool: Send + Sync {
    fn plugin_id(&self) -> &str;
    fn unit_price<'a>(
        &'a self,
        sku: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<Option<u64>>> + Send + 'a>>;
}

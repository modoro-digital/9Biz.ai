//! Concrete infrastructure. No generic plugin loader or credentials in manifests.
pub mod channels;
pub mod mcp;
pub mod models;
pub mod plugins;
pub mod security;
pub mod sqlite;

pub fn timestamp(seconds: i64) -> ninebiz_domain::Result<String> {
    chrono::DateTime::from_timestamp(seconds, 0)
        .map(|t| t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
        .ok_or(ninebiz_domain::Fault::Unavailable)
}

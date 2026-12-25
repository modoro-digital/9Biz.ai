//! Host routing, session context, rate limiting and the event wakeup channel.
use crate::error::ApiError;
use axum::{
    extract::FromRequestParts,
    http::{HeaderMap, header, request::Parts},
};
use ninebiz_domain::{Fault, Result as DomainResult, valid_id};
use ninebiz_ports::{Clock, EventSink};
use ninebiz_usecases::workspace::Workspace;
use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::sync::broadcast;

/// The wakeup carries no resource IDs. Subscribers re-query the scoped store.
#[derive(Debug)]
pub struct NotifySink {
    tx: broadcast::Sender<()>,
}

impl NotifySink {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(64);
        Self { tx }
    }
    pub fn subscribe(&self) -> broadcast::Receiver<()> {
        self.tx.subscribe()
    }
}

impl Default for NotifySink {
    fn default() -> Self {
        Self::new()
    }
}

impl EventSink for NotifySink {
    fn changed(&self) {
        let _ = self.tx.send(());
    }
}

pub struct HostState {
    pub hostname: String,
    pub workspace: Workspace,
    pub sink: Arc<NotifySink>,
}

#[derive(Clone)]
pub struct AppState {
    pub hosts: Arc<HashMap<String, Arc<HostState>>>,
    pub allowed_origins: Arc<Vec<String>>,
    pub limiter: Arc<RateLimiter>,
    pub clock: Arc<dyn Clock>,
    pub web_dir: Option<std::path::PathBuf>,
    fallback_request: Arc<AtomicU64>,
}

impl AppState {
    pub fn new(
        hosts: impl IntoIterator<Item = (String, Arc<HostState>)>,
        allowed_origins: Vec<String>,
        limiter: RateLimiter,
        clock: Arc<dyn Clock>,
        web_dir: Option<std::path::PathBuf>,
    ) -> Self {
        let hosts = hosts
            .into_iter()
            .map(|(host, state)| (host.to_ascii_lowercase(), state))
            .collect();
        Self {
            hosts: Arc::new(hosts),
            allowed_origins: Arc::new(
                allowed_origins
                    .into_iter()
                    .map(|o| o.trim_end_matches('/').to_ascii_lowercase())
                    .collect(),
            ),
            limiter: Arc::new(limiter),
            clock,
            web_dir,
            fallback_request: Arc::new(AtomicU64::new(1)),
        }
    }

    pub fn next_fallback_request(&self) -> String {
        format!(
            "req-{}",
            self.fallback_request.fetch_add(1, Ordering::Relaxed)
        )
    }
}

#[derive(Debug)]
pub struct RateLimiter {
    buckets: Mutex<HashMap<String, (i64, u32)>>,
    limit: u32,
    window_secs: i64,
}

impl RateLimiter {
    pub fn new(limit: u32, window_secs: i64) -> Self {
        Self {
            buckets: Mutex::new(HashMap::new()),
            limit,
            window_secs: window_secs.max(1),
        }
    }

    fn check_at(&self, key: &str, now: i64) -> bool {
        let Ok(mut buckets) = self.buckets.lock() else {
            return false;
        };
        if buckets.len() > 10_000 {
            buckets.retain(|_, (started, _)| now - *started < self.window_secs);
        }
        let entry = buckets.entry(key.to_owned()).or_insert((now, 0));
        if now - entry.0 >= self.window_secs {
            *entry = (now, 0);
        }
        if entry.1 >= self.limit {
            return false;
        }
        entry.1 += 1;
        true
    }

    pub fn check(&self, key: &str, now: i64) -> DomainResult<()> {
        self.check_at(key, now)
            .then_some(())
            .ok_or(Fault::RateLimited)
    }
}

/// Extract the request host and workspace before any cookie is read.
#[derive(Clone)]
pub struct Ctx {
    pub host: Arc<HostState>,
    pub request_id: String,
}

fn host_without_port(raw: &str) -> &str {
    let raw = raw.trim();
    if raw.starts_with('[') {
        return raw.split(']').next().map(|s| &s[1..]).unwrap_or(raw);
    }
    raw.split(':').next().unwrap_or(raw)
}

fn now_from(clock: &dyn Clock) -> i64 {
    clock.now()
}

impl FromRequestParts<AppState> for Ctx {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let header_request = parts
            .headers
            .get("x-request-id")
            .and_then(|value| value.to_str().ok())
            .filter(|value| valid_id(value))
            .map(str::to_owned);
        let fallback = state.next_fallback_request();
        let raw_host = parts
            .headers
            .get(header::HOST)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("");
        let hostname = host_without_port(raw_host).to_ascii_lowercase();
        let host = state.hosts.get(&hostname).cloned().ok_or_else(|| {
            ApiError::new(
                Fault::NotFound,
                header_request.as_deref().unwrap_or(&fallback),
            )
        })?;
        let request_id = header_request
            .or_else(|| host.workspace.request().ok())
            .unwrap_or(fallback);
        Ok(Self { host, request_id })
    }
}

impl Ctx {
    pub fn err(&self, fault: Fault) -> ApiError {
        ApiError::new(fault, &self.request_id)
    }

    pub fn now(&self, state: &AppState) -> i64 {
        now_from(state.clock.as_ref())
    }

    pub fn rate(&self, state: &AppState, scope: &str, subject: &str) -> Result<(), ApiError> {
        let key = format!("{scope}:{}:{subject}", self.host.hostname);
        state
            .limiter
            .check(&key, self.now(state))
            .map_err(|fault| self.err(fault))
    }

    pub fn header<'a>(&self, headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
        headers.get(name).and_then(|value| value.to_str().ok())
    }

    pub fn csrf<'a>(&self, headers: &'a HeaderMap) -> Option<&'a str> {
        self.header(headers, "x-csrf-token")
    }

    /// Reads only our host-only cookie. Missing, duplicated or oversized
    /// values become a generic session failure.
    pub fn cookie(&self, headers: &HeaderMap) -> Result<String, ApiError> {
        let raw = headers
            .get(header::COOKIE)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| self.err(Fault::SessionInvalid))?;
        let mut found = None;
        for part in raw.split(';') {
            let Some((name, value)) = part.trim().split_once('=') else {
                continue;
            };
            if name == "__Host-9biz" {
                if found.is_some() {
                    return Err(self.err(Fault::SessionInvalid));
                }
                found = Some(value.trim().to_owned());
            }
        }
        let token = found.ok_or_else(|| self.err(Fault::SessionInvalid))?;
        if !(32..=256).contains(&token.len()) {
            return Err(self.err(Fault::SessionInvalid));
        }
        Ok(token)
    }

    /// Mutations require a matching Origin header. Same-origin requests are
    /// accepted from the workspace host itself; extra origins come from the
    /// deployment configuration (never from request input).
    pub fn require_origin(
        &self,
        state: &AppState,
        headers: &HeaderMap,
    ) -> Result<String, ApiError> {
        let raw = self
            .header(headers, "origin")
            .ok_or_else(|| self.err(Fault::OriginDenied))?;
        let origin = raw.trim().trim_end_matches('/');
        let lower = origin.to_ascii_lowercase();
        if lower == "null" || lower.is_empty() {
            return Err(self.err(Fault::OriginDenied));
        }
        if state
            .allowed_origins
            .iter()
            .any(|allowed| allowed == &lower)
        {
            return Ok(origin.to_owned());
        }
        let authority = lower
            .strip_prefix("http://")
            .or_else(|| lower.strip_prefix("https://"))
            .ok_or_else(|| self.err(Fault::OriginDenied))?;
        let request_host = headers
            .get(header::HOST)
            .and_then(|v| v.to_str().ok())
            .map(|v| v.trim().to_ascii_lowercase())
            .unwrap_or_default();
        let same = !request_host.is_empty()
            && (authority == request_host
                || (request_host.ends_with(":80")
                    && authority == request_host.trim_end_matches(":80"))
                || (request_host.ends_with(":443")
                    && authority == request_host.trim_end_matches(":443")));
        if same {
            Ok(origin.to_owned())
        } else {
            Err(self.err(Fault::OriginDenied))
        }
    }
}

pub fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_limiter_resets_after_window() {
        let limiter = RateLimiter::new(2, 60);
        assert!(limiter.check("a", 100).is_ok());
        assert!(limiter.check("a", 101).is_ok());
        assert_eq!(limiter.check("a", 102).unwrap_err(), Fault::RateLimited);
        assert!(limiter.check("a", 161).is_ok());
        assert!(limiter.check("b", 102).is_ok());
    }
}

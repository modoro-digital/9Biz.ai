//! 9BIZ.AI local server: HTTP/WSS transport, host routing and startup wiring.
pub mod agent_demo;
pub mod error;
pub mod http;
pub mod state;

use crate::state::{AppState, HostState, NotifySink, RateLimiter};
use ninebiz_adapters::sqlite::WorkspaceDb;
use ninebiz_ports::{Clock, Secrets, store::Store};
use ninebiz_usecases::workspace::Workspace;
use std::{collections::HashMap, path::PathBuf, sync::Arc};

/// Wire fixed workspace handles to the same application services used by the
/// CLI and tests. The routing table is built on the server; no request can
/// choose or create a workspace here.
pub fn build_state(
    routes: Vec<(String, WorkspaceDb)>,
    allowed_origins: Vec<String>,
    web_dir: Option<PathBuf>,
    secrets: Arc<dyn Secrets>,
    clock: Arc<dyn Clock>,
    requests_per_minute: u32,
) -> AppState {
    let mut hosts = HashMap::new();
    for (host, db) in routes {
        let store: Arc<dyn Store> = Arc::new(db);
        let sink = Arc::new(NotifySink::new());
        let workspace = Workspace::new(store, secrets.clone(), clock.clone(), sink.clone());
        hosts.insert(
            host.clone(),
            Arc::new(HostState {
                hostname: host.to_ascii_lowercase(),
                workspace,
                sink,
            }),
        );
    }
    AppState::new(
        hosts,
        allowed_origins,
        RateLimiter::new(requests_per_minute.max(1), 60),
        clock,
        web_dir,
    )
}

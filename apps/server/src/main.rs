use anyhow::{Context, bail};
use ninebiz_adapters::{
    mcp::{CatalogTool, serve_stdio},
    security::{LocalSecrets, SystemClock},
    sqlite::{DEMO_OWNER, create_demo, open_demo},
};
use ninebiz_ports::{Clock, Secrets};
use ninebiz_server::{agent_demo, build_state, http, state::unix_now};
use std::{
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::Arc,
};

const HELP: &str = "\
9BIZ.AI local server (Sprint 0 + day-7 slice)

USAGE:
  9bizd demo [--data <dir>] [--bind <addr>] [--password <demo-password>]
      Create a synthetic two-workspace fixture if missing, then serve web/API/WSS.
  9bizd serve [--data <dir>] [--bind <addr>]
      Serve an existing demo fixture (no fixture is created).
  9bizd agent-demo
      Run the scripted fake-channel quote/approval/delivery flow.
  9bizd mcp-catalog
      Run the read-only catalog MCP server over stdio (no logs on stdout).

ENVIRONMENT:
  9BIZ_DATA, 9BIZ_BIND, 9BIZ_DEMO_PASSWORD, 9BIZ_ALLOWED_ORIGINS, 9BIZ_WEB_DIR

Demo login (both workspaces): owner@example.invalid
Host routing: localhost -> workspace A, 127.0.0.1 -> workspace B.
NOT FOR PRODUCTION: synthetic data only; see docs/architecture/.";
const DEFAULT_PASSWORD: &str = "9biz-local-demo-2026";

fn flag(args: &[String], name: &str) -> Option<String> {
    let mut index = 0;
    while index < args.len() {
        if args[index] == name {
            return args.get(index + 1).cloned();
        }
        if let Some(value) = args[index].strip_prefix(&format!("{name}=")) {
            return Some(value.to_owned());
        }
        index += 1;
    }
    None
}

fn data_dir(args: &[String]) -> PathBuf {
    flag(args, "--data")
        .or_else(|| std::env::var("9BIZ_DATA").ok())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(".local/demo"))
}

fn bind_addr(args: &[String]) -> anyhow::Result<SocketAddr> {
    let raw = flag(args, "--bind")
        .or_else(|| std::env::var("9BIZ_BIND").ok())
        .unwrap_or_else(|| "127.0.0.1:8787".into());
    raw.parse()
        .with_context(|| format!("invalid bind address: {raw}"))
}

fn web_dir() -> Option<PathBuf> {
    if let Ok(raw) = std::env::var("9BIZ_WEB_DIR") {
        let path = PathBuf::from(raw);
        return path.join("index.html").is_file().then_some(path);
    }
    let path = PathBuf::from("apps/web/dist");
    path.join("index.html").is_file().then_some(path)
}

fn allowed_origins() -> Vec<String> {
    std::env::var("9BIZ_ALLOWED_ORIGINS")
        .map(|value| {
            value
                .split(',')
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn demo_password(args: &[String]) -> String {
    flag(args, "--password")
        .or_else(|| std::env::var("9BIZ_DEMO_PASSWORD").ok())
        .unwrap_or_else(|| DEFAULT_PASSWORD.into())
}

fn create_fixture(data: &Path, password: &str) -> anyhow::Result<bool> {
    if data.join("control.sqlite").exists() {
        return Ok(false);
    }
    if let Some(parent) = data.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    let secrets = LocalSecrets::new()?;
    create_demo(data, password, &secrets, unix_now())?;
    Ok(true)
}

async fn serve(data: &Path, bind: SocketAddr) -> anyhow::Result<()> {
    let routes = open_demo(data)?;
    let secrets: Arc<dyn Secrets> = Arc::new(LocalSecrets::new()?);
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let state = build_state(routes, allowed_origins(), web_dir(), secrets, clock, 240);
    let listener = tokio::net::TcpListener::bind(bind)
        .await
        .with_context(|| format!("cannot bind {bind}"))?;
    println!("9BIZ.AI local API: http://{bind}/v1/  WebSocket: ws://{bind}/v1/events");
    if web_dir().is_none() {
        println!(
            "Web bundle not found. Run `npm run build:web` (or set 9BIZ_WEB_DIR) to serve the UI."
        );
    }
    axum::serve(listener, http::router(state))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

async fn run_demo(args: &[String]) -> anyhow::Result<()> {
    let data = data_dir(args);
    let bind = bind_addr(args)?;
    let password = demo_password(args);
    let created = create_fixture(&data, &password)?;
    if created {
        println!("Created synthetic demo fixture in {}", data.display());
        println!("Owner login: {DEMO_OWNER} / {password}");
        println!(
            "  Workspace A (An Phú):     http://localhost:{}/",
            bind.port()
        );
        println!(
            "  Workspace B (Bình Minh):  http://127.0.0.1:{}/",
            bind.port()
        );
    } else {
        println!(
            "Using existing fixture in {} (original demo password required)",
            data.display()
        );
    }
    println!("Both workspaces contain the same lead code L1 with different content.");
    serve(&data, bind).await
}

async fn run_serve(args: &[String]) -> anyhow::Result<()> {
    let data = data_dir(args);
    if !data.join("control.sqlite").is_file() {
        bail!(
            "no fixture at {}. Run `9bizd demo --data {}` first.",
            data.display(),
            data.display()
        );
    }
    serve(&data, bind_addr(args)?).await
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str).unwrap_or("help") {
        "demo" => run_demo(&args[1..]).await,
        "serve" => run_serve(&args[1..]).await,
        "agent-demo" => agent_demo::run().await.map_err(Into::into),
        "mcp-catalog" => {
            let tool = Arc::new(CatalogTool::default());
            serve_stdio(tool).await.map_err(Into::into)
        }
        "help" | "--help" | "-h" => {
            println!("{HELP}");
            Ok(())
        }
        other => {
            eprintln!("Unknown command: {other}\n");
            println!("{HELP}");
            std::process::exit(2);
        }
    }
}

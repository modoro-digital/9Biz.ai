//! Tunnel configuration guard for the local/cloud boundary.
//!
//! This binary validates the narrow contract from SAD page 44: one workspace
//! handle, one verified lowercase hostname and a loopback-only local target.
//! It intentionally does NOT launch `cloudflared`, touch DPAPI, or store a
//! provider token: that data plane is outside this source slice and must not
//! be faked. See docs/architecture/9biz-source-architecture.vi.md.
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct TunnelConfig {
    workspace_id: String,
    hostname: String,
    local_addr: String,
    #[serde(default)]
    token_file: Option<String>,
}

fn valid_workspace_id(value: &str) -> bool {
    (1..=100).contains(&value.len())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn valid_hostname(host: &str) -> bool {
    if host.is_empty() || host.len() > 253 || host.ends_with('.') {
        return false;
    }
    if host
        .bytes()
        .any(|b| b.is_ascii_uppercase() || b == b'*' || b == b'/' || b == b':' || b == b' ')
    {
        return false;
    }
    let labels: Vec<&str> = host.split('.').collect();
    labels.len() >= 2
        && labels.iter().all(|label| {
            !label.is_empty() && label.len() <= 63 && !label.starts_with('-') && !label.ends_with('-')
                && label.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
        // `.invalid` is reserved for synthetic examples; never route it as a real public host.
        && (labels.last().copied() != Some("invalid"))
}

fn is_loopback_addr(addr: &str) -> bool {
    let Some((host, port)) = addr.rsplit_once(':') else {
        return false;
    };
    let loopback = matches!(host, "127.0.0.1" | "localhost" | "[::1]");
    let port_ok = port.parse::<u16>().is_ok_and(|port| port > 0);
    loopback && port_ok
}

fn validate(config: &TunnelConfig) -> Result<(), &'static str> {
    if !valid_workspace_id(&config.workspace_id) {
        return Err("invalid workspaceId");
    }
    if !valid_hostname(&config.hostname) {
        return Err("invalid hostname (lowercase DNS only, no wildcard or .invalid)");
    }
    if !is_loopback_addr(&config.local_addr) {
        return Err("localAddr must be a loopback host with a port");
    }
    if let Some(token) = &config.token_file {
        if token.trim().is_empty() || token.contains('\n') || token.contains('\r') {
            return Err("tokenFile must be a single path reference, never an inline token");
        }
        if !std::path::Path::new(token).is_file() {
            return Err("tokenFile does not exist");
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let config_path = match (args.as_slice(), std::env::var("9BIZ_TUNNEL_CONFIG")) {
        ([], Ok(path)) => PathBuf::from(path),
        ([], Err(_)) => {
            eprintln!("Usage: 9biz-tunnel --check <config.json>  (or set 9BIZ_TUNNEL_CONFIG)");
            eprintln!(
                "This slice validates tunnel configuration only; cloudflared/DPAPI are not started."
            );
            std::process::exit(2);
        }
        ([flag], _) if flag == "--help" || flag == "-h" => {
            println!("9biz-tunnel --check <config.json>");
            return;
        }
        ([flag, path], _) if flag == "--check" => PathBuf::from(path),
        _ => {
            eprintln!("Usage: 9biz-tunnel --check <config.json>");
            std::process::exit(2);
        }
    };
    let raw = match std::fs::read_to_string(&config_path) {
        Ok(raw) => raw,
        Err(_) => {
            eprintln!("cannot read tunnel config");
            std::process::exit(1);
        }
    };
    let config: TunnelConfig = match serde_json::from_str(&raw) {
        Ok(config) => config,
        Err(_) => {
            eprintln!("invalid tunnel config JSON or unexpected fields");
            std::process::exit(1);
        }
    };
    if let Err(error) = validate(&config) {
        eprintln!("tunnel config rejected: {error}");
        std::process::exit(1);
    }
    println!(
        "Tunnel configuration valid: workspace={} host={} local={}. Data plane not started in this slice.",
        config.workspace_id, config.hostname, config.local_addr
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(host: &str, local: &str) -> TunnelConfig {
        TunnelConfig {
            workspace_id: "A".into(),
            hostname: host.into(),
            local_addr: local.into(),
            token_file: None,
        }
    }

    #[test]
    fn only_lowercase_dns_and_loopback_targets_are_accepted() {
        assert!(validate(&config("team.example.com", "127.0.0.1:8787")).is_ok());
        assert!(validate(&config("Team.example.com", "127.0.0.1:8787")).is_err());
        assert!(validate(&config("*.example.com", "127.0.0.1:8787")).is_err());
        assert!(validate(&config("team.invalid", "127.0.0.1:8787")).is_err());
        assert!(validate(&config("team.example.com", "0.0.0.0:8787")).is_err());
        assert!(validate(&config("team.example.com", "127.0.0.1:0")).is_err());
        let mut inline = config("team.example.com", "127.0.0.1:8787");
        inline.token_file = Some("token=secret".into());
        assert!(validate(&inline).is_err());
    }
}

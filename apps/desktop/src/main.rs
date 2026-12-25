//! Owner application shell. The desktop UI explains how to open the local
//! server console. Named-pipe IPC, Windows service and a bundled WebView are
//! outside this source slice (see docs/architecture/9biz-source-architecture.vi.md).
use std::process::Command;

fn valid_url(url: &str) -> bool {
    (url.starts_with("http://") || url.starts_with("https://"))
        && url.len() <= 2048
        && !url.contains(char::is_whitespace)
        && !url.contains(['"', '\'', '<', '>', '&', '|', ';', '`'])
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!("9biz-desktop [--check] [--url http://localhost:8787/]");
        println!("Opens the local 9BIZ.AI console URL in the default browser.");
        return;
    }
    let mut url =
        std::env::var("9BIZ_SERVER_URL").unwrap_or_else(|_| "http://localhost:8787/".into());
    let mut check_only = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--check" => check_only = true,
            "--url" => {
                if let Some(value) = args.get(index + 1) {
                    url = value.clone();
                    index += 1;
                }
            }
            other if other.starts_with("--url=") => {
                url = other["--url=".len()..].to_string();
            }
            _ => {}
        }
        index += 1;
    }
    if !valid_url(&url) {
        eprintln!("invalid server URL; expected http(s) without shell characters");
        std::process::exit(2);
    }
    if check_only {
        println!("desktop shell URL valid: {url}");
        return;
    }
    #[cfg(target_os = "windows")]
    let launched = Command::new("cmd").args(["/C", "start", "", &url]).spawn();
    #[cfg(target_os = "macos")]
    let launched = Command::new("open").arg(&url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let launched = Command::new("xdg-open").arg(&url).spawn();
    if launched.is_err() {
        eprintln!("could not open the default browser; open {url} manually");
        std::process::exit(1);
    }
}

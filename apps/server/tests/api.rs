//! Integration tests against the real router, SQLite migrations and Argon2
//! secrets. They prove positive content in each workspace, not just status codes.
use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, Response, StatusCode},
};
use ninebiz_adapters::{
    security::{LocalSecrets, SystemClock},
    sqlite::{create_demo, open_demo},
};
use ninebiz_ports::{Clock, Secrets};
use ninebiz_server::{build_state, http, state::unix_now};
use serde_json::{Value, json};
use std::{sync::Arc, time::Duration};
use tempfile::TempDir;
use tower::ServiceExt;

const PASSWORD: &str = "test-password-2026";
const OWNER: &str = "owner@example.invalid";

struct Fixture {
    _dir: TempDir,
    app: Router,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("demo");
    let secrets = LocalSecrets::new().unwrap();
    create_demo(&data, PASSWORD, &secrets, unix_now()).unwrap();
    let routes = open_demo(&data).unwrap();
    let state = build_state(
        routes,
        vec![],
        None,
        Arc::new(LocalSecrets::new().unwrap()) as Arc<dyn Secrets>,
        Arc::new(SystemClock) as Arc<dyn Clock>,
        500,
    );
    Fixture {
        _dir: dir,
        app: http::router(state),
    }
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    host: &str,
    extra: &[(&str, &str)],
    body: Option<Value>,
) -> Response<Body> {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("host", host);
    for (name, value) in extra {
        builder = builder.header(*name, *value);
    }
    let request = match body {
        Some(value) => builder
            .header("content-type", "application/json")
            .body(Body::from(serde_json::to_vec(&value).unwrap()))
            .unwrap(),
        None => builder.body(Body::empty()).unwrap(),
    };
    app.clone().oneshot(request).await.unwrap()
}

async fn json_body(response: Response<Body>) -> Value {
    let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
}

fn cookie_header(response: &Response<Body>) -> String {
    let raw = response
        .headers()
        .get("set-cookie")
        .unwrap()
        .to_str()
        .unwrap();
    raw.split(';').next().unwrap().to_owned()
}

async fn login(app: &Router, host: &str, email: &str) -> (String, Value) {
    let origin = format!("http://{host}");
    let response = call(
        app,
        "POST",
        "/v1/sessions",
        host,
        &[("origin", &origin)],
        Some(json!({"email": email, "password": PASSWORD})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let cookie = cookie_header(&response);
    let set_cookie = response
        .headers()
        .get("set-cookie")
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    assert!(set_cookie.contains("__Host-9biz="));
    assert!(set_cookie.contains("Secure"));
    assert!(set_cookie.contains("HttpOnly"));
    assert!(set_cookie.contains("SameSite=Lax"));
    assert_eq!(response.headers().get("cache-control").unwrap(), "no-store");
    let body = json_body(response).await;
    (cookie, body)
}

#[tokio::test]
async fn demo_fixture_isolates_workspaces_and_roles() {
    let f = fixture();
    let app = &f.app;

    // Same host code L1 in two workspaces, reached through two fixed hosts.
    let (cookie_a, session_a) = login(app, "localhost", OWNER).await;
    assert_eq!(session_a["workspaceId"], "A");
    assert_eq!(session_a["role"], "owner");
    let (cookie_b, session_b) = login(app, "127.0.0.1", OWNER).await;
    assert_eq!(session_b["workspaceId"], "B");

    let response = call(
        app,
        "GET",
        "/v1/leads",
        "localhost",
        &[("cookie", cookie_a.as_str())],
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let page_a = json_body(response).await;
    let names_a: Vec<&str> = page_a["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|lead| lead["name"].as_str().unwrap())
        .collect();
    assert!(names_a.iter().any(|name| name.contains("Demo A")));
    assert!(!names_a.iter().any(|name| name.contains("Demo B")));
    assert!(page_a["cursor"].as_str().unwrap().len() > 10);

    // A's cookie presented on B's host is invalid, not a cross-workspace read.
    let response = call(
        app,
        "GET",
        "/v1/leads",
        "127.0.0.1",
        &[("cookie", cookie_a.as_str())],
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let error = json_body(response).await;
    assert_eq!(error["code"], "SESSION_INVALID");

    let response = call(
        app,
        "GET",
        "/v1/leads/L1",
        "127.0.0.1",
        &[("cookie", &cookie_b)],
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let lead_b = json_body(response).await;
    assert!(lead_b["name"].as_str().unwrap().contains("Demo B"));
    assert!(!lead_b["name"].as_str().unwrap().contains("Demo A"));
}

#[tokio::test]
async fn invite_accepts_once_assigns_lead_and_respects_csrf_origin() {
    let f = fixture();
    let app = &f.app;
    let (owner_cookie, owner) = login(app, "localhost", OWNER).await;
    let csrf = owner["csrf"].as_str().unwrap();
    let origin = "http://localhost";

    // Missing CSRF or Origin is rejected and creates no invite.
    let response = call(
        app,
        "POST",
        "/v1/invites",
        "localhost",
        &[
            ("origin", origin),
            ("cookie", &owner_cookie),
            ("idempotency-key", "I-missing-csrf"),
        ],
        Some(json!({"role":"sales","sampleLeadId":"L1"})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let response = call(
        app,
        "POST",
        "/v1/invites",
        "localhost",
        &[
            ("cookie", &owner_cookie),
            ("x-csrf-token", csrf),
            ("idempotency-key", "I-missing-origin"),
        ],
        Some(json!({"role":"sales","sampleLeadId":"L1"})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(json_body(response).await["code"], "ORIGIN_DENIED");

    let issue = || async {
        call(
            app,
            "POST",
            "/v1/invites",
            "localhost",
            &[
                ("origin", origin),
                ("cookie", &owner_cookie),
                ("x-csrf-token", csrf),
                ("idempotency-key", "I-1"),
            ],
            Some(json!({"role":"sales","sampleLeadId":"L1"})),
        )
        .await
    };
    let response = issue().await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let issued = json_body(response).await;
    let invite_url = issued["inviteUrl"].as_str().unwrap().to_owned();
    let token = invite_url.split_once('#').unwrap().1.to_owned();
    assert!(token.len() >= 32);
    assert!(!issued["id"].as_str().unwrap().is_empty());

    // Same key and body replays 200 without returning the secret URL again.
    let response = issue().await;
    assert_eq!(response.status(), StatusCode::OK);
    let replay = json_body(response).await;
    assert!(replay.get("inviteUrl").is_none());
    assert_eq!(replay["id"], issued["id"]);

    // Changed body under the same key is a conflict.
    let response = call(
        app,
        "POST",
        "/v1/invites",
        "localhost",
        &[
            ("origin", origin),
            ("cookie", &owner_cookie),
            ("x-csrf-token", csrf),
            ("idempotency-key", "I-1"),
        ],
        Some(json!({"role":"care","sampleLeadId":"L2"})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CONFLICT);

    // Preview works without a session; invalid token is unavailable.
    let response = call(
        app,
        "POST",
        "/v1/invites/preview",
        "localhost",
        &[("origin", origin)],
        Some(json!({"token": token})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let preview = json_body(response).await;
    assert_eq!(preview["role"], "sales");
    assert!(
        preview["workspaceName"]
            .as_str()
            .unwrap()
            .contains("An Phú")
    );
    let response = call(
        app,
        "POST",
        "/v1/invites/preview",
        "localhost",
        &[("origin", origin)],
        Some(json!({"token": "short"})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::GONE);
    assert_eq!(json_body(response).await["code"], "INVITE_UNAVAILABLE");

    // Accept creates the member and assigns L1 in one transaction.
    let response = call(app, "POST", "/v1/invites/accept", "localhost", &[("origin", origin)],
        Some(json!({"token": token, "email":"mai@example.invalid", "password":"sales-password-2026"}))).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let accepted = json_body(response).await;
    assert_eq!(accepted["role"], "sales");
    assert_eq!(accepted["emailVerified"], false);
    let member_id = accepted["id"].as_str().unwrap().to_owned();

    // The same code can never create a second account.
    let response = call(app, "POST", "/v1/invites/accept", "localhost", &[("origin", origin)],
        Some(json!({"token": token, "email":"second@example.invalid", "password":"sales-password-2026"}))).await;
    assert_eq!(response.status(), StatusCode::GONE);

    // Same email through the edit form tries login, keeping the account role.
    let response = call(
        app,
        "POST",
        "/v1/sessions",
        "localhost",
        &[("origin", origin)],
        Some(json!({"email": "mai@example.invalid", "password": "sales-password-2026"})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let sales_cookie = cookie_header(&response);
    let sales = json_body(response).await;
    assert_eq!(sales["role"], "sales");

    let response = call(
        app,
        "GET",
        "/v1/leads",
        "localhost",
        &[("cookie", &sales_cookie)],
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let page = json_body(response).await;
    let items = page["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["id"], "L1");
    assert_eq!(items[0]["sample"], true);

    // L2 is now visible to Owner but still hidden from the Sales member.
    let response = call(
        app,
        "GET",
        "/v1/leads/L2",
        "localhost",
        &[("cookie", &sales_cookie)],
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(json_body(response).await["code"], "NOT_FOUND");
    let response = call(
        app,
        "GET",
        "/v1/leads/L2",
        "localhost",
        &[("cookie", &owner_cookie)],
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let lead_l2 = json_body(response).await;
    assert_eq!(lead_l2["id"], "L2");
    assert!(!lead_l2["name"].as_str().unwrap().is_empty());

    // Locking invalidates the Sales session and increments the auth epoch.
    let response = call(
        app,
        "POST",
        &format!("/v1/members/{member_id}/lock"),
        "localhost",
        &[
            ("origin", origin),
            ("cookie", &owner_cookie),
            ("x-csrf-token", csrf),
        ],
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let locked = json_body(response).await;
    assert_eq!(locked["memberId"], member_id);
    assert_eq!(locked["state"], "locked");
    assert_eq!(locked["epoch"], 2);
    let response = call(
        app,
        "GET",
        "/v1/leads",
        "localhost",
        &[("cookie", &sales_cookie)],
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let response = call(
        app,
        "GET",
        &format!("/v1/members/{member_id}"),
        "localhost",
        &[("cookie", &owner_cookie)],
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(json_body(response).await["state"], "locked");
}

#[tokio::test]
async fn changes_replay_from_cursor_and_reject_stale_reader() {
    let f = fixture();
    let app = &f.app;
    let (owner_cookie, owner) = login(app, "localhost", OWNER).await;
    let csrf = owner["csrf"].as_str().unwrap().to_owned();
    let origin = "http://localhost";

    let response = call(
        app,
        "GET",
        "/v1/leads",
        "localhost",
        &[("cookie", &owner_cookie)],
        None,
    )
    .await;
    let page = json_body(response).await;
    let cursor = page["cursor"].as_str().unwrap().to_owned();

    // A new invite acceptance writes member.created and lead.changed.
    let response = call(
        app,
        "POST",
        "/v1/invites",
        "localhost",
        &[
            ("origin", origin),
            ("cookie", &owner_cookie),
            ("x-csrf-token", &csrf),
            ("idempotency-key", "I-changes"),
        ],
        Some(json!({"role":"care","sampleLeadId":"L2"})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let token = json_body(response).await["inviteUrl"]
        .as_str()
        .unwrap()
        .split_once('#')
        .unwrap()
        .1
        .to_owned();
    let response = call(
        app,
        "POST",
        "/v1/invites/accept",
        "localhost",
        &[("origin", origin)],
        Some(json!({"token": token, "email":"lan@example.invalid", "password": PASSWORD})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);

    let response = call(
        app,
        "GET",
        &format!("/v1/changes?after={cursor}"),
        "localhost",
        &[("cookie", &owner_cookie)],
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let changes = json_body(response).await;
    let items = changes["items"].as_array().unwrap();
    assert!(items.iter().any(|item| item["type"] == "member.created"));
    assert!(
        items
            .iter()
            .any(|item| item["type"] == "lead.changed" && item["resourceId"] == "L2")
    );
    assert_eq!(changes["more"], false);
    let next = changes["cursor"].as_str().unwrap();
    assert_ne!(next, cursor);

    // A cursor bound to another session/role is rejected even while valid.
    let (care_cookie, _) = login(app, "localhost", "lan@example.invalid").await;
    let response = call(
        app,
        "GET",
        &format!("/v1/changes?after={cursor}"),
        "localhost",
        &[("cookie", &care_cookie)],
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::GONE);
    assert_eq!(json_body(response).await["code"], "CURSOR_RESET");

    // Malformed cursors are also a reset, not a database error.
    let response = call(
        app,
        "GET",
        "/v1/changes?after=not-a-cursor",
        "localhost",
        &[("cookie", &owner_cookie)],
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::GONE);

    // Missing query parameter is a bad request.
    let response = call(
        app,
        "GET",
        "/v1/changes",
        "localhost",
        &[("cookie", &owner_cookie)],
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

async fn raw_http(
    port: u16,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> (u16, String, String) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
        .await
        .unwrap();
    let mut request = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\nContent-Length: {}\r\n",
        body.len()
    );
    for (name, value) in headers {
        request.push_str(&format!("{name}: {value}\r\n"));
    }
    request.push_str("\r\n");
    request.push_str(body);
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut bytes = Vec::new();
    stream.read_to_end(&mut bytes).await.unwrap();
    let raw = String::from_utf8_lossy(&bytes).to_string();
    let (head, response_body) = raw.split_once("\r\n\r\n").unwrap_or((raw.as_str(), ""));
    let status = head
        .split_whitespace()
        .nth(1)
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    (status, head.to_string(), response_body.to_string())
}

#[tokio::test]
async fn websocket_sends_ready_then_filtered_changes_after_commit() {
    use futures_util::StreamExt;
    use tokio_tungstenite::tungstenite::{Message, client::IntoClientRequest};

    let f = fixture();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = tokio::spawn(async move {
        let _ = axum::serve(listener, f.app).await;
    });
    tokio::time::sleep(Duration::from_millis(80)).await;
    let origin = format!("http://127.0.0.1:{port}");

    let login_body = json!({"email": OWNER, "password": PASSWORD}).to_string();
    let (status, head, body) = raw_http(
        port,
        "POST",
        "/v1/sessions",
        &[("origin", &origin), ("content-type", "application/json")],
        &login_body,
    )
    .await;
    assert_eq!(status, 200);
    let cookie = head
        .lines()
        .find(|line| line.to_ascii_lowercase().starts_with("set-cookie:"))
        .and_then(|line| line.split_once(':'))
        .map(|(_, value)| value.trim().split(';').next().unwrap_or("").to_owned())
        .expect("Set-Cookie header");
    let owner: Value = serde_json::from_str(&body).unwrap();
    let csrf = owner["csrf"].as_str().unwrap().to_owned();

    let (status, _, body) = raw_http(port, "GET", "/v1/leads", &[("cookie", &cookie)], "").await;
    assert_eq!(status, 200);
    let cursor = serde_json::from_str::<Value>(&body).unwrap()["cursor"]
        .as_str()
        .unwrap()
        .to_owned();

    let url = format!("ws://127.0.0.1:{port}/v1/events?after={cursor}");
    let mut request = url.into_client_request().unwrap();
    request
        .headers_mut()
        .insert("cookie", cookie.parse().unwrap());
    request
        .headers_mut()
        .insert("origin", origin.parse().unwrap());
    let (mut socket, response) = tokio::time::timeout(
        Duration::from_secs(3),
        tokio_tungstenite::connect_async(request),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(response.status().as_u16(), 101);

    let ready = tokio::time::timeout(Duration::from_secs(3), socket.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    let ready: Value = serde_json::from_str(ready.into_text().unwrap().as_str()).unwrap();
    assert_eq!(ready, json!({"v": 1, "type": "ready"}));

    // Commit a member + lead assignment through HTTP while the socket is open.
    let (status, _, body) = raw_http(
        port,
        "POST",
        "/v1/invites",
        &[
            ("origin", &origin),
            ("cookie", &cookie),
            ("x-csrf-token", &csrf),
            ("idempotency-key", "ws-1"),
            ("content-type", "application/json"),
        ],
        &json!({"role": "sales", "sampleLeadId": "L1"}).to_string(),
    )
    .await;
    assert_eq!(status, 201);
    let invite_url = serde_json::from_str::<Value>(&body).unwrap()["inviteUrl"]
        .as_str()
        .unwrap()
        .to_owned();
    let token = invite_url.split_once('#').unwrap().1;
    let (status, _, _) = raw_http(
        port,
        "POST",
        "/v1/invites/accept",
        &[("origin", &origin), ("content-type", "application/json")],
        &json!({"token": token, "email": "ws-sales@example.invalid", "password": PASSWORD})
            .to_string(),
    )
    .await;
    assert_eq!(status, 201);

    let mut seen = Vec::new();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    while !seen.iter().any(|kind| kind == "lead.changed") {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        let message = tokio::time::timeout(remaining, socket.next())
            .await
            .expect("timed out waiting for change")
            .unwrap()
            .unwrap();
        if let Message::Text(text) = message {
            let value: Value = serde_json::from_str(text.as_str()).unwrap();
            seen.push(value["type"].as_str().unwrap().to_owned());
            assert_eq!(value["workspaceId"], "B");
            assert_eq!(value["v"], 1);
        }
    }
    assert!(seen.iter().any(|kind| kind == "member.created"));
    assert!(seen.iter().any(|kind| kind == "lead.changed"));
    server.abort();
}

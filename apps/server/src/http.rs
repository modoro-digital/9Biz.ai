//! HTTP and WebSocket boundary. This is deliberately thin: it authenticates
//! transport concerns, maps typed JSON, then calls the use-case layer.
use crate::{
    error::ApiError,
    state::{AppState, Ctx},
};
use axum::{
    Json, Router,
    extract::{
        DefaultBodyLimit, Path, Query, State,
        rejection::{JsonRejection, QueryRejection},
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::{HeaderMap, HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{any, get, post},
};
use ninebiz_domain::{
    Fault,
    crm::{Change, Lead},
    identity::{Role, Session},
    valid_id,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tokio::sync::broadcast;
use tower_http::services::{ServeDir, ServeFile};

pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/v1/sessions", post(login))
        .route("/v1/sessions/current", get(me).delete(logout))
        .route("/v1/invites", post(issue_invite))
        .route("/v1/invites/preview", post(preview_invite))
        .route("/v1/invites/accept", post(accept_invite))
        .route("/v1/invites/{id}/revoke", post(revoke_invite))
        .route("/v1/members/{id}/lock", post(lock_member))
        .route("/v1/members/{id}", get(member_state))
        .route("/v1/leads", get(list_leads))
        .route("/v1/leads/{id}", get(lead_detail))
        .route("/v1/changes", get(changes))
        .route("/v1/events", get(events_ws))
        .route("/workspaces", any(local_ipc_only))
        .route("/v1/{*rest}", any(api_not_found))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .layer(middleware::from_fn(api_headers));

    let mut app = api.with_state(state.clone());
    if let Some(dir) = state.web_dir.as_ref() {
        let index = dir.join("index.html");
        if index.is_file() {
            let serve = ServeDir::new(dir).fallback(ServeFile::new(index));
            app = app.fallback_service(serve);
        }
    }
    app
}

async fn api_headers(request: axum::extract::Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::HeaderName::from_static("referrer-policy"),
        HeaderValue::from_static("no-referrer"),
    );
    headers.insert(
        header::HeaderName::from_static("content-security-policy"),
        HeaderValue::from_static("default-src 'none'; frame-ancestors 'none'"),
    );
    response
}

async fn api_not_found(ctx: Ctx) -> ApiError {
    ctx.err(Fault::NotFound)
}
async fn local_ipc_only(ctx: Ctx) -> ApiError {
    ctx.err(Fault::NotFound)
}

fn parse_json<T: DeserializeOwned>(
    payload: Result<Json<T>, JsonRejection>,
    ctx: &Ctx,
) -> Result<T, ApiError> {
    payload
        .map(|Json(value)| value)
        .map_err(|_| ctx.err(Fault::InvalidRequest))
}

fn parse_query<T: DeserializeOwned>(
    query: Result<Query<T>, QueryRejection>,
    ctx: &Ctx,
) -> Result<T, ApiError> {
    query
        .map(|Query(value)| value)
        .map_err(|_| ctx.err(Fault::InvalidRequest))
}

fn json_response<T: Serialize>(status: StatusCode, body: &T) -> Response {
    (status, Json(body)).into_response()
}

fn rfc3339(seconds: i64, ctx: &Ctx) -> Result<String, ApiError> {
    ninebiz_adapters::timestamp(seconds).map_err(|_| ctx.err(Fault::Unavailable))
}

fn optional_time(value: Option<i64>, ctx: &Ctx) -> Result<Option<String>, ApiError> {
    value.map(|v| rfc3339(v, ctx)).transpose()
}

fn invite_role(raw: &str) -> Option<Role> {
    match raw {
        "sales" => Some(Role::Sales),
        "care" => Some(Role::Care),
        "manager" => Some(Role::Manager),
        "trainer" => Some(Role::Trainer),
        _ => None,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionDto {
    member_id: String,
    workspace_id: String,
    role: Role,
    expires_at: String,
    csrf: String,
}

fn session_dto(session: &Session, csrf: &str, ctx: &Ctx) -> Result<SessionDto, ApiError> {
    Ok(SessionDto {
        member_id: session.actor.id.clone(),
        workspace_id: session.workspace_id.clone(),
        role: session.actor.role,
        expires_at: rfc3339(session.expires_at, ctx)?,
        csrf: csrf.to_owned(),
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Credentials {
    email: String,
    password: String,
}

async fn login(
    State(state): State<AppState>,
    ctx: Ctx,
    headers: HeaderMap,
    payload: Result<Json<Credentials>, JsonRejection>,
) -> Result<Response, ApiError> {
    ctx.require_origin(&state, &headers)?;
    let credentials = parse_json(payload, &ctx)?;
    ctx.rate(
        &state,
        "login",
        &credentials.email.trim().to_ascii_lowercase(),
    )?;
    let login = ctx
        .host
        .workspace
        .login(&credentials.email, &credentials.password, &ctx.request_id)
        .map_err(|fault| {
            // Wrong length/format is still a credential failure on login.
            ctx.err(match fault {
                Fault::ValidationFailed => Fault::SessionInvalid,
                other => other,
            })
        })?;
    let dto = session_dto(&login.session, &login.csrf, &ctx)?;
    let mut response = json_response(StatusCode::OK, &dto);
    let cookie = format!(
        "__Host-9biz={}; Path=/; Secure; HttpOnly; SameSite=Lax; Max-Age=43200",
        login.cookie
    );
    response.headers_mut().insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&cookie).map_err(|_| ctx.err(Fault::Unavailable))?,
    );
    Ok(response)
}

async fn me(ctx: Ctx, headers: HeaderMap) -> Result<Response, ApiError> {
    let cookie = ctx.cookie(&headers)?;
    let (session, csrf) = ctx
        .host
        .workspace
        .me(&cookie, &ctx.request_id)
        .map_err(|fault| ctx.err(fault))?;
    Ok(json_response(
        StatusCode::OK,
        &session_dto(&session, &csrf, &ctx)?,
    ))
}

async fn logout(
    State(state): State<AppState>,
    ctx: Ctx,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    ctx.require_origin(&state, &headers)?;
    let cookie = ctx.cookie(&headers)?;
    let user = ctx
        .host
        .workspace
        .user(&cookie, ctx.csrf(&headers), &ctx.request_id)
        .map_err(|fault| ctx.err(fault))?;
    user.logout().map_err(|fault| ctx.err(fault))?;
    let mut response = StatusCode::NO_CONTENT.into_response();
    response.headers_mut().insert(
        header::SET_COOKIE,
        HeaderValue::from_static("__Host-9biz=; Path=/; Secure; HttpOnly; SameSite=Lax; Max-Age=0"),
    );
    Ok(response)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct InviteRequest {
    role: String,
    sample_lead_id: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct IssuedDto {
    id: String,
    expires_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    invite_url: Option<String>,
}

async fn issue_invite(
    State(state): State<AppState>,
    ctx: Ctx,
    headers: HeaderMap,
    payload: Result<Json<InviteRequest>, JsonRejection>,
) -> Result<Response, ApiError> {
    let origin = ctx.require_origin(&state, &headers)?;
    let body = parse_json(payload, &ctx)?;
    let role = invite_role(&body.role).ok_or_else(|| ctx.err(Fault::ValidationFailed))?;
    if body
        .sample_lead_id
        .as_deref()
        .is_some_and(|id| !valid_id(id))
    {
        return Err(ctx.err(Fault::ValidationFailed));
    }
    let key = ctx
        .header(&headers, "idempotency-key")
        .filter(|value| valid_id(value))
        .ok_or_else(|| ctx.err(Fault::InvalidRequest))?;
    let cookie = ctx.cookie(&headers)?;
    ctx.rate(&state, "invite", "session")?;
    let user = ctx
        .host
        .workspace
        .user(&cookie, ctx.csrf(&headers), &ctx.request_id)
        .map_err(|fault| ctx.err(fault))?;
    let issued = user
        .issue(key, role, body.sample_lead_id.as_deref())
        .map_err(|fault| ctx.err(fault))?;
    let fresh = issued.token.is_some();
    let invite_url = issued
        .token
        .as_ref()
        .map(|token| format!("{}/join#{}", origin.trim_end_matches('/'), token));
    let dto = IssuedDto {
        id: issued.id,
        expires_at: rfc3339(issued.expires_at, &ctx)?,
        invite_url,
    };
    Ok(json_response(
        if fresh {
            StatusCode::CREATED
        } else {
            StatusCode::OK
        },
        &dto,
    ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TokenBody {
    token: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PreviewDto {
    workspace_name: String,
    role: Role,
    expires_at: String,
}

async fn preview_invite(
    State(state): State<AppState>,
    ctx: Ctx,
    headers: HeaderMap,
    payload: Result<Json<TokenBody>, JsonRejection>,
) -> Result<Response, ApiError> {
    ctx.require_origin(&state, &headers)?;
    let body = parse_json(payload, &ctx)?;
    ctx.rate(&state, "preview", "anonymous")?;
    let preview = ctx
        .host
        .workspace
        .preview(&body.token)
        .map_err(|fault| ctx.err(fault))?;
    Ok(json_response(
        StatusCode::OK,
        &PreviewDto {
            workspace_name: preview.workspace_name,
            role: preview.role,
            expires_at: rfc3339(preview.expires_at, &ctx)?,
        },
    ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AcceptBody {
    token: String,
    email: String,
    password: String,
}

async fn accept_invite(
    State(state): State<AppState>,
    ctx: Ctx,
    headers: HeaderMap,
    payload: Result<Json<AcceptBody>, JsonRejection>,
) -> Result<Response, ApiError> {
    ctx.require_origin(&state, &headers)?;
    let body = parse_json(payload, &ctx)?;
    ctx.rate(&state, "accept", "anonymous")?;
    let accepted = ctx
        .host
        .workspace
        .accept(&body.token, &body.email, &body.password, &ctx.request_id)
        .map_err(|fault| ctx.err(fault))?;
    Ok(json_response(StatusCode::CREATED, &accepted))
}

#[derive(Serialize)]
struct RevokedDto<'a> {
    id: &'a str,
    state: &'static str,
}

async fn revoke_invite(
    State(state): State<AppState>,
    ctx: Ctx,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    ctx.require_origin(&state, &headers)?;
    if !valid_id(&id) {
        return Err(ctx.err(Fault::InvalidRequest));
    }
    let cookie = ctx.cookie(&headers)?;
    let user = ctx
        .host
        .workspace
        .user(&cookie, ctx.csrf(&headers), &ctx.request_id)
        .map_err(|fault| ctx.err(fault))?;
    user.revoke(&id).map_err(|fault| ctx.err(fault))?;
    Ok(json_response(
        StatusCode::OK,
        &RevokedDto {
            id: &id,
            state: "revoked",
        },
    ))
}

async fn lock_member(
    State(state): State<AppState>,
    ctx: Ctx,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    ctx.require_origin(&state, &headers)?;
    if !valid_id(&id) {
        return Err(ctx.err(Fault::InvalidRequest));
    }
    let cookie = ctx.cookie(&headers)?;
    let user = ctx
        .host
        .workspace
        .user(&cookie, ctx.csrf(&headers), &ctx.request_id)
        .map_err(|fault| ctx.err(fault))?;
    let state = user.lock(&id).map_err(|fault| ctx.err(fault))?;
    Ok(json_response(StatusCode::OK, &state))
}

async fn member_state(
    ctx: Ctx,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    if !valid_id(&id) {
        return Err(ctx.err(Fault::InvalidRequest));
    }
    let cookie = ctx.cookie(&headers)?;
    let user = ctx
        .host
        .workspace
        .user(&cookie, None, &ctx.request_id)
        .map_err(|fault| ctx.err(fault))?;
    let state = user.member(&id).map_err(|fault| ctx.err(fault))?;
    Ok(json_response(StatusCode::OK, &state))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct LeadQuery {
    after_id: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LeadPageDto {
    items: Vec<Lead>,
    cursor: String,
    next_after_id: Option<String>,
    scope_valid_until: Option<String>,
}

async fn list_leads(
    ctx: Ctx,
    headers: HeaderMap,
    query: Result<Query<LeadQuery>, QueryRejection>,
) -> Result<Response, ApiError> {
    let query = parse_query(query, &ctx)?;
    let cookie = ctx.cookie(&headers)?;
    let user = ctx
        .host
        .workspace
        .user(&cookie, None, &ctx.request_id)
        .map_err(|fault| ctx.err(fault))?;
    let page = user
        .leads(query.after_id.as_deref())
        .map_err(|fault| ctx.err(fault))?;
    let dto = LeadPageDto {
        items: page.items,
        cursor: page.cursor,
        next_after_id: page.next_after_id,
        scope_valid_until: optional_time(page.scope_valid_until, &ctx)?,
    };
    Ok(json_response(StatusCode::OK, &dto))
}

async fn lead_detail(
    ctx: Ctx,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    if !valid_id(&id) {
        return Err(ctx.err(Fault::InvalidRequest));
    }
    let cookie = ctx.cookie(&headers)?;
    let user = ctx
        .host
        .workspace
        .user(&cookie, None, &ctx.request_id)
        .map_err(|fault| ctx.err(fault))?;
    let lead = user.lead(&id).map_err(|fault| ctx.err(fault))?;
    Ok(json_response(StatusCode::OK, &lead))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChangesQuery {
    after: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ChangesDto {
    items: Vec<Change>,
    cursor: String,
    more: bool,
    scope_valid_until: Option<String>,
}

async fn changes(
    ctx: Ctx,
    headers: HeaderMap,
    query: Result<Query<ChangesQuery>, QueryRejection>,
) -> Result<Response, ApiError> {
    let query = parse_query(query, &ctx)?;
    let after = query.after.ok_or_else(|| ctx.err(Fault::InvalidRequest))?;
    let cookie = ctx.cookie(&headers)?;
    let user = ctx
        .host
        .workspace
        .user(&cookie, None, &ctx.request_id)
        .map_err(|fault| ctx.err(fault))?;
    let page = user
        .changes(&after, false)
        .map_err(|fault| ctx.err(fault))?;
    let dto = ChangesDto {
        items: page.items,
        cursor: page.cursor,
        more: page.more,
        scope_valid_until: optional_time(page.scope_valid_until, &ctx)?,
    };
    Ok(json_response(StatusCode::OK, &dto))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EventsQuery {
    after: Option<String>,
}

async fn events_ws(
    State(state): State<AppState>,
    ctx: Ctx,
    headers: HeaderMap,
    query: Result<Query<EventsQuery>, QueryRejection>,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    ctx.require_origin(&state, &headers)?;
    let query = parse_query(query, &ctx)?;
    if query
        .after
        .as_deref()
        .is_some_and(|cursor| !(1..=256).contains(&cursor.len()))
    {
        return Err(ctx.err(Fault::InvalidRequest));
    }
    let cookie = ctx.cookie(&headers)?;
    // Check the session before upgrading; the loop checks it again on every
    // wakeup and on every replayed page.
    ctx.host
        .workspace
        .me(&cookie, &ctx.request_id)
        .map_err(|fault| ctx.err(fault))?;
    let receiver = ctx.host.sink.subscribe();
    let workspace = ctx.host.workspace.clone();
    Ok(ws
        .on_upgrade(move |socket| events_session(socket, workspace, cookie, receiver, query.after)))
}

#[derive(Serialize)]
struct ControlFrame<'a> {
    v: u8,
    #[serde(rename = "type")]
    kind: &'a str,
}

async fn send_control(socket: &mut WebSocket, kind: &str) -> bool {
    let text = match serde_json::to_string(&ControlFrame { v: 1, kind }) {
        Ok(text) => text,
        Err(_) => return false,
    };
    socket.send(Message::Text(text.into())).await.is_ok()
}

async fn send_change(socket: &mut WebSocket, change: &Change) -> bool {
    let text = match serde_json::to_string(change) {
        Ok(text) => text,
        Err(_) => return false,
    };
    socket.send(Message::Text(text.into())).await.is_ok()
}

async fn events_session(
    mut socket: WebSocket,
    workspace: ninebiz_usecases::workspace::Workspace,
    cookie: String,
    mut receiver: broadcast::Receiver<()>,
    mut cursor: Option<String>,
) {
    if !send_control(&mut socket, "ready").await {
        return;
    }
    loop {
        tokio::select! {
            wakeup = receiver.recv() => {
                match wakeup {
                    Ok(()) => {
                        let Some(after) = cursor.clone() else {
                            if !send_control(&mut socket, "sync.required").await { break; }
                            continue;
                        };
                        let mut current = after;
                        let mut resync = false;
                        let mut rounds = 0;
                        loop {
                            rounds += 1;
                            if rounds > 64 { resync = true; break; }
                            let request_id = workspace.request().unwrap_or_else(|_| "ws".into());
                            let result = workspace.user(&cookie, None, &request_id)
                                .and_then(|user| user.changes(&current, true));
                            match result {
                                Ok(page) => {
                                    for item in &page.items {
                                        if !send_change(&mut socket, item).await { return; }
                                    }
                                    current = page.cursor;
                                    if !page.more { break; }
                                }
                                Err(Fault::SessionInvalid) => return,
                                Err(_) => { resync = true; break; }
                            }
                        }
                        if resync {
                            cursor = None;
                            if !send_control(&mut socket, "sync.required").await { break; }
                        } else {
                            cursor = Some(current);
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        cursor = None;
                        if !send_control(&mut socket, "sync.required").await { break; }
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(_)) => {}
                    Some(Err(_)) => break,
                }
            }
        }
    }
}

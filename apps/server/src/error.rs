//! Stable API error codes from the SAD contract. Internal paths, SQL text,
//! user input and credentials never appear on the wire.
use axum::{
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use ninebiz_domain::Fault;
use serde::Serialize;

#[derive(Clone, Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: &'static str,
    pub request_id: String,
}

impl ApiError {
    pub fn new(fault: Fault, request_id: &str) -> Self {
        let (status, code) = match fault {
            Fault::InvalidRequest => (StatusCode::BAD_REQUEST, "INVALID_REQUEST"),
            Fault::ValidationFailed => (StatusCode::UNPROCESSABLE_ENTITY, "VALIDATION_FAILED"),
            Fault::SessionInvalid => (StatusCode::UNAUTHORIZED, "SESSION_INVALID"),
            Fault::Forbidden => (StatusCode::FORBIDDEN, "FORBIDDEN"),
            Fault::OriginDenied => (StatusCode::FORBIDDEN, "ORIGIN_DENIED"),
            Fault::NotFound => (StatusCode::NOT_FOUND, "NOT_FOUND"),
            Fault::LoginRequired => (StatusCode::CONFLICT, "LOGIN_REQUIRED"),
            Fault::LeadConflict => (StatusCode::CONFLICT, "LEAD_CONFLICT"),
            Fault::Conflict => (StatusCode::CONFLICT, "CONFLICT"),
            Fault::VersionConflict => (StatusCode::CONFLICT, "VERSION_CONFLICT"),
            Fault::InviteUnavailable => (StatusCode::GONE, "INVITE_UNAVAILABLE"),
            Fault::CursorReset => (StatusCode::GONE, "CURSOR_RESET"),
            Fault::RateLimited => (StatusCode::TOO_MANY_REQUESTS, "RATE_LIMITED"),
            Fault::Unavailable => (StatusCode::SERVICE_UNAVAILABLE, "UNAVAILABLE"),
        };
        Self {
            status,
            code,
            request_id: request_id.to_owned(),
        }
    }

    pub fn with_request_id(self, request_id: &str) -> Self {
        Self {
            request_id: request_id.to_owned(),
            ..self
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ErrorBody<'a> {
    code: &'a str,
    request_id: &'a str,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = serde_json::to_vec(&ErrorBody {
            code: self.code,
            request_id: &self.request_id,
        })
        .unwrap_or_else(|_| br#"{"code":"UNAVAILABLE","requestId":"req-0"}"#.to_vec());
        let mut response = (self.status, body).into_response();
        let headers = response.headers_mut();
        headers.insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );
        headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
        headers.insert(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        );
        response
    }
}

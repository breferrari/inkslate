mod tools;

use std::sync::Arc;
use std::time::Instant;

use axum::Router;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::header::{CONTENT_TYPE, ORIGIN};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

use crate::limit::RateLimiter;
use crate::listen::client_address;
use crate::{Dock, clock};

/// The revision that carries its version on every request and has no handshake.
const STATELESS: &str = "2026-07-28";
/// Revisions that open with `initialize`, newest first.
const HANDSHAKE: [&str; 3] = ["2025-11-25", "2025-06-18", "2025-03-26"];

const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
const CAPABILITIES_KEY: &str = "io.modelcontextprotocol/clientCapabilities";
const SERVER_INFO_KEY: &str = "io.modelcontextprotocol/serverInfo";

const VERSION_HEADER: &str = "mcp-protocol-version";
const METHOD_HEADER: &str = "mcp-method";
const NAME_HEADER: &str = "mcp-name";
const BASE64_PREFIX: &str = "=?base64?";
const BASE64_SUFFIX: &str = "?=";

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;
const HEADER_MISMATCH: i64 = -32020;
const UNSUPPORTED_VERSION: i64 = -32022;

/// This machine, as the host part of a browser origin.
const LOCAL_HOSTS: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];

const SERVER_NAME: &str = "inkslate";
const INSTRUCTIONS: &str = "Controls what e-ink readers show after their next sleep. \
    A frame set here appears when the reader next sleeps, not at once.";
const LIST_TTL_MS: u64 = 3_600_000;

/// Room for one 10 MB image as base64 inside a request.
const MAX_BODY_BYTES: usize = 16 * 1024 * 1024;

/// Settings for the MCP listener.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpConfig {
    /// The localhost port to listen on.
    pub port: u16,
    /// Requests allowed per client address per minute, before `429`.
    pub requests_per_minute: u32,
    /// Browser origins allowed besides this machine's own, such as
    /// `https://dock.example.ts.net`.
    pub allowed_origins: Vec<String>,
}

impl Default for McpConfig {
    fn default() -> Self {
        Self {
            port: 8787,
            requests_per_minute: 120,
            allowed_origins: Vec::new(),
        }
    }
}

#[derive(Clone)]
struct McpState {
    dock: Arc<Dock>,
    limiter: Arc<RateLimiter>,
    allowed_origins: Arc<[String]>,
}

/// The MCP endpoint: `POST /mcp`, streamable HTTP with plain JSON answers.
///
/// It has no authentication of its own. It is meant for localhost and for
/// `tailscale serve`, never for Funnel.
pub fn mcp_router(dock: Arc<Dock>, config: McpConfig) -> Router {
    let state = McpState {
        dock,
        limiter: Arc::new(RateLimiter::new(config.requests_per_minute)),
        allowed_origins: config.allowed_origins.into(),
    };
    Router::new()
        .route("/mcp", post(endpoint))
        .fallback(|| async { StatusCode::NOT_FOUND })
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(middleware::from_fn_with_state(state.clone(), guard))
        .with_state(state)
}

/// Refuses foreign browser origins, applies the rate limit, and writes one
/// log line per request. Arguments are never logged.
async fn guard(State(state): State<McpState>, request: Request, next: Next) -> Response {
    let client = client_address(request.headers(), request.extensions());
    let method = request.method().clone();
    let path = request.uri().path().to_owned();

    let response = if !origin_allowed(request.headers(), &state.allowed_origins) {
        StatusCode::FORBIDDEN.into_response()
    } else if state.limiter.allow(client, Instant::now()) {
        next.run(request).await
    } else {
        StatusCode::TOO_MANY_REQUESTS.into_response()
    };
    println!(
        "{}  {client}  {method} {path}  {}",
        clock::log_time(),
        response.status().as_u16()
    );
    response
}

/// A request with no `Origin` is not from a browser. One with an `Origin`
/// must come from this machine or from a listed origin, which stops a web
/// page elsewhere from driving the dock through the visitor's browser.
fn origin_allowed(headers: &HeaderMap, allowed: &[String]) -> bool {
    let Some(origin) = headers.get(ORIGIN) else {
        return true;
    };
    let Ok(origin) = origin.to_str() else {
        return false;
    };
    if allowed
        .iter()
        .any(|entry| entry.eq_ignore_ascii_case(origin))
    {
        return true;
    }
    let Some((_, rest)) = origin.split_once("://") else {
        return false;
    };
    LOCAL_HOSTS
        .iter()
        .any(|host| match rest.strip_prefix(host) {
            Some("") => true,
            Some(port) => port
                .strip_prefix(':')
                .is_some_and(|port| !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit())),
            None => false,
        })
}

/// A JSON-RPC failure and the HTTP status it travels with.
struct Failure {
    status: StatusCode,
    code: i64,
    message: String,
    data: Option<Value>,
}

impl Failure {
    fn new(status: StatusCode, code: i64, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
            data: None,
        }
    }

    fn bad_request(code: i64, message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, code, message)
    }
}

/// Which family of revisions a request speaks.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Era {
    Handshake,
    Stateless,
}

async fn endpoint(State(state): State<McpState>, headers: HeaderMap, body: Bytes) -> Response {
    let is_json = headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.trim_start().starts_with("application/json"));
    if !is_json {
        return StatusCode::UNSUPPORTED_MEDIA_TYPE.into_response();
    }
    let message: Value = match serde_json::from_slice(&body) {
        Ok(message) => message,
        Err(e) => {
            let failure = Failure::bad_request(PARSE_ERROR, format!("not JSON: {e}"));
            return failed(&Value::Null, failure);
        }
    };
    let Some(method) = message.get("method").and_then(Value::as_str) else {
        let failure = Failure::bad_request(INVALID_REQUEST, "expected one request with a method");
        return failed(&Value::Null, failure);
    };
    let Some(id) = message.get("id").filter(|id| !id.is_null()).cloned() else {
        return StatusCode::ACCEPTED.into_response();
    };
    let method = method.to_owned();
    let params = message.get("params").cloned().unwrap_or(Value::Null);

    let era = match era_of(&method, &params, &headers) {
        Ok(era) => era,
        Err(failure) => return failed(&id, failure),
    };
    let dock = Arc::clone(&state.dock);
    let handled = tokio::task::spawn_blocking(move || handle(&dock, era, &method, params)).await;
    match handled {
        Ok(Ok(result)) => answer(
            StatusCode::OK,
            &json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        ),
        Ok(Err(failure)) => failed(&id, failure),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

/// Decides the era and checks the version and the headers that go with it.
fn era_of(method: &str, params: &Value, headers: &HeaderMap) -> Result<Era, Failure> {
    let meta = params.get("_meta");
    let stated = meta
        .and_then(|meta| meta.get(VERSION_KEY))
        .and_then(Value::as_str);
    let header = |name: &str| headers.get(name).and_then(|value| value.to_str().ok());

    let Some(version) = stated else {
        if method == "server/discover" {
            return Err(Failure::bad_request(
                INVALID_PARAMS,
                format!("missing _meta.{VERSION_KEY}"),
            ));
        }
        return match header(VERSION_HEADER) {
            Some(version) if !HANDSHAKE.contains(&version) && version != STATELESS => {
                Err(unsupported(version))
            }
            _ => Ok(Era::Handshake),
        };
    };

    if version != STATELESS {
        return Err(unsupported(version));
    }
    if header(VERSION_HEADER) != Some(version) {
        return Err(mismatch("MCP-Protocol-Version", version));
    }
    if header(METHOD_HEADER) != Some(method) {
        return Err(mismatch("Mcp-Method", method));
    }
    if method == "tools/call" {
        let name = params.get("name").and_then(Value::as_str).unwrap_or("");
        if header(NAME_HEADER).and_then(decoded_name).as_deref() != Some(name) {
            return Err(mismatch("Mcp-Name", name));
        }
    }
    if meta.and_then(|meta| meta.get(CAPABILITIES_KEY)).is_none() {
        return Err(Failure::bad_request(
            INVALID_PARAMS,
            format!("missing _meta.{CAPABILITIES_KEY}"),
        ));
    }
    Ok(Era::Stateless)
}

/// A name header's value, decoded when it uses the base64 form.
fn decoded_name(value: &str) -> Option<String> {
    let Some(encoded) = value
        .strip_prefix(BASE64_PREFIX)
        .and_then(|rest| rest.strip_suffix(BASE64_SUFFIX))
    else {
        return Some(value.to_owned());
    };
    String::from_utf8(STANDARD.decode(encoded).ok()?).ok()
}

fn unsupported(requested: &str) -> Failure {
    let mut supported = vec![STATELESS];
    supported.extend(HANDSHAKE);
    Failure {
        data: Some(json!({ "supported": supported, "requested": requested })),
        ..Failure::bad_request(UNSUPPORTED_VERSION, "Unsupported protocol version")
    }
}

fn mismatch(header: &str, expected: &str) -> Failure {
    Failure::bad_request(
        HEADER_MISMATCH,
        format!("Header mismatch: {header} must be present and equal '{expected}'"),
    )
}

fn handle(dock: &Dock, era: Era, method: &str, params: Value) -> Result<Value, Failure> {
    let mut result = match (method, era) {
        ("initialize", Era::Handshake) => initialize(&params),
        ("ping", Era::Handshake) => json!({}),
        ("server/discover", Era::Stateless) => json!({
            "supportedVersions": [STATELESS],
            "capabilities": { "tools": {} },
            "instructions": INSTRUCTIONS,
            "ttlMs": LIST_TTL_MS,
            "cacheScope": "private",
        }),
        ("tools/list", _) => {
            let mut listed = json!({ "tools": tools::list() });
            if era == Era::Stateless {
                listed["ttlMs"] = LIST_TTL_MS.into();
                listed["cacheScope"] = "private".into();
            }
            listed
        }
        ("tools/call", _) => call(dock, params)?,
        _ => {
            let status = match era {
                Era::Stateless => StatusCode::NOT_FOUND,
                Era::Handshake => StatusCode::OK,
            };
            return Err(Failure::new(status, METHOD_NOT_FOUND, "Method not found"));
        }
    };
    if era == Era::Stateless {
        result["resultType"] = "complete".into();
        result["_meta"] = json!({ SERVER_INFO_KEY: server_info() });
    }
    Ok(result)
}

fn initialize(params: &Value) -> Value {
    let requested = params.get("protocolVersion").and_then(Value::as_str);
    let version = requested
        .filter(|version| HANDSHAKE.contains(version))
        .unwrap_or(HANDSHAKE[0]);
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": {} },
        "serverInfo": server_info(),
        "instructions": INSTRUCTIONS,
    })
}

fn server_info() -> Value {
    json!({ "name": SERVER_NAME, "version": env!("CARGO_PKG_VERSION") })
}

fn call(dock: &Dock, mut params: Value) -> Result<Value, Failure> {
    let unknown = |name: &str| {
        Failure::new(
            StatusCode::OK,
            INVALID_PARAMS,
            format!("Unknown tool: {name}"),
        )
    };
    let Some(name) = params
        .get("name")
        .and_then(Value::as_str)
        .map(str::to_owned)
    else {
        return Err(unknown(""));
    };
    let arguments = params
        .get_mut("arguments")
        .map_or_else(|| json!({}), Value::take);
    let outcome = tools::call(dock, &name, arguments).ok_or_else(|| unknown(&name))?;
    Ok(match outcome {
        Ok(value) => json!({
            "content": [{ "type": "text", "text": value.to_string() }],
            "structuredContent": value,
            "isError": false,
        }),
        Err(message) => json!({
            "content": [{ "type": "text", "text": message }],
            "isError": true,
        }),
    })
}

fn failed(id: &Value, failure: Failure) -> Response {
    let mut error = json!({ "code": failure.code, "message": failure.message });
    if let Some(data) = failure.data {
        error["data"] = data;
    }
    answer(
        failure.status,
        &json!({ "jsonrpc": "2.0", "id": id, "error": error }),
    )
}

fn answer(status: StatusCode, body: &Value) -> Response {
    let mut response = (status, body.to_string()).into_response();
    response
        .headers_mut()
        .insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_origin(origin: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(ORIGIN, HeaderValue::from_str(origin).unwrap());
        headers
    }

    #[test]
    fn origins() {
        let allowed = ["https://dock.example.ts.net".to_owned()];
        assert!(origin_allowed(&HeaderMap::new(), &[]));
        for origin in [
            "http://localhost",
            "http://localhost:8787",
            "http://127.0.0.1:8787",
            "http://[::1]:8787",
            "https://dock.example.ts.net",
        ] {
            assert!(origin_allowed(&with_origin(origin), &allowed), "{origin}");
        }
        for origin in [
            "https://evil.example",
            "http://localhost.evil.example",
            "http://127.0.0.1.evil.example:8787",
            "http://localhost:8787@evil.example",
            "http://localhost@evil.example",
            "http://localhost:8787/path",
            "http://localhost:",
            "http://[::1]evil.example",
            "null",
            "https://other.example.ts.net",
        ] {
            assert!(!origin_allowed(&with_origin(origin), &allowed), "{origin}");
        }
    }

    #[test]
    fn name_header_forms() {
        assert_eq!(decoded_name("dock_status").as_deref(), Some("dock_status"));
        assert_eq!(
            decoded_name("=?base64?ZG9ja19zdGF0dXM=?=").as_deref(),
            Some("dock_status")
        );
        assert_eq!(decoded_name("=?base64?@@?="), None);
    }
}

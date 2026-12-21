use std::sync::Arc;
use std::time::Instant;

use axum::Router;
use axum::body::Body;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Request, State};
use axum::http::header::{AUTHORIZATION, CACHE_CONTROL, CONTENT_TYPE, ETAG};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};

use crate::dock::{Pressed, ServedFrame, ServedScreen};
use crate::limit::RateLimiter;
use crate::listen::client_address;
use crate::{Dock, clock};

const BEARER: &str = "bearer ";

/// The most bytes a press holds. A press of the contract is under 200.
const MAX_PRESS_BYTES: usize = 512;

/// Settings for the frame pull listener.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PullConfig {
    /// The localhost port to listen on.
    pub port: u16,
    /// Requests allowed per client address per minute, before `429`.
    pub requests_per_minute: u32,
}

impl Default for PullConfig {
    fn default() -> Self {
        Self {
            port: 8788,
            requests_per_minute: 60,
        }
    }
}

#[derive(Clone)]
struct PullState {
    dock: Arc<Dock>,
    limiter: Arc<RateLimiter>,
}

/// The public pull listener: `GET` and `HEAD` on `/d/{device_id}/frame.bmp`
/// and `/d/{device_id}/screen`, and `POST` on `/d/{device_id}/action`, each
/// behind a bearer token, and nothing else.
pub fn pull_router(dock: Arc<Dock>, config: PullConfig) -> Router {
    let state = PullState {
        dock,
        limiter: Arc::new(RateLimiter::new(config.requests_per_minute)),
    };
    Router::new()
        .route("/d/{device_id}/frame.bmp", get(frame))
        .route("/d/{device_id}/screen", get(screen))
        .route(
            "/d/{device_id}/action",
            post(action)
                .fallback(|| async { StatusCode::NOT_FOUND })
                .layer(DefaultBodyLimit::max(MAX_PRESS_BYTES)),
        )
        .fallback(|| async { StatusCode::NOT_FOUND })
        .layer(middleware::from_fn_with_state(state.clone(), guard))
        .with_state(state)
}

/// Applies the rate limit and writes one log line per request.
///
/// The line holds the path without its query string and no headers, so a
/// token never reaches the log.
async fn guard(State(state): State<PullState>, request: Request, next: Next) -> Response {
    let client = client_address(request.headers(), request.extensions());
    let method = request.method().clone();
    let path = request.uri().path().to_owned();

    let response = if state.limiter.allow(client, Instant::now()) {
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

async fn frame(
    State(state): State<PullState>,
    Path(device_id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let Some(token) = bearer_token(&headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let pulled = tokio::task::spawn_blocking(move || state.dock.pull(&device_id, &token)).await;
    match pulled {
        Ok(Ok(Some(served))) => frame_response(served),
        Ok(Ok(None)) => StatusCode::UNAUTHORIZED.into_response(),
        Ok(Err(error)) => {
            eprintln!("error: {error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn screen(
    State(state): State<PullState>,
    Path(device_id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let Some(token) = bearer_token(&headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let pulled =
        tokio::task::spawn_blocking(move || state.dock.pull_screen(&device_id, &token)).await;
    match pulled {
        Ok(Ok(ServedScreen::Text(text))) => page(StatusCode::OK, text),
        Ok(Ok(ServedScreen::Absent)) => StatusCode::NOT_FOUND.into_response(),
        Ok(Ok(ServedScreen::Denied)) => StatusCode::UNAUTHORIZED.into_response(),
        Ok(Err(error)) => {
            eprintln!("error: {error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn action(
    State(state): State<PullState>,
    Path(device_id): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let Some(token) = bearer_token(&headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let pressed =
        tokio::task::spawn_blocking(move || state.dock.press(&device_id, &token, &body)).await;
    match pressed {
        Ok(Ok(Pressed::Accepted(text))) => page(StatusCode::OK, text),
        Ok(Ok(Pressed::Stale(text))) => page(StatusCode::CONFLICT, text.unwrap_or_default()),
        Ok(Ok(Pressed::Refused)) => StatusCode::FORBIDDEN.into_response(),
        Ok(Ok(Pressed::Denied)) => StatusCode::UNAUTHORIZED.into_response(),
        Ok(Err(error)) => {
            eprintln!("error: {error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

fn page(status: StatusCode, text: String) -> Response {
    (
        status,
        [
            (
                CONTENT_TYPE,
                HeaderValue::from_static("text/plain; charset=utf-8"),
            ),
            (CACHE_CONTROL, HeaderValue::from_static("no-store")),
        ],
        text,
    )
        .into_response()
}

fn bearer_token(headers: &HeaderMap) -> Option<String> {
    let value = headers.get(AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = value.split_at_checked(BEARER.len())?;
    (scheme.eq_ignore_ascii_case(BEARER) && !token.is_empty()).then(|| token.to_owned())
}

fn frame_response(served: ServedFrame) -> Response {
    let ServedFrame {
        bmp,
        hash,
        device,
        rendered_at,
    } = served;
    let mut response = Response::new(Body::from(bmp));
    let headers = response.headers_mut();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("image/bmp"));
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));

    let mut set = |name: &'static str, value: String| {
        if let Ok(value) = HeaderValue::from_str(&value) {
            headers.insert(name, value);
        }
    };
    set(ETAG.as_str(), format!("\"{hash}\""));
    set("x-inkslate-hash", hash);
    set("x-inkslate-device", device.id.to_string());
    set("x-inkslate-profile", device.profile_id);
    if let Some(rendered_at) = rendered_at {
        set("x-inkslate-rendered-at", rendered_at);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(authorization: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, authorization.parse().unwrap());
        headers
    }

    #[test]
    fn bearer_parsing() {
        assert_eq!(bearer_token(&headers("Bearer abc")).as_deref(), Some("abc"));
        assert_eq!(bearer_token(&headers("bearer abc")).as_deref(), Some("abc"));
        for bad in ["Bearer ", "Bearer", "Basic abc", "abc", ""] {
            assert_eq!(bearer_token(&headers(bad)), None, "{bad:?}");
        }
        assert_eq!(bearer_token(&HeaderMap::new()), None);
    }
}

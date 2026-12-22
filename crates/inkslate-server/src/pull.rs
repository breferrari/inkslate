use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, RawQuery, Request, State};
use axum::http::header::{AUTHORIZATION, CACHE_CONTROL, CONTENT_TYPE, ETAG};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};

use crate::dock::{Pressed, ServedCover, ServedFrame, ServedScreen};
use crate::limit::RateLimiter;
use crate::listen::guarded;
use crate::{Dock, Result, log};

/// The query that asks the screen route for the reader's deck.
const DECK_QUERY: &str = "deck";

/// The query that asks the frame route for the cover of the reader's page.
const COVER_QUERY: &str = "cover";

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

/// The public pull listener: `GET` and `HEAD` on `/d/{device_id}/frame.bmp`,
/// with `?cover` for the picture on the reader's page,
/// and `/d/{device_id}/screen`, with `?deck` for the pages that follow the
/// screen, and `POST` on `/d/{device_id}/action`, each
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

async fn guard(State(state): State<PullState>, request: Request, next: Next) -> Response {
    guarded(&state.limiter, None, request, next).await
}

async fn frame(
    State(state): State<PullState>,
    Path(device_id): Path<String>,
    RawQuery(query): RawQuery,
    headers: HeaderMap,
) -> Response {
    if query.as_deref() == Some(COVER_QUERY) {
        return cover(state, device_id, &headers).await;
    }
    let pulled = with_token(&headers, move |token| state.dock.pull(&device_id, token)).await;
    match pulled {
        Ok(Some(served)) => frame_response(served),
        Ok(None) => StatusCode::UNAUTHORIZED.into_response(),
        Err(status) => status.into_response(),
    }
}

async fn cover(state: PullState, device_id: String, headers: &HeaderMap) -> Response {
    let pulled = with_token(headers, move |token| {
        state.dock.pull_cover(&device_id, token)
    })
    .await;
    match pulled {
        Ok(ServedCover::Bmp(bmp)) => (
            [
                (CONTENT_TYPE, HeaderValue::from_static("image/bmp")),
                (CACHE_CONTROL, HeaderValue::from_static("no-store")),
            ],
            bmp,
        )
            .into_response(),
        Ok(ServedCover::Absent) => StatusCode::NOT_FOUND.into_response(),
        Ok(ServedCover::Denied) => StatusCode::UNAUTHORIZED.into_response(),
        Err(status) => status.into_response(),
    }
}

async fn screen(
    State(state): State<PullState>,
    Path(device_id): Path<String>,
    RawQuery(query): RawQuery,
    headers: HeaderMap,
) -> Response {
    if query.as_deref() == Some(DECK_QUERY) {
        return deck(state, device_id, &headers).await;
    }
    let pulled = with_token(&headers, move |token| {
        state.dock.pull_screen(&device_id, token)
    })
    .await;
    match pulled {
        Ok(ServedScreen::Text(text)) => page(StatusCode::OK, text),
        Ok(ServedScreen::Absent) => StatusCode::NOT_FOUND.into_response(),
        Ok(ServedScreen::Denied) => StatusCode::UNAUTHORIZED.into_response(),
        Err(status) => status.into_response(),
    }
}

async fn deck(state: PullState, device_id: String, headers: &HeaderMap) -> Response {
    let pulled = with_token(headers, move |token| {
        state.dock.pull_deck(&device_id, token)
    })
    .await;
    match pulled {
        Ok(Some(text)) => page(StatusCode::OK, text),
        Ok(None) => StatusCode::UNAUTHORIZED.into_response(),
        Err(status) => status.into_response(),
    }
}

async fn action(
    State(state): State<PullState>,
    Path(device_id): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let pressed = with_token(&headers, move |token| {
        state.dock.press(&device_id, token, &body)
    })
    .await;
    match pressed {
        Ok(Pressed::Accepted(text)) => page(StatusCode::OK, text.unwrap_or_default()),
        Ok(Pressed::Stale(text)) => page(StatusCode::CONFLICT, text.unwrap_or_default()),
        Ok(Pressed::Refused) => StatusCode::FORBIDDEN.into_response(),
        Ok(Pressed::Denied) => StatusCode::UNAUTHORIZED.into_response(),
        Err(status) => status.into_response(),
    }
}

/// Runs `work` with the request's bearer token, off the async threads. The
/// error is the status to answer when there is no token or the work failed.
async fn with_token<T: Send + 'static>(
    headers: &HeaderMap,
    work: impl FnOnce(&str) -> Result<T> + Send + 'static,
) -> std::result::Result<T, StatusCode> {
    let token = bearer_token(headers).ok_or(StatusCode::UNAUTHORIZED)?;
    match tokio::task::spawn_blocking(move || work(&token)).await {
        Ok(Ok(done)) => Ok(done),
        Ok(Err(error)) => {
            log::error(error);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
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

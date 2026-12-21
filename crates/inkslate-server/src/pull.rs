mod limit;

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::Body;
use axum::extract::{ConnectInfo, Path, Request, State};
use axum::http::header::{AUTHORIZATION, CACHE_CONTROL, CONTENT_TYPE, ETAG};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use tokio::net::TcpListener;

use crate::dock::ServedFrame;
use crate::{Dock, Error, Result, clock};
use limit::RateLimiter;

const FORWARDED_FOR: &str = "x-forwarded-for";
const BEARER: &str = "bearer ";

/// How often the scheduler looks for playlists that are due.
const TICK: Duration = Duration::from_secs(15);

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

/// The public frame listener: `GET` and `HEAD` on `/d/{device_id}/frame.bmp`
/// behind a bearer token, and nothing else.
pub fn pull_router(dock: Arc<Dock>, config: PullConfig) -> Router {
    let state = PullState {
        dock,
        limiter: Arc::new(RateLimiter::new(config.requests_per_minute)),
    };
    Router::new()
        .route("/d/{device_id}/frame.bmp", get(frame))
        .fallback(|| async { StatusCode::NOT_FOUND })
        .layer(middleware::from_fn_with_state(state.clone(), guard))
        .with_state(state)
}

/// Runs the frame listener on localhost until Ctrl+C.
///
/// It binds to the loopback address only. Tailscale Funnel is the one way in
/// from outside this machine.
///
/// # Errors
///
/// [`Error::Bind`] when the port is taken, and [`Error::Serve`] when the
/// runtime cannot start or the listener fails.
pub fn serve_frames(dock: Arc<Dock>, config: PullConfig) -> Result<()> {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, config.port));
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(Error::Serve)?;
    runtime.block_on(async {
        let listener = TcpListener::bind(address)
            .await
            .map_err(|source| Error::Bind { address, source })?;
        let scheduler = tokio::spawn(run_playlists(Arc::clone(&dock)));
        let app = pull_router(dock, config).into_make_service_with_connect_info::<SocketAddr>();
        let served = axum::serve(listener, app)
            .with_graceful_shutdown(async {
                let _ = tokio::signal::ctrl_c().await;
            })
            .await
            .map_err(Error::Serve);
        scheduler.abort();
        served
    })
}

/// Moves due playlists on, and writes one log line for each that moved.
async fn run_playlists(dock: Arc<Dock>) {
    let mut timer = tokio::time::interval(TICK);
    loop {
        timer.tick().await;
        let dock = Arc::clone(&dock);
        let ticks = tokio::task::spawn_blocking(move || dock.tick()).await;
        let time = clock::log_time();
        match ticks {
            Ok(Ok(ticks)) => {
                for tick in ticks {
                    match tick.outcome {
                        Ok(frame) => println!(
                            "{time}  playlist  {} now shows {}",
                            tick.device_id, frame.layout
                        ),
                        Err(e) => println!("{time}  playlist  {} failed: {e}", tick.device_id),
                    }
                }
            }
            Ok(Err(e)) => println!("{time}  playlist  failed: {e}"),
            Err(e) => println!("{time}  playlist  failed: {e}"),
        }
    }
}

/// Applies the rate limit and writes one log line per request.
///
/// The line holds the path without its query string and no headers, so a
/// token never reaches the log.
async fn guard(State(state): State<PullState>, request: Request, next: Next) -> Response {
    let client = client_address(&request);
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

/// The address the request came from. Behind Funnel the peer is the local
/// proxy, which passes the real client in `X-Forwarded-For`.
fn client_address(request: &Request) -> IpAddr {
    let forwarded = request
        .headers()
        .get(FORWARDED_FOR)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(',').next())
        .and_then(|first| first.trim().parse().ok());
    let peer = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ConnectInfo(address)| address.ip());
    forwarded
        .or(peer)
        .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED))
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

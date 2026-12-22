use std::future::Future;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::Router;
use axum::extract::{ConnectInfo, Request};
use axum::http::{Extensions, HeaderMap, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use tokio::net::TcpListener;
use tokio::sync::watch;

use crate::limit::RateLimiter;
use crate::{Dock, Error, McpConfig, PullConfig, Result, log, mcp_router, pull_router};

const FORWARDED_FOR: &str = "x-forwarded-for";

/// How often the scheduler looks for playlists that are due.
const TICK: Duration = Duration::from_secs(15);

/// Which listeners to run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ServeConfig {
    /// The frame pull listener.
    pub pull: PullConfig,
    /// The MCP listener, or `None` to leave it off.
    pub mcp: Option<McpConfig>,
}

/// Runs the listeners and the playlist scheduler until Ctrl+C.
///
/// Every listener binds to the loopback address only. Tailscale is the one
/// way in from outside this machine: Funnel for the frame pull, `serve` for
/// MCP.
///
/// # Errors
///
/// [`Error::Bind`] when a port is taken, and [`Error::Serve`] when the
/// runtime cannot start or a listener fails.
pub fn serve(dock: Arc<Dock>, config: ServeConfig) -> Result<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(Error::Serve)?;
    runtime.block_on(async {
        let pull = bind(config.pull.port).await?;
        let mcp = match &config.mcp {
            Some(mcp) => Some(bind(mcp.port).await?),
            None => None,
        };
        // Not before the ports are taken: they tell a second host from the
        // first, whose commands still run.
        match dock.abandon_runs() {
            Ok(names) => {
                for name in names {
                    log::line(format_args!(
                        "press  {name}: the last host stopped during it"
                    ));
                }
            }
            Err(e) => log::error(e),
        }
        let (stop, stopped) = watch::channel(false);
        tokio::spawn(async move {
            let _ = tokio::signal::ctrl_c().await;
            let _ = stop.send(true);
        });
        let scheduler = tokio::spawn(run_playlists(Arc::clone(&dock)));

        let frames = run(
            pull,
            pull_router(Arc::clone(&dock), config.pull),
            stopped.clone(),
        );
        let served = match (mcp, config.mcp) {
            (Some(listener), Some(mcp)) => {
                let control = run(listener, mcp_router(dock, mcp), stopped);
                tokio::try_join!(frames, control).map(|_| ())
            }
            _ => frames.await,
        };
        scheduler.abort();
        served
    })
}

async fn bind(port: u16) -> Result<TcpListener> {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    TcpListener::bind(address)
        .await
        .map_err(|source| Error::Bind { address, source })
}

fn run(
    listener: TcpListener,
    router: Router,
    mut stopped: watch::Receiver<bool>,
) -> impl Future<Output = Result<()>> {
    let app = router.into_make_service_with_connect_info::<SocketAddr>();
    async move {
        axum::serve(listener, app)
            .with_graceful_shutdown(async move {
                let _ = stopped.wait_for(|stop| *stop).await;
            })
            .await
            .map_err(Error::Serve)
    }
}

/// Moves due playlists on, and writes one log line for each that moved.
async fn run_playlists(dock: Arc<Dock>) {
    let mut timer = tokio::time::interval(TICK);
    loop {
        timer.tick().await;
        let dock = Arc::clone(&dock);
        let ticks = tokio::task::spawn_blocking(move || dock.tick()).await;
        match ticks {
            Ok(Ok(ticks)) => {
                for tick in ticks {
                    match tick.outcome {
                        Ok(frame) => log::line(format_args!(
                            "playlist  {} now shows {}",
                            tick.device_id, frame.layout
                        )),
                        Err(e) => {
                            log::line(format_args!("playlist  {} failed: {e}", tick.device_id));
                        }
                    }
                }
            }
            Ok(Err(e)) => log::line(format_args!("playlist  failed: {e}")),
            Err(e) => log::line(format_args!("playlist  failed: {e}")),
        }
    }
}

/// Answers `refused` when it is given, applies the rate limit, and writes one
/// log line per request. A refused request does not count towards the limit.
///
/// The line holds the path without its query string, and no headers or body,
/// so a token never reaches the log.
pub(crate) async fn guarded(
    limiter: &RateLimiter,
    refused: Option<StatusCode>,
    request: Request,
    next: Next,
) -> Response {
    let client = client_address(request.headers(), request.extensions());
    let method = request.method().clone();
    let path = request.uri().path().to_owned();

    let response = if let Some(status) = refused {
        status.into_response()
    } else if limiter.allow(client, Instant::now()) {
        next.run(request).await
    } else {
        StatusCode::TOO_MANY_REQUESTS.into_response()
    };
    log::line(format_args!(
        "{client}  {method} {path}  {}",
        response.status().as_u16()
    ));
    response
}

/// The address a request came from. Behind Tailscale the peer is the local
/// proxy, which passes the real client in `X-Forwarded-For`.
fn client_address(headers: &HeaderMap, extensions: &Extensions) -> IpAddr {
    let forwarded = headers
        .get(FORWARDED_FOR)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(',').next())
        .and_then(|first| first.trim().parse().ok());
    let peer = extensions
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ConnectInfo(address)| address.ip());
    forwarded
        .or(peer)
        .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED))
}

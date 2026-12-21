//! The frame pull listener, driven through its router without a socket.

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, Response, StatusCode};
use http_body_util::BodyExt;
use inkslate_core::{DataDir, DeviceId, DeviceRegistry, NewDevice, ProfileRegistry, PullOutcome};
use inkslate_render::{CommandPayload, Layout, Output, UpNext};
use inkslate_server::{Dock, PullConfig, pull_router};
use tempfile::TempDir;
use tower::ServiceExt;

const FRAME: &str = "/d/desk/frame.bmp";
const X4_PRO_FRAME_BYTES: usize = 96_070;

struct Host {
    _temp: TempDir,
    data: DataDir,
    dock: Arc<Dock>,
    token: String,
}

impl Host {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let data = DataDir::at(temp.path());
        let profiles = ProfileRegistry::builtin().unwrap();
        let mut devices = DeviceRegistry::default();
        let new = NewDevice::new(DeviceId::new("desk").unwrap(), "xteink-x4-pro");
        let token = devices
            .add(new, &profiles)
            .unwrap()
            .pull_token
            .expose()
            .to_owned();
        devices.save(&data.devices_file()).unwrap();
        Self {
            dock: Arc::new(Dock::open(data.clone()).unwrap()),
            _temp: temp,
            data,
            token,
        }
    }

    fn router(&self) -> Router {
        self.router_with_limit(1000)
    }

    fn router_with_limit(&self, requests_per_minute: u32) -> Router {
        let config = PullConfig {
            requests_per_minute,
            ..PullConfig::default()
        };
        pull_router(Arc::clone(&self.dock), config)
    }

    fn set_command(&self) {
        let payload = CommandPayload {
            up_next: Some(UpNext {
                title: "Release review".into(),
                detail: "22:00".into(),
            }),
            feeds: Vec::new(),
        };
        self.dock
            .set_layout(None, Layout::Command(payload), Output::default())
            .unwrap();
    }
}

fn request(method: Method, uri: &str, token: Option<&str>) -> Request<Body> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    builder.body(Body::empty()).unwrap()
}

async fn send(router: Router, request: Request<Body>) -> Response<Body> {
    router.oneshot(request).await.unwrap()
}

async fn status(host: &Host, method: Method, uri: &str, token: Option<&str>) -> StatusCode {
    send(host.router(), request(method, uri, token))
        .await
        .status()
}

async fn body(response: Response<Body>) -> Vec<u8> {
    response
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes()
        .to_vec()
}

fn header<'a>(response: &'a Response<Body>, name: &str) -> &'a str {
    response.headers().get(name).unwrap().to_str().unwrap()
}

#[tokio::test]
async fn serves_stored_frame() {
    let host = Host::new();
    host.set_command();
    let stored = host
        .data
        .read_frame(&DeviceId::new("desk").unwrap())
        .unwrap()
        .unwrap();

    let response = send(
        host.router(),
        request(Method::GET, FRAME, Some(&host.token)),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(header(&response, "content-type"), "image/bmp");
    assert_eq!(header(&response, "cache-control"), "no-store");
    assert_eq!(header(&response, "x-inkslate-device"), "desk");
    assert_eq!(header(&response, "x-inkslate-profile"), "xteink-x4-pro");
    assert!(header(&response, "x-inkslate-rendered-at").ends_with('Z'));
    let hash = header(&response, "x-inkslate-hash").to_owned();
    assert_eq!(hash.len(), 64);
    assert_eq!(header(&response, "etag"), format!("\"{hash}\""));

    let served = body(response).await;
    assert_eq!(served.len(), X4_PRO_FRAME_BYTES);
    assert_eq!(served, stored);
}

#[tokio::test]
async fn head_has_no_body() {
    let host = Host::new();
    host.set_command();
    let response = send(
        host.router(),
        request(Method::HEAD, FRAME, Some(&host.token)),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(header(&response, "content-type"), "image/bmp");
    assert!(body(response).await.is_empty());
}

#[tokio::test]
async fn placeholder_before_first_render() {
    let host = Host::new();
    let response = send(
        host.router(),
        request(Method::GET, FRAME, Some(&host.token)),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.headers().get("x-inkslate-rendered-at").is_none());
    let served = body(response).await;
    assert_eq!(served.len(), X4_PRO_FRAME_BYTES);
    assert_eq!(&served[..2], b"BM");
}

#[tokio::test]
async fn unauthorized_is_uniform() {
    let host = Host::new();
    let other = "a".repeat(43);
    let cases = [
        (FRAME, None),
        (FRAME, Some(other.as_str())),
        (FRAME, Some("")),
        ("/d/attic/frame.bmp", Some(host.token.as_str())),
        ("/d/DESK/frame.bmp", Some(host.token.as_str())),
        ("/d//frame.bmp", Some(host.token.as_str())),
    ];
    for (uri, token) in cases {
        let response = send(host.router(), request(Method::GET, uri, token)).await;
        assert_eq!(
            response.status(),
            StatusCode::UNAUTHORIZED,
            "{uri} {token:?}"
        );
        assert!(body(response).await.is_empty());
    }
}

#[tokio::test]
async fn token_only_in_header() {
    let host = Host::new();
    let in_query = format!("{FRAME}?token={}", host.token);
    assert_eq!(
        status(&host, Method::GET, &in_query, None).await,
        StatusCode::UNAUTHORIZED
    );

    let in_path = format!("/d/desk/{}/frame.bmp", host.token);
    assert_eq!(
        status(&host, Method::GET, &in_path, None).await,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn other_paths_not_found() {
    let host = Host::new();
    let token = Some(host.token.as_str());
    for uri in [
        "/",
        "/d/desk",
        "/d/desk/status.json",
        "/d/desk/frame.bmp/x",
        "/.env",
    ] {
        assert_eq!(
            status(&host, Method::GET, uri, token).await,
            StatusCode::NOT_FOUND,
            "{uri}"
        );
    }
}

#[tokio::test]
async fn writes_not_allowed() {
    let host = Host::new();
    let token = Some(host.token.as_str());
    for method in [Method::POST, Method::PUT, Method::DELETE, Method::PATCH] {
        let code = status(&host, method.clone(), FRAME, token).await;
        assert_eq!(code, StatusCode::METHOD_NOT_ALLOWED, "{method}");
    }
}

#[tokio::test]
async fn rate_limit() {
    let host = Host::new();
    let router = host.router_with_limit(3);
    let pull = |address: &'static str| {
        let mut request = request(Method::GET, FRAME, Some(&host.token));
        request
            .headers_mut()
            .insert("x-forwarded-for", address.parse().unwrap());
        send(router.clone(), request)
    };
    for _ in 0..3 {
        assert_eq!(pull("203.0.113.7").await.status(), StatusCode::OK);
    }
    assert_eq!(
        pull("203.0.113.7").await.status(),
        StatusCode::TOO_MANY_REQUESTS
    );
    assert_eq!(pull("203.0.113.8, 10.0.0.1").await.status(), StatusCode::OK);
}

#[tokio::test]
async fn rotated_token_applies_at_once() {
    let host = Host::new();
    let profiles = ProfileRegistry::builtin().unwrap();
    let path = host.data.devices_file();
    let mut devices = DeviceRegistry::load(&path, &profiles).unwrap();
    let id = DeviceId::new("desk").unwrap();
    let new = devices.rotate_token(&id).unwrap().expose().to_owned();
    devices.save(&path).unwrap();

    assert_eq!(
        status(&host, Method::GET, FRAME, Some(&host.token)).await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        status(&host, Method::GET, FRAME, Some(&new)).await,
        StatusCode::OK
    );
}

#[tokio::test]
async fn pull_does_not_change_frame() {
    let host = Host::new();
    host.set_command();
    let first = body(
        send(
            host.router(),
            request(Method::GET, FRAME, Some(&host.token)),
        )
        .await,
    )
    .await;
    let second = body(
        send(
            host.router(),
            request(Method::GET, FRAME, Some(&host.token)),
        )
        .await,
    )
    .await;
    assert_eq!(first, second);
}

#[tokio::test]
async fn pulls_are_recorded() {
    let host = Host::new();
    assert_eq!(host.dock.status(None).unwrap().last_pull, None);

    send(host.router(), request(Method::GET, FRAME, Some("wrong"))).await;
    assert_eq!(host.dock.status(None).unwrap().last_pull, None);

    send(
        host.router(),
        request(Method::GET, FRAME, Some(&host.token)),
    )
    .await;
    let placeholder = host.dock.status(None).unwrap().last_pull.unwrap();
    assert_eq!(placeholder.outcome, PullOutcome::Placeholder);

    host.set_command();
    let response = send(
        host.router(),
        request(Method::GET, FRAME, Some(&host.token)),
    )
    .await;
    let status = host.dock.status(None).unwrap();
    let pull = status.last_pull.unwrap();
    assert_eq!(pull.outcome, PullOutcome::Frame);
    assert_eq!(pull.hash, header(&response, "x-inkslate-hash"));
    assert_eq!(pull.hash, status.frame.unwrap().hash);
}

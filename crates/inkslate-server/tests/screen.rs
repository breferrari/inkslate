//! Screen descriptions: written with a layout's frame, removed for an image,
//! and served to a reader that has the pull token.

use std::fs;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, Response, StatusCode};
use http_body_util::BodyExt;
use inkslate_core::{DataDir, DeviceId, DeviceRegistry, NewDevice, ProfileRegistry, PullOutcome};
use inkslate_render::{FocusPayload, Layout, MAX_DESCRIPTION_BYTES, Output};
use inkslate_server::{Dock, ImageRequest, PlaylistRequest, PullConfig, pull_router};
use tempfile::TempDir;
use tower::ServiceExt;

const SCREEN: &str = "/d/desk/screen";
const PNG: &[u8] = include_bytes!("../../../testdata/gradient-96x64.png");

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
        fs::create_dir_all(data.media_dir()).unwrap();
        fs::write(data.media_dir().join("art.png"), PNG).unwrap();
        Self {
            dock: Arc::new(Dock::open(data.clone()).unwrap()),
            _temp: temp,
            data,
            token,
        }
    }

    fn router(&self, requests_per_minute: u32) -> Router {
        let config = PullConfig {
            requests_per_minute,
            ..PullConfig::default()
        };
        pull_router(Arc::clone(&self.dock), config)
    }

    fn set_focus(&self) {
        let payload = FocusPayload {
            session: "Deep work".into(),
            target: "Write tests".into(),
            progress: String::new(),
            sessions: None,
            next: None,
            starts: None,
            ends: Some("14:35".into()),
        };
        self.dock
            .set_layout(None, Layout::Focus(payload), Output::default())
            .unwrap();
    }

    fn set_image(&self) {
        let request: ImageRequest = serde_json::from_str(r#"{ "file_path": "art.png" }"#).unwrap();
        self.dock.set_image(None, &request).unwrap();
    }

    fn stored(&self) -> Option<String> {
        let path = self.data.root().join("frames/desk/screen.txt");
        fs::read_to_string(path).ok()
    }

    async fn get(&self, uri: &str, token: Option<&str>) -> Response<Body> {
        let mut builder = Request::builder().method(Method::GET).uri(uri);
        if let Some(token) = token {
            builder = builder.header("authorization", format!("Bearer {token}"));
        }
        let request = builder.body(Body::empty()).unwrap();
        self.router(1000).oneshot(request).await.unwrap()
    }
}

async fn text(response: Response<Body>) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[test]
fn layout_writes_description() {
    let host = Host::new();
    assert_eq!(host.stored(), None);
    host.set_focus();
    let stored = host.stored().unwrap();
    assert!(stored.starts_with("inkslate 3\nband FOCUS\n"));
    assert!(stored.contains("text bold Write tests\ntext small ENDS AT\ndigits 14 35\n"));
    assert!(!stored.contains("\nnow "));
}

#[test]
fn image_removes_description() {
    let host = Host::new();
    host.set_focus();
    host.set_image();
    assert_eq!(host.stored(), None);
}

#[test]
fn chart_removes_description() {
    let host = Host::new();
    host.set_focus();
    host.dock.set_chart(None).unwrap();
    assert_eq!(host.stored(), None);
}

#[test]
fn playlist_steps_follow() {
    let host = Host::new();
    let playlist: PlaylistRequest = serde_json::from_str(
        r#"{
            "interval_seconds": 600,
            "entries": [
                { "layout": "focus", "payload": { "session": "Deep work", "target": "Write tests" } },
                { "layout": "image", "file_path": "art.png" }
            ]
        }"#,
    )
    .unwrap();
    host.dock.set_playlist(None, &playlist).unwrap();
    assert!(host.stored().is_some(), "the first entry is a layout");
    host.dock.advance_playlist(None).unwrap();
    assert_eq!(host.stored(), None, "the second is an image");
    host.dock.advance_playlist(None).unwrap();
    assert!(host.stored().is_some(), "back to the layout");
}

#[tokio::test]
async fn serves_description() {
    let host = Host::new();
    host.set_focus();
    let response = host.get(SCREEN, Some(&host.token)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let headers = response.headers();
    assert_eq!(headers["content-type"], "text/plain; charset=utf-8");
    assert_eq!(headers["cache-control"], "no-store");
    let served = text(response).await;
    let (described, answered) = served.split_at(served.len() - "now 00:00\n".len());
    assert_eq!(described, host.stored().unwrap());
    let time = answered.strip_prefix("now ").unwrap().trim_end();
    assert_eq!(time.len(), 5);
    assert!(
        time.bytes()
            .enumerate()
            .all(|(at, byte)| (at == 2) == (byte == b':'))
    );
}

#[tokio::test]
async fn served_within_limit() {
    let host = Host::new();
    let long = "long ".repeat(200);
    let payload = FocusPayload {
        session: long.clone(),
        target: long.clone(),
        progress: long.clone(),
        sessions: None,
        next: Some(long),
        starts: None,
        ends: Some("14:35".into()),
    };
    host.dock
        .set_layout(None, Layout::Focus(payload), Output::default())
        .unwrap();
    let served = text(host.get(SCREEN, Some(&host.token)).await).await;
    assert!(served.len() <= MAX_DESCRIPTION_BYTES);
    assert!(served.contains("\nnow "));
}

#[tokio::test]
async fn head_has_no_body() {
    let host = Host::new();
    host.set_focus();
    let request = Request::builder()
        .method(Method::HEAD)
        .uri(SCREEN)
        .header("authorization", format!("Bearer {}", host.token))
        .body(Body::empty())
        .unwrap();
    let response = host.router(1000).oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(text(response).await.is_empty());
}

#[tokio::test]
async fn unauthorized_is_uniform() {
    let host = Host::new();
    host.set_focus();
    let other = "a".repeat(43);
    let cases = [
        (SCREEN, None),
        (SCREEN, Some(other.as_str())),
        ("/d/attic/screen", Some(host.token.as_str())),
    ];
    for (uri, token) in cases {
        let response = host.get(uri, token).await;
        assert_eq!(
            response.status(),
            StatusCode::UNAUTHORIZED,
            "{uri} {token:?}"
        );
        assert!(text(response).await.is_empty());
    }
}

#[tokio::test]
async fn absent_is_not_found() {
    let host = Host::new();
    let token = Some(host.token.as_str());
    assert_eq!(
        host.get(SCREEN, token).await.status(),
        StatusCode::NOT_FOUND
    );
    host.set_image();
    assert_eq!(
        host.get(SCREEN, token).await.status(),
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn absent_hides_from_wrong_token() {
    let host = Host::new();
    let other = "a".repeat(43);
    let response = host.get(SCREEN, Some(&other)).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn rate_limit() {
    let host = Host::new();
    host.set_focus();
    let router = host.router(2);
    let mut codes = Vec::new();
    for _ in 0..3 {
        let request = Request::builder()
            .uri(SCREEN)
            .header("authorization", format!("Bearer {}", host.token))
            .body(Body::empty())
            .unwrap();
        codes.push(router.clone().oneshot(request).await.unwrap().status());
    }
    assert_eq!(
        codes,
        [
            StatusCode::OK,
            StatusCode::OK,
            StatusCode::TOO_MANY_REQUESTS
        ]
    );
}

#[tokio::test]
async fn other_paths_not_found() {
    let host = Host::new();
    host.set_focus();
    let token = Some(host.token.as_str());
    for uri in ["/d/desk/screen/x", "/d/desk/screen.txt", "/screen"] {
        assert_eq!(
            host.get(uri, token).await.status(),
            StatusCode::NOT_FOUND,
            "{uri}"
        );
    }
}

#[tokio::test]
async fn pull_is_recorded() {
    let host = Host::new();
    host.set_focus();
    host.get(SCREEN, Some(&host.token)).await;
    let pull = host.dock.status(None).unwrap().last_screen_pull.unwrap();
    assert_eq!(pull.outcome, PullOutcome::Screen);
}

#[tokio::test]
async fn absent_is_not_recorded() {
    let host = Host::new();
    host.get(SCREEN, Some(&host.token)).await;
    assert!(host.dock.status(None).unwrap().last_screen_pull.is_none());
}

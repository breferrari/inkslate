//! A dock whose reader signs its presses, and the requests it sends.

use std::ops::Deref;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, Response};
use hmac::{Hmac, Mac};
use inkslate_core::{DeviceId, DeviceRegistry, ProfileRegistry, hex};
use inkslate_server::Dock;
use sha2::Sha256;
use tower::ServiceExt;

use super::text;

pub const SCREEN: &str = "/d/desk/screen";
pub const FRAME: &str = "/d/desk/frame.bmp";
pub const ACTION: &str = "/d/desk/action";

/// The time on the host's clock. It stands still, so that a macropad's page
/// does not change during a test, and is the first second of one.
pub fn noon() -> u64 {
    1_800_000_000
}

/// A dock and the action secret of its reader.
pub struct Host {
    pub base: super::Host,
    pub secret: String,
}

impl Deref for Host {
    type Target = super::Host;

    fn deref(&self) -> &super::Host {
        &self.base
    }
}

impl Host {
    pub fn new() -> Self {
        let host = Self::without_actions();
        let profiles = ProfileRegistry::builtin().unwrap();
        let mut devices = DeviceRegistry::load(&host.data.devices_file(), &profiles).unwrap();
        let secret = devices.enable_actions(&desk()).unwrap().expose().to_owned();
        devices.save(&host.data.devices_file()).unwrap();
        Self { secret, ..host }
    }

    pub fn without_actions() -> Self {
        let mut base = super::Host::desk();
        base.dock = Arc::new(Dock::open(base.data.clone()).unwrap().with_clock(noon));
        Self {
            base,
            secret: String::new(),
        }
    }

    pub fn sign(&self, signed: &str) -> String {
        let mut mac = Hmac::<Sha256>::new_from_slice(self.secret.as_bytes()).unwrap();
        mac.update(signed.as_bytes());
        hex(&mac.finalize().into_bytes())
    }

    pub fn press(&self, page: &str, action: &str, count: u64) -> String {
        let signed = format!("press 1\npage {page}\naction {action}\ncount {count}\n");
        let mac = self.sign(&signed);
        format!("{signed}mac {mac}\n")
    }

    pub async fn get(&self, uri: &str) -> Response<Body> {
        let request = Request::builder()
            .method(Method::GET)
            .uri(uri)
            .header("authorization", format!("Bearer {}", self.tokens[0]))
            .body(Body::empty())
            .unwrap();
        self.pull_router(1000).oneshot(request).await.unwrap()
    }

    pub async fn post(&self, token: Option<&str>, body: String) -> Response<Body> {
        let mut builder = Request::builder().method(Method::POST).uri(ACTION);
        if let Some(token) = token {
            builder = builder.header("authorization", format!("Bearer {token}"));
        }
        let request = builder.body(Body::from(body)).unwrap();
        self.pull_router(1000).oneshot(request).await.unwrap()
    }

    pub async fn send(&self, body: String) -> Response<Body> {
        self.post(Some(&self.tokens[0]), body).await
    }

    pub async fn screen(&self) -> String {
        text(self.get(SCREEN).await).await
    }

    /// The page id and the counter of the page the reader is served.
    pub async fn mark(&self) -> (String, u64) {
        mark_in(&self.screen().await)
    }

    /// Whether the last line of a served page is its tag.
    pub fn tagged(&self, served: &str) -> bool {
        let Some(at) = served.len().checked_sub(69) else {
            return false;
        };
        let (body, last) = served.split_at(at);
        last.strip_prefix("tag ")
            .and_then(|tag| tag.strip_suffix('\n'))
            == Some(&self.sign(body))
    }
}

pub fn desk() -> DeviceId {
    DeviceId::new("desk").unwrap()
}

/// The page id and the counter of a served page.
pub fn mark_in(screen: &str) -> (String, u64) {
    let line = |name: &str| {
        screen
            .lines()
            .find_map(|line| line.strip_prefix(name))
            .unwrap_or_else(|| panic!("no {name:?} line in {screen:?}"))
            .to_owned()
    };
    (line("page "), line("count ").parse().unwrap())
}

//! What the server tests share. Each test file uses a part of it, and adds
//! its own steps to [`Host`].
#![allow(dead_code)]

pub mod signed;

use std::fs;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::Response;
use http_body_util::BodyExt;
use inkslate_core::{DataDir, DeviceId, DeviceRegistry, NewDevice, ProfileRegistry};
use inkslate_server::{Dock, PullConfig, pull_router};
use tempfile::TempDir;

pub const PNG: &[u8] = include_bytes!("../../../../testdata/gradient-96x64.png");
pub const PNG_BASE64: &str = "iVBORw0KGgoAAAANSUhEUgAAAAgAAAAICAAAAADhZOFXAAAAEUlEQVR4nGOMYoAAJihNJgMAG34Aao1e6aYAAAAASUVORK5CYII=";

/// A dock on a temporary data directory, with `art.png` in its media
/// directory.
pub struct Host {
    _temp: TempDir,
    pub data: DataDir,
    pub dock: Arc<Dock>,
    /// The pull token of each reader, in the order they were given.
    pub tokens: Vec<String>,
}

impl Host {
    /// A dock with these readers, each an id and a profile. The first is the
    /// primary.
    pub fn with(readers: &[(&str, &str)]) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let data = DataDir::at(temp.path());
        let profiles = ProfileRegistry::builtin().unwrap();
        let mut devices = DeviceRegistry::default();
        let mut tokens = Vec::new();
        for (name, profile) in readers {
            let new = NewDevice::new(DeviceId::new(*name).unwrap(), *profile);
            let device = devices.add(new, &profiles).unwrap();
            tokens.push(device.pull_token.expose().to_owned());
        }
        devices.save(&data.devices_file()).unwrap();
        fs::create_dir_all(data.media_dir()).unwrap();
        fs::write(data.media_dir().join("art.png"), PNG).unwrap();
        Self {
            dock: Arc::new(Dock::open(data.clone()).unwrap()),
            _temp: temp,
            data,
            tokens,
        }
    }

    /// One X4 Pro named `desk`.
    pub fn desk() -> Self {
        Self::with(&[("desk", "xteink-x4-pro")])
    }

    pub fn pull_router(&self, requests_per_minute: u32) -> Router {
        let config = PullConfig {
            requests_per_minute,
            ..PullConfig::default()
        };
        pull_router(Arc::clone(&self.dock), config)
    }
}

pub async fn bytes(response: Response<Body>) -> Vec<u8> {
    let body = response.into_body().collect().await.unwrap();
    body.to_bytes().to_vec()
}

pub async fn text(response: Response<Body>) -> String {
    String::from_utf8(bytes(response).await).unwrap()
}

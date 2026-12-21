//! `Dock::set_image` and album artwork, against a temporary data directory.

use std::fs;

use inkslate_core::{DataDir, DeviceId, DeviceRegistry, NewDevice, ProfileRegistry};
use inkslate_render::{Fit, Layout, MediaPayload, Output, Presentation};
use inkslate_server::{Dock, Error, ImageRequest, ImageSource, MAX_IMAGE_BYTES};
use tempfile::TempDir;

const PNG: &[u8] = include_bytes!("../../../testdata/gradient-96x64.png");
const PNG_BASE64: &str = "iVBORw0KGgoAAAANSUhEUgAAAAgAAAAICAAAAADhZOFXAAAAEUlEQVR4nGOMYoAAJihNJgMAG34Aao1e6aYAAAAASUVORK5CYII=";

struct Host {
    _temp: TempDir,
    data: DataDir,
    dock: Dock,
}

impl Host {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let data = DataDir::at(temp.path());
        let profiles = ProfileRegistry::builtin().unwrap();
        let mut devices = DeviceRegistry::default();
        devices
            .add(
                NewDevice::new(DeviceId::new("desk").unwrap(), "xteink-x4-pro"),
                &profiles,
            )
            .unwrap();
        devices.save(&data.devices_file()).unwrap();
        fs::create_dir_all(data.media_dir()).unwrap();
        Self {
            dock: Dock::open(data.clone()).unwrap(),
            _temp: temp,
            data,
        }
    }

    fn frame(&self) -> Option<Vec<u8>> {
        let id = DeviceId::new("desk").unwrap();
        self.data.read_frame(&id).unwrap()
    }
}

fn request(source: ImageSource) -> ImageRequest {
    ImageRequest {
        source,
        fit: Fit::Cover,
        presentation: Presentation::Gallery,
        title: None,
        caption: None,
        show_stamp: false,
        output: Output::default(),
    }
}

fn media(extra: &str) -> Layout {
    let json = format!(r#"{{"title":"Night Ferry","artist":"Harbor Line"{extra}}}"#);
    Layout::Media(serde_json::from_str::<MediaPayload>(&json).unwrap())
}

#[test]
fn inline_image_is_published() {
    let host = Host::new();
    let meta = host
        .dock
        .set_image(None, &request(ImageSource::Inline(PNG.to_vec())))
        .unwrap();

    assert_eq!(meta.layout, "image");
    assert!(!meta.show_stamp);
    assert_eq!((meta.width, meta.height), (480, 800));
    assert_eq!(host.frame().unwrap().len(), 96_070);
}

#[test]
fn stamp_is_recorded() {
    let host = Host::new();
    let mut request = request(ImageSource::Inline(PNG.to_vec()));
    let plain = host.dock.set_image(None, &request).unwrap();
    request.show_stamp = true;
    let stamped = host.dock.set_image(None, &request).unwrap();

    assert!(stamped.show_stamp);
    assert_ne!(plain.hash, stamped.hash);
}

#[test]
fn media_file_is_published() {
    let host = Host::new();
    fs::write(host.data.media_dir().join("art.png"), PNG).unwrap();
    let source = ImageSource::MediaFile("art.png".into());
    host.dock.set_image(None, &request(source)).unwrap();
    assert!(host.frame().is_some());
}

#[test]
fn file_outside_media_is_refused() {
    let host = Host::new();
    fs::write(host.data.root().join("outside.png"), PNG).unwrap();
    let devices = host.data.devices_file();

    for path in [
        "../outside.png",
        "../devices.json",
        devices.to_str().unwrap(),
    ] {
        let source = ImageSource::MediaFile(path.into());
        let error = host.dock.set_image(None, &request(source)).unwrap_err();
        assert!(matches!(error, Error::Image(_)), "{path}");
    }
    assert!(host.frame().is_none());
}

#[test]
fn oversized_and_broken_images_are_refused() {
    let host = Host::new();
    let oversized = ImageSource::Inline(vec![0; MAX_IMAGE_BYTES + 1]);
    let error = host.dock.set_image(None, &request(oversized)).unwrap_err();
    assert!(matches!(error, Error::Image(_)));

    let broken = ImageSource::Inline(b"not an image".to_vec());
    let error = host.dock.set_image(None, &request(broken)).unwrap_err();
    assert!(matches!(error, Error::Render(_)));
    assert!(host.frame().is_none());
}

#[test]
fn failed_image_keeps_the_last_frame() {
    let host = Host::new();
    host.dock
        .set_image(None, &request(ImageSource::Inline(PNG.to_vec())))
        .unwrap();
    let before = host.frame();

    let broken = ImageSource::Inline(b"not an image".to_vec());
    host.dock.set_image(None, &request(broken)).unwrap_err();
    assert_eq!(host.frame(), before);
}

#[test]
fn artwork_changes_the_media_frame() {
    let host = Host::new();
    fs::write(host.data.media_dir().join("cover.png"), PNG).unwrap();

    let plain = host
        .dock
        .set_layout(None, media(""), Output::default())
        .unwrap();
    let by_path = host
        .dock
        .set_layout(
            None,
            media(r#","artwork_path":"cover.png""#),
            Output::default(),
        )
        .unwrap();
    let inline = format!(r#","artwork_base64":"{PNG_BASE64}""#);
    let by_base64 = host
        .dock
        .set_layout(None, media(&inline), Output::default())
        .unwrap();

    assert_eq!(by_path.layout, "media");
    assert_ne!(plain.hash, by_path.hash);
    assert_ne!(plain.hash, by_base64.hash);
}

#[test]
fn bad_artwork_is_refused() {
    let host = Host::new();
    let both = format!(r#","artwork_path":"cover.png","artwork_base64":"{PNG_BASE64}""#);
    let cases = [
        r#","artwork_path":"../devices.json""#,
        r#","artwork_path":"missing.png""#,
        r#","artwork_base64":"@@@""#,
        both.as_str(),
    ];
    for extra in cases {
        let error = host
            .dock
            .set_layout(None, media(extra), Output::default())
            .unwrap_err();
        assert!(matches!(error, Error::Image(_)), "{extra}");
    }
    assert!(host.frame().is_none());
}

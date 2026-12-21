//! The Command layout, through the public API, at every starter profile's size.

use inkslate_core::{DeviceId, DeviceRegistry, NewDevice, Orientation, ProfileRegistry, Size};
use inkslate_render::{
    CommandPayload, Content, Error, Feed, Layout, Output, Renderer, Target, UpNext, encoded_len,
};

const PIXEL_OFFSET: usize = 70;

fn payload() -> CommandPayload {
    let feed = |name: &str, detail: &str, badge: &str| Feed {
        name: name.into(),
        detail: detail.into(),
        badge: badge.into(),
    };
    CommandPayload {
        up_next: Some(UpNext {
            title: "Release review".into(),
            detail: "22:00 · 25 min".into(),
        }),
        feeds: vec![
            feed("inkslate-host", "Frames current", "OK"),
            feed("ci-runner", "Job 1842 packing", "SYNC"),
            feed("release-watch", "v0.4.1 published", "LIVE"),
        ],
    }
}

fn content(payload: CommandPayload) -> Content {
    Content {
        layout: Layout::Command(payload),
        stamp: Some("Dec 20 · 14:32".into()),
        artwork: None,
    }
}

fn target(profile_id: &str, orientation: Orientation) -> Target {
    let profiles = ProfileRegistry::builtin().unwrap();
    let mut new = NewDevice::new(DeviceId::new("desk").unwrap(), profile_id);
    new.orientation = orientation;
    let mut devices = DeviceRegistry::default();
    let device = devices.add(new, &profiles).unwrap();
    Target::for_device(device, profiles.get(profile_id).unwrap())
}

/// Counts of palette indexes 0 to 3 in an encoded frame.
fn histogram(bmp: &[u8]) -> [usize; 4] {
    let mut counts = [0; 4];
    for byte in &bmp[PIXEL_OFFSET..] {
        for shift in [6, 4, 2, 0] {
            counts[usize::from(byte >> shift & 3)] += 1;
        }
    }
    counts
}

fn ink_in(
    canvas: &inkslate_render::Canvas,
    x: std::ops::Range<u32>,
    y: std::ops::Range<u32>,
) -> usize {
    y.flat_map(|y| x.clone().map(move |x| (x, y)))
        .filter(|&(x, y)| canvas.gray_at(x, y).is_some_and(|gray| gray < 128))
        .count()
}

#[test]
fn every_profile_both_orientations() {
    let renderer = Renderer::new().unwrap();
    let profiles = ProfileRegistry::builtin().unwrap();
    for profile in profiles.iter() {
        for orientation in [
            Orientation::Portrait,
            Orientation::LandscapeCw,
            Orientation::LandscapeCcw,
        ] {
            let target = target(&profile.id, orientation);
            let frame = renderer
                .render(&content(payload()), &target, Output::default())
                .unwrap();
            let served = profile.sleep_screen_size;
            assert_eq!(frame.size, served, "{}", profile.id);
            assert_eq!(frame.bmp.len(), encoded_len(served.width, served.height));

            let [ink, dark, light, paper] = histogram(&frame.bmp);
            assert!(paper > ink && ink > 0, "{} {orientation:?}", profile.id);
            assert!(dark > 0 && light > 0, "{} {orientation:?}", profile.id);
        }
    }
}

#[test]
fn portrait_regions() {
    let renderer = Renderer::new().unwrap();
    let canvas = renderer
        .compose(&content(payload()), Size::new(480, 800))
        .unwrap();

    assert_eq!(ink_in(&canvas, 0..480, 0..4), 480 * 4, "band");
    assert!(
        ink_in(&canvas, 0..480, 4..50) < 480 * 46,
        "name in the band"
    );
    assert_eq!(
        ink_in(&canvas, 16..19, 100..180),
        3 * 80,
        "card's left edge"
    );
    assert!(ink_in(&canvas, 28..460, 100..200) > 2000, "next event");
    assert!(ink_in(&canvas, 380..464, 240..500) > 1000, "pills");
    assert_eq!(ink_in(&canvas, 0..480, 784..800), 0, "bottom margin");
}

#[test]
fn landscape_columns() {
    let renderer = Renderer::new().unwrap();
    let canvas = renderer
        .compose(&content(payload()), Size::new(800, 480))
        .unwrap();

    assert!(
        ink_in(&canvas, 16..392, 60..300) > 2000,
        "next event in the left column"
    );
    assert!(
        ink_in(&canvas, 408..784, 60..470) > 3000,
        "rows in the right column"
    );
    assert_eq!(ink_in(&canvas, 394..406, 60..480), 0, "gutter");
}

#[test]
fn stamp_is_optional() {
    let renderer = Renderer::new().unwrap();
    let paper = |canvas: &inkslate_render::Canvas| {
        (0..54)
            .flat_map(|y| (240..480).map(move |x| (x, y)))
            .filter(|&(x, y)| canvas.gray_at(x, y) != Some(0))
            .count()
    };
    let mut content = content(payload());
    let stamped = renderer.compose(&content, Size::new(480, 800)).unwrap();
    assert!(paper(&stamped) > 200, "the corner says when");
    content.stamp = None;
    let bare = renderer.compose(&content, Size::new(480, 800)).unwrap();
    assert_eq!(paper(&bare), 0, "an empty corner");
}

#[test]
fn long_text_stays_inside() {
    let renderer = Renderer::new().unwrap();
    let mut payload = payload();
    payload.up_next = Some(UpNext {
        title: "Quarterly planning review with the whole platform organisation".into(),
        detail: "22:00 · 25 min · a very long room name that cannot possibly fit here".into(),
    });
    payload.feeds[0].name = "a-feed-name-much-longer-than-the-row-can-hold-at-this-size".into();
    payload.feeds[0].detail =
        "A detail line that runs on well past the right edge of the frame".into();

    for size in [Size::new(480, 800), Size::new(800, 480)] {
        let canvas = renderer.compose(&content(payload.clone()), size).unwrap();
        let margin = size.width - 12..size.width;
        assert_eq!(ink_in(&canvas, margin, 60..size.height), 0, "{size}");
    }
}

#[test]
fn empty_payload_renders() {
    let renderer = Renderer::new().unwrap();
    let canvas = renderer
        .compose(&content(CommandPayload::default()), Size::new(480, 800))
        .unwrap();
    assert!(ink_in(&canvas, 18..140, 14..36) > 200);
    assert_eq!(ink_in(&canvas, 0..480, 60..750), 0);
}

#[test]
fn four_feeds_rejected() {
    let renderer = Renderer::new().unwrap();
    let mut payload = payload();
    payload.feeds.push(payload.feeds[0].clone());
    let result = renderer.compose(&content(payload), Size::new(480, 800));
    assert!(matches!(result, Err(Error::Payload(_))));
}

#[test]
fn payload_json_shape() {
    let json = r#"{
        "layout": "command",
        "payload": {
            "up_next": { "title": "Release review", "detail": "22:00 · 25 min" },
            "feeds": [{ "name": "ci-runner", "detail": "main green", "badge": "OK" }]
        }
    }"#;
    let layout: Layout = serde_json::from_str(json).unwrap();
    let Layout::Command(payload) = layout else {
        panic!("expected the command layout");
    };
    assert_eq!(payload.up_next.unwrap().title, "Release review");
    assert_eq!(payload.feeds[0].badge, "OK");

    let unknown = r#"{ "layout": "command", "payload": { "clock": "21:42" } }"#;
    assert!(serde_json::from_str::<Layout>(unknown).is_err());
}

#[test]
fn placeholder_frame() {
    let renderer = Renderer::new().unwrap();
    for orientation in [Orientation::Portrait, Orientation::LandscapeCw] {
        let target = target("xteink-x3", orientation);
        let frame = renderer.placeholder(&target).unwrap();
        assert_eq!(frame.size, Size::new(528, 792));
        let [ink, dark, _, paper] = histogram(&frame.bmp);
        assert!(paper > ink && ink > 0 && dark > 0);
    }
    assert_eq!(Layout::Command(payload()).name(), "command");
}

#[test]
fn rendering_is_deterministic() {
    let renderer = Renderer::new().unwrap();
    let target = target("xteink-x4-pro", Orientation::Portrait);
    let first = renderer
        .render(&content(payload()), &target, Output::default())
        .unwrap();
    let second = renderer
        .render(&content(payload()), &target, Output::default())
        .unwrap();
    assert_eq!(first, second);
}

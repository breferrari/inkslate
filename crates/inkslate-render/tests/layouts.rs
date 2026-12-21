//! The Focus, Agent Feed, and Now Playing layouts, through the public API.

use inkslate_core::{EVEN_LEVELS, ProfileRegistry, Size};
use inkslate_render::{
    AgentFeedPayload, Canvas, Content, Error, FeedItem, FocusPayload, Layout, MediaPayload, Mode,
    Output, Picture, Renderer, Rotation, Sessions, Target, encoded_len_1bit,
};

const PORTRAIT: Size = Size::new(480, 800);
const LANDSCAPE: Size = Size::new(800, 480);
const LIGHT: u8 = 170;

fn focus() -> FocusPayload {
    FocusPayload {
        session: "Focus session 2 / 4".into(),
        target: "Draft dither notes".into(),
        progress: "2 of 4".into(),
        sessions: Some(Sessions { done: 2, total: 4 }),
        next: Some("panel calibration notes".into()),
        starts: None,
        ends: None,
    }
}

fn feed() -> AgentFeedPayload {
    let item = |sender: &str, timestamp: &str, summary: &str| FeedItem {
        sender: sender.into(),
        timestamp: timestamp.into(),
        summary: summary.into(),
    };
    AgentFeedPayload {
        items: vec![
            item("release-watch", "14:10", "Tag v0.1.0 published"),
            item("ci-runner", "13:52", "Job 1842 finished in 6 min"),
            item("inbox", "13:05", "Two threads need a reply today"),
        ],
    }
}

fn media() -> MediaPayload {
    serde_json::from_str(
        r#"{"title":"Night Ferry","artist":"Harbor Line","album":"Low Tide","source":"Apple Music"}"#,
    )
    .unwrap()
}

fn samples() -> [Layout; 3] {
    [
        Layout::Focus(focus()),
        Layout::AgentFeed(feed()),
        Layout::Media(media()),
    ]
}

fn compose(layout: Layout, size: Size) -> Canvas {
    let content = Content {
        layout,
        stamp: Some("Dec 20 · 14:32".into()),
        artwork: None,
    };
    Renderer::new().unwrap().compose(&content, size).unwrap()
}

fn count(canvas: &Canvas, x: std::ops::Range<u32>, y: std::ops::Range<u32>, gray: u8) -> usize {
    y.flat_map(|y| x.clone().map(move |x| (x, y)))
        .filter(|&(x, y)| canvas.gray_at(x, y) == Some(gray))
        .count()
}

fn non_paper(canvas: &Canvas, x: std::ops::Range<u32>, y: std::ops::Range<u32>) -> usize {
    let area = x.len() * y.len();
    area - count(canvas, x, y, 255)
}

#[test]
fn mono_keeps_text() {
    let renderer = Renderer::new().unwrap();
    let mono = Output {
        mode: Mode::Mono1,
        ..Output::default()
    };
    for size in [PORTRAIT, LANDSCAPE] {
        let target = Target {
            layout_size: size,
            served_size: size,
            rotation: Rotation::None,
            levels: EVEN_LEVELS,
        };
        for layout in samples() {
            let name = layout.name();
            let content = Content {
                layout,
                stamp: Some("Dec 20 · 14:32".into()),
                artwork: None,
            };
            let frame = renderer.render(&content, &target, mono).unwrap();
            assert_eq!(frame.bmp.len(), encoded_len_1bit(size.width, size.height));
            let pixels = (size.width * size.height) as usize;
            let paper: u32 = frame.bmp[62..].iter().map(|byte| byte.count_ones()).sum();
            let ink = pixels.saturating_sub(paper as usize);
            assert!(ink > 3000, "{name} at {size} keeps its text: {ink}");
            assert!(
                ink < pixels / 3,
                "{name} at {size} has no flooded fill: {ink}"
            );
        }
    }
}

#[test]
fn every_profile_size() {
    let profiles = ProfileRegistry::builtin().unwrap();
    for profile in profiles.iter() {
        let portrait = profile.sleep_screen_size;
        let landscape = Size::new(portrait.height, portrait.width);
        for size in [portrait, landscape] {
            for layout in samples() {
                let name = layout.name();
                let canvas = compose(layout, size);
                let ink = count(&canvas, 0..size.width, 0..size.height, 0);
                assert!(ink > 500, "{name} at {size} on {}", profile.id);
            }
        }
    }
}

#[test]
fn names_match_the_spec() {
    let names = samples().map(|layout| layout.name());
    assert_eq!(names, ["focus", "agent_feed", "media"]);
    for layout in samples() {
        let json = serde_json::to_value(&layout).unwrap();
        assert_eq!(json["layout"], layout.name());
        assert_eq!(serde_json::from_value::<Layout>(json).unwrap(), layout);
    }
}

#[test]
fn focus_squares() {
    let canvas = compose(Layout::Focus(focus()), PORTRAIT);
    let rows: Vec<u32> = (60..740)
        .filter(|&y| count(&canvas, 24..60, y..y + 1, 0) == 36)
        .collect();
    assert!(rows.len() >= 36, "a filled square 36 px tall");
    let y = rows[rows.len() / 2];
    assert_eq!(count(&canvas, 72..108, y..y + 1, 0), 36, "second is filled");
    assert_eq!(
        count(&canvas, 120..156, y..y + 1, 0),
        6,
        "third is outlined"
    );
    assert_eq!(
        count(&canvas, 168..204, y..y + 1, 0),
        6,
        "fourth is outlined"
    );
}

#[test]
fn focus_without_squares() {
    let mut payload = focus();
    payload.sessions = None;
    payload.next = None;
    payload.progress = "2 of 4 sessions".into();
    let canvas = compose(Layout::Focus(payload), PORTRAIT);
    assert!(count(&canvas, 24..300, 60..740, 0) > 2000);
}

#[test]
fn focus_bad_sessions_rejected() {
    for (done, total) in [(3, 2), (0, 0), (1, 9)] {
        let mut payload = focus();
        payload.sessions = Some(Sessions { done, total });
        let error = payload.validate().unwrap_err();
        assert!(matches!(error, Error::Payload(_)), "{done} of {total}");
    }
}

#[test]
fn focus_times_checked() {
    for time in ["14:35", "9:05", "00:00", "23:59"] {
        let mut payload = focus();
        payload.starts = Some(time.into());
        payload.ends = Some(time.into());
        assert!(payload.validate().is_ok(), "{time}");
    }
    for time in ["24:00", "12:60", "12:5", "1235", "12:35 ", "+1:05", ""] {
        let mut payload = focus();
        payload.ends = Some(time.into());
        let error = payload.validate().unwrap_err();
        assert!(matches!(error, Error::Payload(_)), "{time}");
    }
}

#[test]
fn focus_without_times_accepted() {
    let payload: FocusPayload =
        serde_json::from_str(r#"{"session":"Deep work","target":"Write tests"}"#).unwrap();
    assert_eq!((payload.starts, payload.ends), (None, None));
}

#[test]
fn feed_highlights_newest() {
    let portrait = compose(Layout::AgentFeed(feed()), PORTRAIT);
    assert!(
        count(&portrait, 0..480, 60..280, LIGHT) > 60_000,
        "first card"
    );
    assert!(
        count(&portrait, 0..480, 310..500, LIGHT) < 3000,
        "second card"
    );

    let landscape = compose(Layout::AgentFeed(feed()), LANDSCAPE);
    assert!(
        count(&landscape, 0..400, 60..420, LIGHT) > 100_000,
        "left half"
    );
    assert!(
        count(&landscape, 420..800, 60..240, LIGHT) < 3000,
        "right half"
    );
    assert!(
        non_paper(&landscape, 420..800, 60..240) > 500,
        "an older card"
    );
}

#[test]
fn feed_long_summary_stays_inside() {
    let mut payload = feed();
    payload.items[1].summary = "word ".repeat(200);
    payload.items[1].sender = "a-sender-name-much-longer-than-the-card-is-wide-at-this-size".into();
    let canvas = compose(Layout::AgentFeed(payload), PORTRAIT);

    assert_eq!(non_paper(&canvas, 468..480, 300..520), 0, "right margin");
    let third = compose(Layout::AgentFeed(feed()), PORTRAIT);
    for y in 540..740 {
        assert_eq!(
            count(&canvas, 0..480, y..y + 1, 0),
            count(&third, 0..480, y..y + 1, 0),
            "third card untouched at row {y}"
        );
    }
}

#[test]
fn feed_empty_and_too_many() {
    compose(Layout::AgentFeed(AgentFeedPayload::default()), PORTRAIT);
    compose(Layout::AgentFeed(AgentFeedPayload::default()), LANDSCAPE);

    let mut payload = feed();
    payload.items.push(payload.items[0].clone());
    let error = payload.validate().unwrap_err();
    assert!(matches!(error, Error::Payload(_)));
}

#[test]
fn media_is_centred() {
    let canvas = compose(Layout::Media(media()), PORTRAIT);
    let left = non_paper(&canvas, 0..240, 60..740);
    let right = non_paper(&canvas, 240..480, 60..740);
    assert!(left > 3000);
    assert!(left.abs_diff(right) < left / 4, "{left} against {right}");
}

#[test]
fn media_accepts_spec_payload() {
    let json = r#"{
        "title": "Night Ferry", "artist": "Harbor Line", "album": "Low Tide",
        "source": "Apple Music", "artwork_base64": null, "artwork_path": null,
        "progress_sec": 84, "duration_sec": 214, "is_playing": true
    }"#;
    let payload: MediaPayload = serde_json::from_str(json).unwrap();
    compose(Layout::Media(payload), PORTRAIT);
}

#[test]
fn media_draws_artwork() {
    let side = 64;
    let artwork = Picture::from_gray(Size::new(side, side), vec![120; (side * side) as usize]);
    let content = Content {
        layout: Layout::Media(media()),
        stamp: None,
        artwork: Some(artwork.unwrap()),
    };
    let renderer = Renderer::new().unwrap();

    let portrait = renderer.compose(&content, PORTRAIT).unwrap();
    let art = count(&portrait, 0..480, 60..740, 120);
    assert!(art > 300 * 300, "a large square, got {art} pixels");
    assert_eq!(count(&portrait, 0..24, 60..740, 120), 0, "left margin");
    assert_eq!(count(&portrait, 456..480, 60..740, 120), 0, "right margin");

    let landscape = renderer.compose(&content, LANDSCAPE).unwrap();
    assert!(
        count(&landscape, 0..400, 60..420, 120) > 250 * 250,
        "art on the left"
    );
    assert!(
        count(&landscape, 400..800, 60..420, 120) < 100,
        "no art on the right"
    );
    assert!(
        count(&landscape, 400..800, 60..420, 0) > 1000,
        "text on the right"
    );
}

#[test]
fn media_long_title_stays_inside() {
    let mut payload = media();
    payload.title = "A Title That Goes On For Far Longer Than Any Reader Is Wide".into();
    payload.artist = "An Artist Name That Also Runs Past Both Edges Of The Frame Easily".into();
    for size in [PORTRAIT, LANDSCAPE] {
        let canvas = compose(Layout::Media(payload.clone()), size);
        assert_eq!(non_paper(&canvas, 0..12, 60..size.height), 0, "{size}");
        let right = size.width - 12..size.width;
        assert_eq!(non_paper(&canvas, right, 60..size.height), 0, "{size}");
    }
}

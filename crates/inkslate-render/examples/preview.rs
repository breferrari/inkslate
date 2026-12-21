//! Writes sample frames as BMP files, to look at a layout without a reader.
//!
//! ```text
//! cargo run -p inkslate-render --example preview -- <output-dir>
//! ```

use std::error::Error;
use std::fs;
use std::path::PathBuf;

use inkslate_core::{Approval, EVEN_LEVELS, NewApproval, Size};
use inkslate_render::{
    AgentFeedPayload, CommandPayload, Content, Feed, FeedItem, FocusPayload, Layout, MediaPayload,
    Output, Renderer, Rotation, Sessions, Target, UpNext,
};

fn main() -> Result<(), Box<dyn Error>> {
    let out = PathBuf::from(
        std::env::args()
            .nth(1)
            .ok_or("usage: preview <output-dir>")?,
    );
    fs::create_dir_all(&out)?;

    let renderer = Renderer::new()?;
    let portraits = [
        Size::new(480, 800),
        Size::new(528, 792),
        Size::new(552, 768),
    ];
    let sizes = portraits
        .into_iter()
        .flat_map(|size| [size, Size::new(size.height, size.width)]);
    for layout in samples()? {
        let content = Content {
            layout,
            stamp: Some("Dec 20 · 14:32".into()),
            artwork: None,
        };
        for size in sizes.clone() {
            let target = Target {
                layout_size: size,
                served_size: size,
                rotation: Rotation::None,
                levels: EVEN_LEVELS,
            };
            let frame = renderer.render(&content, &target, Output::default())?;
            let name = format!(
                "{}-{}x{}.bmp",
                content.layout.name(),
                size.width,
                size.height
            );
            let path = out.join(name);
            fs::write(&path, frame.bmp)?;
            println!("{}", path.display());
        }
    }
    let new = NewApproval {
        asker: "deploy-bot".into(),
        question: "Ship build 412 to production?".into(),
        context: "All checks passed on main".into(),
        facts: vec![
            ("Branch".into(), "main".into()),
            ("Checks".into(), "14 passed".into()),
            ("Files".into(), "3 changed".into()),
        ],
        changes: vec!["- retries: 3".into(), "+ retries: 5".into()],
        limit_secs: None,
    };
    let approval = Approval::new("9f2c41d07a3be518", new, 0)?;
    for size in sizes {
        let target = Target {
            layout_size: size,
            served_size: size,
            rotation: Rotation::None,
            levels: EVEN_LEVELS,
        };
        let frame = renderer.waiting(&approval, "14:10", &target)?;
        let path = out.join(format!("waiting-{}x{}.bmp", size.width, size.height));
        fs::write(&path, frame.bmp)?;
        println!("{}", path.display());
    }
    Ok(())
}

fn sample_command() -> CommandPayload {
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

fn samples() -> Result<[Layout; 4], Box<dyn Error>> {
    let item = |sender: &str, timestamp: &str, summary: &str| FeedItem {
        sender: sender.into(),
        timestamp: timestamp.into(),
        summary: summary.into(),
    };
    let media: MediaPayload = serde_json::from_str(
        r#"{"title":"Night Ferry","artist":"Harbor Line","album":"Low Tide","source":"Apple Music"}"#,
    )?;
    Ok([
        Layout::Command(sample_command()),
        Layout::Focus(FocusPayload {
            session: "Focus session 2 / 4".into(),
            target: "Draft dither notes".into(),
            progress: "2 of 4".into(),
            sessions: Some(Sessions { done: 2, total: 4 }),
            next: Some("panel calibration notes".into()),
            starts: Some("13:45".into()),
            ends: Some("14:35".into()),
        }),
        Layout::AgentFeed(AgentFeedPayload {
            items: vec![
                item(
                    "release-watch",
                    "14:10",
                    "Tag v0.1.0 published. Changelog and binaries are attached.",
                ),
                item(
                    "ci-runner",
                    "13:52",
                    "Job 1842 finished in 6 min. All checks passed.",
                ),
                item("inbox", "13:05", "Two threads need a reply today."),
            ],
        }),
        Layout::Media(media),
    ])
}

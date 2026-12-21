//! Writes sample frames as BMP files, to look at a layout without a reader.
//!
//! ```text
//! cargo run -p inkslate-render --example preview -- <output-dir>
//! ```

use std::error::Error;
use std::fs;
use std::path::PathBuf;

use inkslate_core::{EVEN_LEVELS, Size};
use inkslate_render::{
    CommandPayload, Content, Dither, Feed, Layout, Renderer, Rotation, Target, UpNext,
};

fn main() -> Result<(), Box<dyn Error>> {
    let out = PathBuf::from(
        std::env::args()
            .nth(1)
            .ok_or("usage: preview <output-dir>")?,
    );
    fs::create_dir_all(&out)?;

    let renderer = Renderer::new()?;
    let content = Content {
        layout: Layout::Command(sample_command()),
        stamp: Some("Dec 20 · 14:32".into()),
    };
    for (name, size) in [
        ("command-480x800", Size::new(480, 800)),
        ("command-800x480", Size::new(800, 480)),
        ("command-552x768", Size::new(552, 768)),
    ] {
        let target = Target {
            layout_size: size,
            served_size: size,
            rotation: Rotation::None,
            levels: EVEN_LEVELS,
        };
        let frame = renderer.render(&content, &target, Dither::Ordered)?;
        let path = out.join(format!("{name}.bmp"));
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

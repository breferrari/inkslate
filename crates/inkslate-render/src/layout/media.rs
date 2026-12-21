use serde::{Deserialize, Serialize};

use super::painter::Painter;
use crate::{Align, Error, Rect, Result, Tone, Weight};

/// Content of the Now Playing layout: the last played track.
///
/// A sleep snapshot cannot show playback moving, so the progress fields are
/// accepted and not drawn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MediaPayload {
    /// The track title.
    pub title: String,
    /// The artist.
    #[serde(default)]
    pub artist: String,
    /// The album.
    #[serde(default)]
    pub album: String,
    /// Where it played, such as `Apple Music`.
    #[serde(default)]
    pub source: String,
    /// Album artwork as base64. Not supported yet.
    #[serde(default)]
    pub artwork_base64: Option<String>,
    /// Album artwork as a path in the media directory. Not supported yet.
    #[serde(default)]
    pub artwork_path: Option<String>,
    /// Seconds played.
    #[serde(default)]
    pub progress_sec: Option<u32>,
    /// Track length in seconds.
    #[serde(default)]
    pub duration_sec: Option<u32>,
    /// Whether the track was playing when the payload was sent.
    #[serde(default)]
    pub is_playing: Option<bool>,
}

impl MediaPayload {
    /// Checks the payload against what the layout can draw.
    ///
    /// # Errors
    ///
    /// [`Error::Payload`] when artwork is supplied, until images are supported.
    pub fn validate(&self) -> Result<()> {
        if self.artwork_base64.is_some() || self.artwork_path.is_some() {
            return Err(Error::Payload(
                "media artwork is not supported yet; send the payload without it".into(),
            ));
        }
        Ok(())
    }
}

pub(super) fn draw(painter: &mut Painter<'_>, payload: &MediaPayload, stamp: Option<&str>) {
    let top = painter.status_bar("LAST PLAYED");
    let pad = painter.px(24.0);
    let room = painter.width() - pad * 2;
    let centre = painter.width() / 2;

    let badge_height = painter.px(30.0);
    let block = badge_height + painter.px(30.0) + painter.px(126.0);
    let bottom = painter.height() - painter.px(56.0);
    let start = top + (bottom - top - block) / 2;

    source_badge(painter, &payload.source, centre, start, badge_height);
    let text_top = start + badge_height + painter.px(30.0);

    let title = painter.style(Weight::Bold, 40.0, Tone::Ink);
    let title = painter.fit(&payload.title, title, room);
    let lines = [
        (&payload.title, title, 50.0),
        (
            &payload.artist,
            painter.style(Weight::SemiBold, 26.0, Tone::Ink),
            86.0,
        ),
        (
            &payload.album,
            painter.style(Weight::Medium, 22.0, Tone::Dark),
            118.0,
        ),
    ];
    for (text, style, offset) in lines {
        let line = painter.clip(text, style, room);
        painter.text_aligned(
            &line,
            centre,
            text_top + painter.px(offset),
            style,
            Align::Center,
        );
    }
    if let Some(stamp) = stamp {
        painter.stamp(stamp, pad);
    }
}

fn source_badge(painter: &mut Painter<'_>, source: &str, centre: i32, top: i32, height: i32) {
    if source.is_empty() {
        return;
    }
    let label = source.to_uppercase();
    let style = painter.style(Weight::Bold, 16.0, Tone::Paper);
    let width = painter.text_width(&label, style) + painter.px(20.0);
    painter.fill(Rect::new(centre - width / 2, top, width, height), Tone::Ink);
    painter.text_aligned(&label, centre, top + painter.px(21.0), style, Align::Center);
}

use serde::{Deserialize, Serialize};

use super::painter::Painter;
use crate::{Align, Fit, Picture, Rect, Tone, Weight};

/// Content of the Now Playing layout: the last played track.
///
/// A sleep snapshot cannot show playback moving, so the progress fields are
/// accepted and not drawn. The artwork fields say where the host finds the
/// image; the renderer draws the decoded [`crate::Content::artwork`].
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
    /// Album artwork as base64.
    #[serde(default)]
    pub artwork_base64: Option<String>,
    /// Album artwork as a path inside the host's media directory.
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

/// Where the text block goes and how it is aligned.
struct Block {
    x: i32,
    top: i32,
    room: i32,
    align: Align,
}

pub(super) fn draw(
    painter: &mut Painter<'_>,
    payload: &MediaPayload,
    artwork: Option<&Picture>,
    stamp: Option<&str>,
) {
    let top = painter.status_bar("LAST PLAYED");
    let pad = painter.px(24.0);
    let bottom = painter.height() - painter.px(56.0);
    let area = Rect::new(pad, top, painter.width() - pad * 2, bottom - top);
    let text_height = painter.px(30.0 + 30.0 + 126.0);
    let centre = painter.width() / 2;

    let block = match artwork {
        None => Block {
            x: centre,
            top: area.y + (area.height - text_height) / 2,
            room: area.width,
            align: Align::Center,
        },
        Some(picture) if painter.is_landscape() => {
            let side = area.height - pad * 2;
            let art = Rect::new(pad, area.y + pad, side, side);
            painter.picture(picture, art, Fit::Cover);
            let x = art.x + side + painter.px(32.0);
            Block {
                x,
                top: area.y + (area.height - text_height) / 2,
                room: painter.width() - pad - x,
                align: Align::Left,
            }
        }
        Some(picture) => {
            let gap = painter.px(20.0);
            let side = area
                .width
                .min(area.height - text_height - gap - painter.px(12.0));
            let start = area.y + (area.height - side - gap - text_height) / 2;
            let art = Rect::new(centre - side / 2, start, side, side);
            painter.picture(picture, art, Fit::Cover);
            Block {
                x: centre,
                top: start + side + gap,
                room: area.width,
                align: Align::Center,
            }
        }
    };
    text_block(painter, payload, &block);

    if let Some(stamp) = stamp {
        painter.stamp(stamp, pad);
    }
}

fn text_block(painter: &mut Painter<'_>, payload: &MediaPayload, block: &Block) {
    let badge_height = painter.px(30.0);
    source_badge(painter, &payload.source, block, badge_height);
    let text_top = block.top + badge_height + painter.px(30.0);

    let title = painter.style(Weight::Bold, 40.0, Tone::Ink);
    let title = painter.fit(&payload.title, title, block.room);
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
        let line = painter.clip(text, style, block.room);
        let baseline = text_top + painter.px(offset);
        painter.text_aligned(&line, block.x, baseline, style, block.align);
    }
}

fn source_badge(painter: &mut Painter<'_>, source: &str, block: &Block, height: i32) {
    if source.is_empty() {
        return;
    }
    let style = painter.style(Weight::Bold, 16.0, Tone::Paper);
    let inset = painter.px(10.0);
    let label = painter.clip(&source.to_uppercase(), style, block.room - inset * 2);
    let width = painter.text_width(&label, style) + inset * 2;
    let left = match block.align {
        Align::Center => block.x - width / 2,
        _ => block.x,
    };
    painter.fill(Rect::new(left, block.top, width, height), Tone::Ink);
    let baseline = block.top + painter.px(21.0);
    painter.text_aligned(&label, left + width / 2, baseline, style, Align::Center);
}

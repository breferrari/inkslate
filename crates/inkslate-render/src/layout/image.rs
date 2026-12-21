use serde::{Deserialize, Serialize};

use super::painter::Painter;
use crate::{Align, Fit, Picture, Rect, Tone, Weight};

const RULE: i32 = 3;

/// How an image frame is dressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Presentation {
    /// The image alone, edge to edge.
    #[default]
    Gallery,
    /// The image inside a paper margin and an ink border.
    Framed,
    /// The image above a strip with a title and a caption.
    Captioned,
}

/// A caller-supplied image and how to show it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageContent {
    /// The decoded image.
    pub picture: Picture,
    /// How it fills its area.
    pub fit: Fit,
    /// How the frame is dressed.
    pub presentation: Presentation,
    /// A short name. Drawn only when captioned.
    pub title: Option<String>,
    /// A one-line credit. Drawn only when captioned.
    pub caption: Option<String>,
    /// The payload-age stamp, already formatted, or `None` to leave it off.
    pub stamp: Option<String>,
}

pub(super) fn draw(painter: &mut Painter<'_>, content: &ImageContent) {
    let stamp = content.stamp.as_deref();
    match content.presentation {
        Presentation::Gallery => gallery(painter, content, stamp),
        Presentation::Framed => framed(painter, content, stamp),
        Presentation::Captioned => captioned(painter, content, stamp),
    }
}

fn gallery(painter: &mut Painter<'_>, content: &ImageContent, stamp: Option<&str>) {
    let full = Rect::new(0, 0, painter.width(), painter.height());
    painter.picture(&content.picture, full, content.fit);

    if let Some(stamp) = stamp {
        let style = painter.style(Weight::SemiBold, 20.0, Tone::Dark);
        let pad = painter.px(12.0);
        let tab_width = painter.text_width(stamp, style) + pad * 2;
        let tab_height = painter.px(40.0);
        let tab = Rect::new(0, painter.height() - tab_height, tab_width, tab_height);
        painter.fill(tab, Tone::Paper);
        painter.text(stamp, pad, painter.height() - painter.px(13.0), style);
    }
}

fn framed(painter: &mut Painter<'_>, content: &ImageContent, stamp: Option<&str>) {
    let margin = painter.px(28.0);
    let border = painter.px(3.0).max(1);
    let footer = if stamp.is_some() { painter.px(28.0) } else { 0 };
    let frame = Rect::new(
        margin,
        margin,
        painter.width() - margin * 2,
        painter.height() - margin * 2 - footer,
    );
    painter.outline(frame, border, Tone::Ink);
    let inner = Rect::new(
        frame.x + border,
        frame.y + border,
        frame.width - border * 2,
        frame.height - border * 2,
    );
    painter.picture(&content.picture, inner, content.fit);
    if let Some(stamp) = stamp {
        painter.stamp(stamp, margin);
    }
}

fn captioned(painter: &mut Painter<'_>, content: &ImageContent, stamp: Option<&str>) {
    let strip = painter.px(54.0);
    let top = painter.height() - strip;
    painter.picture(
        &content.picture,
        Rect::new(0, 0, painter.width(), top),
        content.fit,
    );
    painter.fill(Rect::new(0, top, painter.width(), RULE), Tone::Ink);

    let pad = painter.px(18.0);
    let baseline = painter.height() - painter.px(19.0);
    let room = painter.width() - pad * 2;

    let note = [content.caption.as_deref(), stamp]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
    let note_style = painter.style(Weight::Medium, 18.0, Tone::Dark);
    let note = painter.clip(&note, note_style, room * 3 / 5);
    let note_width = painter.text_width(&note, note_style);
    painter.text_aligned(
        &note,
        painter.width() - pad,
        baseline,
        note_style,
        Align::Right,
    );

    if let Some(title) = &content.title {
        let style = painter.style(Weight::Bold, 22.0, Tone::Ink);
        let title = painter.clip(title, style, room - note_width - painter.px(16.0));
        painter.text(&title, pad, baseline, style);
    }
}

use super::painter::Painter;
use crate::{Tone, Weight};

/// Drawn for a reader that has pulled before any content was set.
pub(super) fn draw(painter: &mut Painter<'_>) {
    let top = painter.status_bar("INKSLATE");
    let pad = painter.px(20.0);
    let room = painter.width() - pad * 2;

    let headline = painter.style(Weight::Bold, 48.0, Tone::Ink);
    let headline = painter.fit("No frame yet", headline, room);
    painter.text("No frame yet", pad, top + painter.px(96.0), headline);

    let body = painter.style(Weight::Medium, 24.0, Tone::Dark);
    let line = painter.clip("Set a layout on the host.", body, room);
    painter.text(&line, pad, top + painter.px(140.0), body);
}

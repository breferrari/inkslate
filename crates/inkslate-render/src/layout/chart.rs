use super::painter::Painter;
use crate::{Rect, Tone};

const BANDS: [Tone; 4] = [Tone::Ink, Tone::Dark, Tone::Light, Tone::Paper];

/// Draws the four native levels as equal bands, darkest first. A photograph
/// of it gives the grays one panel really shows.
pub(super) fn draw(painter: &mut Painter<'_>) {
    let (width, height) = (painter.width(), painter.height());
    for (band, tone) in (0..).zip(BANDS) {
        let top = height * band / 4;
        let bottom = height * (band + 1) / 4;
        painter.fill(Rect::new(0, top, width, bottom - top), tone);
    }
}

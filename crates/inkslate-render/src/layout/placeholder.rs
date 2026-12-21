use super::painter::Painter;
use super::parts::Face;

/// Drawn for a reader that has pulled before any content was set.
pub(super) fn draw(painter: &mut Painter<'_>) {
    let top = painter.band("INKSLATE", None);
    let mut column = painter.page(top);
    painter.says(&mut column, "No frame yet", Face::Bold, 1);
    painter.says(&mut column, "Set a layout on the host.", Face::Body, 2);
}

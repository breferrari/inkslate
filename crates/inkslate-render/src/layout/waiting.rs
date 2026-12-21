use inkslate_core::Approval;

use super::painter::Painter;
use super::parts::{Face, Trailing};

/// Drawn for a reader that sleeps while an approval waits. It holds the
/// request and no control.
pub(super) fn draw(painter: &mut Painter<'_>, approval: &Approval, asked: &str) {
    let top = painter.band("WAITING", None);
    let rows = !approval.facts().is_empty() || !approval.changes().is_empty();
    let split = painter.is_landscape() && rows;
    let (mut main, mut side) = if split {
        painter.halves(top)
    } else {
        (painter.page(top), painter.page(top))
    };

    painter.card(&mut main, "REQUEST", |painter, inner| {
        painter.heading(inner, approval.asker(), &Trailing::Time(asked));
        painter.says(inner, approval.question(), Face::Bold, 4);
        painter.says_close(inner, approval.context(), Face::Small, 3);
    });
    let column = if split { &mut side } else { &mut main };
    for (index, (name, value)) in approval.facts().iter().enumerate() {
        if index > 0 {
            painter.rule(column);
        }
        painter.heading(column, name, &Trailing::Time(value));
    }
    if !approval.changes().is_empty() {
        painter.says(column, "CHANGE", Face::Small, 1);
        for change in approval.changes() {
            painter.says_close(column, change, Face::Small, 1);
        }
    }
    painter.rule(&mut main);
    painter.says(&mut main, "Wake the reader to answer", Face::Bold, 2);
}

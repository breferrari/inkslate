use super::command::Feed;
use super::painter::Painter;
use crate::{Align, Rect, Tone, Weight};

const RULE: i32 = 3;
const DIVIDER: i32 = 2;

/// Rows a feed list is divided into, so one feed is no taller than one of three.
const FEED_SLOTS: i32 = 3;

impl Painter<'_> {
    /// Draws the title bar and returns the y where content starts.
    pub(crate) fn status_bar(&mut self, title: &str) -> i32 {
        let band = self.px(48.0);
        let style = self.style(Weight::Bold, 20.0, Tone::Ink);
        self.text(title, self.px(18.0), self.px(33.0), style);
        self.fill(Rect::new(0, band, self.width(), RULE), Tone::Ink);
        band + RULE
    }

    /// Draws the payload-age stamp at the bottom, starting at `x`.
    pub(crate) fn stamp(&mut self, stamp: &str, x: i32) {
        let style = self.style(Weight::SemiBold, 20.0, Tone::Dark);
        self.text(stamp, x, self.height() - self.px(20.0), style);
    }

    /// Draws up to three status rows, each a name, a detail line and a badge.
    pub(crate) fn feed_rows(&mut self, feeds: &[Feed], area: Rect) {
        let row_height = area.height / FEED_SLOTS;
        let name_style = self.style(Weight::Bold, 26.0, Tone::Ink);
        let detail_style = self.style(Weight::Medium, 20.0, Tone::Dark);

        for (slot, feed) in (0..FEED_SLOTS).zip(feeds) {
            let top = area.y + slot * row_height;
            let middle = top + row_height / 2;
            self.fill(Rect::new(area.x, top, area.width, DIVIDER), Tone::Light);

            let right = area.x + area.width;
            let badge_width = self.badge(&feed.badge, right, middle - self.px(28.0));
            let name_room = area.width - badge_width - self.px(12.0);

            let name = self.clip(&feed.name, name_style, name_room);
            self.text(&name, area.x, middle - self.px(2.0), name_style);
            let detail = self.clip(&feed.detail, detail_style, area.width);
            self.text(&detail, area.x, middle + self.px(28.0), detail_style);
        }
    }

    /// Draws an inverted label with its right edge at `right`. Returns its width.
    fn badge(&mut self, label: &str, right: i32, top: i32) -> i32 {
        if label.is_empty() {
            return 0;
        }
        let style = self.style(Weight::Bold, 18.0, Tone::Paper);
        let width = self.text_width(label, style) + self.px(22.0);
        self.fill(
            Rect::new(right - width, top, width, self.px(34.0)),
            Tone::Ink,
        );
        self.text_aligned(
            label,
            right - width / 2,
            top + self.px(24.0),
            style,
            Align::Center,
        );
        width
    }
}

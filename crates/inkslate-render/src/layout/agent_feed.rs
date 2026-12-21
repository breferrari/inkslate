use serde::{Deserialize, Serialize};

use super::painter::Painter;
use crate::{Align, Error, Rect, Result, Tone, Weight};

/// The most cards an Agent Feed frame shows.
pub const MAX_ITEMS: usize = 3;

const DIVIDER: i32 = 2;

/// Content of the Agent Feed layout: the latest messages, newest first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentFeedPayload {
    /// Up to three cards. The first is shown as the newest.
    #[serde(default)]
    pub items: Vec<FeedItem>,
}

/// One card of an Agent Feed frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeedItem {
    /// Who sent it.
    pub sender: String,
    /// When, as the caller wants it shown.
    #[serde(default)]
    pub timestamp: String,
    /// The message.
    pub summary: String,
}

impl AgentFeedPayload {
    /// Checks the payload against the layout's limits.
    ///
    /// # Errors
    ///
    /// [`Error::Payload`] when there are more than [`MAX_ITEMS`] items.
    pub fn validate(&self) -> Result<()> {
        if self.items.len() > MAX_ITEMS {
            return Err(Error::Payload(format!(
                "agent_feed takes at most {MAX_ITEMS} items, got {}",
                self.items.len()
            )));
        }
        Ok(())
    }
}

pub(super) fn draw(painter: &mut Painter<'_>, payload: &AgentFeedPayload, stamp: Option<&str>) {
    let top = painter.status_bar("AGENT FEED");
    let bottom = painter.height() - painter.px(56.0);
    let area = Rect::new(0, top, painter.width(), bottom - top);

    if painter.is_landscape() {
        landscape(painter, &payload.items, area);
    } else {
        portrait(painter, &payload.items, area);
    }

    painter.fill(Rect::new(0, bottom, painter.width(), DIVIDER), Tone::Light);
    if let Some(stamp) = stamp {
        painter.stamp(stamp, painter.px(20.0));
    }
}

fn portrait(painter: &mut Painter<'_>, items: &[FeedItem], area: Rect) {
    let card_height = area.height / MAX_ITEMS as i32;
    for (slot, item) in (0..).zip(items) {
        let card = Rect::new(area.x, area.y + slot * card_height, area.width, card_height);
        let style = if slot == 0 { Card::NEWEST } else { Card::OLDER };
        style.draw(painter, item, card);
        if slot > 1 {
            divider(painter, card);
        }
    }
}

fn landscape(painter: &mut Painter<'_>, items: &[FeedItem], area: Rect) {
    let Some((newest, older)) = items.split_first() else {
        return;
    };
    let left = area.width / 2;
    Card::NEWEST.draw(
        painter,
        newest,
        Rect::new(area.x, area.y, left, area.height),
    );

    let card_height = area.height / 2;
    for (slot, item) in (0..).zip(older) {
        let card = Rect::new(
            left,
            area.y + slot * card_height,
            area.width - left,
            card_height,
        );
        Card::SMALL.draw(painter, item, card);
        if slot > 0 {
            divider(painter, card);
        }
    }
}

fn divider(painter: &mut Painter<'_>, card: Rect) {
    let inset = painter.px(16.0);
    painter.fill(
        Rect::new(card.x + inset, card.y, card.width - inset * 2, DIVIDER),
        Tone::Light,
    );
}

/// How one card is drawn.
struct Card {
    highlighted: bool,
    body_px: f32,
}

impl Card {
    const NEWEST: Self = Self {
        highlighted: true,
        body_px: 26.0,
    };
    const OLDER: Self = Self {
        highlighted: false,
        body_px: 26.0,
    };
    const SMALL: Self = Self {
        highlighted: false,
        body_px: 20.0,
    };

    fn draw(&self, painter: &mut Painter<'_>, item: &FeedItem, card: Rect) {
        if self.highlighted {
            painter.fill(card, Tone::Light);
        }
        let inset = painter.px(16.0);
        let room = card.width - inset * 2;
        let header = card.y + painter.px(40.0);

        let time_tone = if self.highlighted {
            Tone::Ink
        } else {
            Tone::Dark
        };
        let time = painter.style(Weight::SemiBold, 20.0, time_tone);
        let time_width = painter.text_width(&item.timestamp, time);
        painter.text_aligned(
            &item.timestamp,
            card.x + card.width - inset,
            header,
            time,
            Align::Right,
        );

        let sender = painter.style(Weight::Bold, 24.0, Tone::Ink);
        let name = painter.clip(&item.sender, sender, room - time_width - painter.px(12.0));
        painter.text(&name, card.x + inset, header, sender);

        let body = painter.style(Weight::Medium, self.body_px, Tone::Ink);
        let line_height = painter.px(self.body_px * 1.35);
        let first = header + painter.px(self.body_px * 1.6);
        let last_allowed = card.y + card.height - inset;
        let max_lines = ((last_allowed - first) / line_height + 1).max(1) as usize;
        for (row, line) in (0..).zip(painter.wrap(&item.summary, body, room, max_lines)) {
            painter.text(&line, card.x + inset, first + row * line_height, body);
        }
    }
}

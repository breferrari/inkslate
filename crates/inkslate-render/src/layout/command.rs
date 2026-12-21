use serde::{Deserialize, Serialize};

use super::painter::Painter;
use crate::{Error, Rect, Result, Tone, Weight};

/// The most status rows a Command frame shows.
pub const MAX_FEEDS: usize = 3;

/// Content of the Command layout: the operator's glance screen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommandPayload {
    /// The headline: the next thing on the operator's day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub up_next: Option<UpNext>,
    /// Up to three status rows.
    #[serde(default)]
    pub feeds: Vec<Feed>,
}

/// The headline of a Command frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpNext {
    /// What is next.
    pub title: String,
    /// When and for how long, as the caller wants it shown.
    #[serde(default)]
    pub detail: String,
}

/// One status row of a Command frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Feed {
    /// What the row is about.
    pub name: String,
    /// One line of detail.
    #[serde(default)]
    pub detail: String,
    /// A short state word, shown inverted. Empty for none.
    #[serde(default)]
    pub badge: String,
}

impl CommandPayload {
    /// Checks the payload against the layout's limits.
    ///
    /// # Errors
    ///
    /// [`Error::Payload`] when there are more than [`MAX_FEEDS`] feeds.
    pub fn validate(&self) -> Result<()> {
        if self.feeds.len() > MAX_FEEDS {
            return Err(Error::Payload(format!(
                "command takes at most {MAX_FEEDS} feeds, got {}",
                self.feeds.len()
            )));
        }
        Ok(())
    }
}

pub(super) fn draw(painter: &mut Painter<'_>, payload: &CommandPayload, stamp: Option<&str>) {
    let top = painter.status_bar("COMMAND");
    if painter.is_landscape() {
        landscape(painter, payload, stamp, top);
    } else {
        portrait(painter, payload, stamp, top);
    }
}

fn portrait(painter: &mut Painter<'_>, payload: &CommandPayload, stamp: Option<&str>, top: i32) {
    let pad = painter.px(20.0);
    let inner = painter.width() - pad * 2;

    if let Some(up_next) = &payload.up_next {
        let headline = Headline {
            label: top + painter.px(46.0),
            title: (top + painter.px(108.0), 54.0),
            detail: (top + painter.px(154.0), 30.0),
        };
        headline.draw(painter, up_next, pad, inner);
    }

    let rows_top = top + painter.px(190.0);
    let rows_bottom = painter.height() - painter.px(60.0);
    painter.feed_rows(
        &payload.feeds,
        Rect::new(pad, rows_top, inner, rows_bottom - rows_top),
    );
    if let Some(stamp) = stamp {
        painter.stamp(stamp, pad);
    }
}

fn landscape(painter: &mut Painter<'_>, payload: &CommandPayload, stamp: Option<&str>, top: i32) {
    let pad = painter.px(20.0);
    let (width, height) = (painter.width(), painter.height());
    let column = (width as f32 * 0.46).round() as i32;

    if let Some(up_next) = &payload.up_next {
        let block = painter.px(120.0);
        let start = top + (height - painter.px(60.0) - top - block) / 2;
        let headline = Headline {
            label: start + painter.px(16.0),
            title: (start + painter.px(76.0), 48.0),
            detail: (start + block, 28.0),
        };
        headline.draw(painter, up_next, pad, column - pad * 2);
    }
    if let Some(stamp) = stamp {
        painter.stamp(stamp, pad);
    }

    let gap = painter.px(16.0);
    painter.fill(
        Rect::new(column, top + gap, 2, height - top - gap * 2),
        Tone::Light,
    );
    painter.feed_rows(
        &payload.feeds,
        Rect::new(
            column + pad,
            top + gap / 2,
            width - column - pad * 2,
            height - top - gap,
        ),
    );
}

/// Baselines and reference sizes of the `UP NEXT` block.
struct Headline {
    label: i32,
    title: (i32, f32),
    detail: (i32, f32),
}

impl Headline {
    fn draw(&self, painter: &mut Painter<'_>, up_next: &super::UpNext, x: i32, room: i32) {
        let label = painter.style(Weight::Bold, 16.0, Tone::Dark);
        painter.text("UP NEXT", x, self.label, label);

        let (baseline, size) = self.title;
        let style = painter.style(Weight::Bold, size, Tone::Ink);
        let style = painter.fit(&up_next.title, style, room);
        let title = painter.clip(&up_next.title, style, room);
        painter.text(&title, x, baseline, style);

        let (baseline, size) = self.detail;
        let style = painter.style(Weight::SemiBold, size, Tone::Ink);
        let detail = painter.clip(&up_next.detail, style, room);
        painter.text(&detail, x, baseline, style);
    }
}

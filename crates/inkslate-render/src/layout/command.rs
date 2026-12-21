use serde::{Deserialize, Serialize};

use super::painter::Painter;
use super::parts::{Face, Trailing};
use crate::{Error, Result};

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
    let top = painter.band("COMMAND", stamp);
    let split = painter.is_landscape() && payload.up_next.is_some() && !payload.feeds.is_empty();
    let (mut main, mut side) = if split {
        painter.halves(top)
    } else {
        (painter.page(top), painter.page(top))
    };

    if let Some(up_next) = &payload.up_next {
        painter.card(&mut main, "NEXT", |painter, inner| {
            painter.says(inner, &up_next.title, Face::Bold, 2);
            painter.says(inner, &up_next.detail, Face::Body, 2);
        });
    }
    let column = if split { &mut side } else { &mut main };
    if !payload.feeds.is_empty() {
        painter.says(column, "WHEN IT SLEPT", Face::Small, 1);
    }
    for (index, feed) in payload.feeds.iter().enumerate() {
        if index > 0 {
            painter.rule(column);
        }
        painter.heading(column, &feed.name, &Trailing::Pill(&feed.badge));
        painter.says_close(column, &feed.detail, Face::Small, 1);
    }
}

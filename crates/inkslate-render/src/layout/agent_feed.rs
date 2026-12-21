use serde::{Deserialize, Serialize};

use super::painter::Painter;
use super::parts::{Face, Trailing};
use crate::{Error, Result};

/// The most cards an Agent Feed frame shows.
pub const MAX_ITEMS: usize = 3;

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
    let top = painter.band("AGENT FEED", stamp);
    let Some((newest, older)) = payload.items.split_first() else {
        return;
    };
    let mut columns = painter.columns(top, !older.is_empty());

    let lines = if columns.are_two() { 6 } else { 4 };
    painter.card(&mut columns.main, "LATEST", |painter, inner| {
        painter.heading(inner, &newest.sender, &Trailing::Time(&newest.timestamp));
        painter.says(inner, &newest.summary, Face::Body, lines);
    });
    let column = columns.rest();
    for (index, item) in older.iter().enumerate() {
        if index > 0 {
            painter.rule(column);
        }
        painter.heading(column, &item.sender, &Trailing::Time(&item.timestamp));
        painter.says_close(column, &item.summary, Face::Body, 3);
    }
}

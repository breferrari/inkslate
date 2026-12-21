use serde::{Deserialize, Serialize};

use super::painter::Painter;
use crate::{Error, Rect, Result, Tone, Weight};

/// The most session squares a Focus frame draws.
pub const MAX_SESSIONS: u32 = 8;

/// Content of the Focus layout: one deep-work target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FocusPayload {
    /// The label above the headline, such as `FOCUS SESSION 2 / 4`.
    pub session: String,
    /// What the session is for. The headline.
    pub target: String,
    /// Progress in words, such as `2 of 4 sessions`.
    #[serde(default)]
    pub progress: String,
    /// Progress in numbers. When given, it is drawn as a row of squares.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sessions: Option<Sessions>,
    /// What comes after this session.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
    /// When the session started, as `HH:MM` on a 24-hour clock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starts: Option<String>,
    /// When the session ends, as `HH:MM` on a 24-hour clock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ends: Option<String>,
}

/// The hours and minutes of an `HH:MM` time on a 24-hour clock.
pub(crate) fn clock_time(said: &str) -> Option<(u32, u32)> {
    let (hours, minutes) = said.split_once(':')?;
    let digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    if !(1..=2).contains(&hours.len()) || minutes.len() != 2 || !digits(hours) || !digits(minutes) {
        return None;
    }
    let (hours, minutes) = (hours.parse().ok()?, minutes.parse().ok()?);
    (hours < 24 && minutes < 60).then_some((hours, minutes))
}

/// How many sessions are finished, out of how many.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sessions {
    /// Sessions finished.
    pub done: u32,
    /// Sessions planned.
    pub total: u32,
}

impl FocusPayload {
    /// Checks the payload against the layout's limits.
    ///
    /// # Errors
    ///
    /// [`Error::Payload`] when `sessions` has more done than planned, none
    /// planned, or more than [`MAX_SESSIONS`] planned, and when `starts` or
    /// `ends` is not an `HH:MM` time.
    pub fn validate(&self) -> Result<()> {
        for (name, time) in [("starts", &self.starts), ("ends", &self.ends)] {
            if let Some(time) = time
                && clock_time(time).is_none()
            {
                return Err(Error::Payload(format!(
                    "focus {name} must be HH:MM on a 24-hour clock, got {time:?}"
                )));
            }
        }
        match self.sessions {
            Some(Sessions { done, total })
                if total == 0 || total > MAX_SESSIONS || done > total =>
            {
                Err(Error::Payload(format!(
                    "focus sessions must be done <= total <= {MAX_SESSIONS}, got {done} of {total}"
                )))
            }
            _ => Ok(()),
        }
    }
}

pub(super) fn draw(painter: &mut Painter<'_>, payload: &FocusPayload, stamp: Option<&str>) {
    let top = painter.status_bar("FOCUS");
    let pad = painter.px(24.0);
    let room = painter.width() - pad * 2;

    let headline = painter.style(Weight::Bold, 56.0, Tone::Ink);
    let max_lines = if painter.is_landscape() { 2 } else { 3 };
    let rows = painter.wrap(&payload.target, headline, room, max_lines);
    let line_height = painter.px(64.0);
    let square = painter.px(36.0);

    let label_height = painter.px(46.0);
    let headline_height = rows.len() as i32 * line_height + painter.px(24.0);
    let block = label_height + headline_height + square + painter.px(52.0);
    let free = painter.height() - painter.px(60.0) - top - block;
    let mut y = top + (free / 2).max(painter.px(20.0));

    let label = painter.style(Weight::Bold, 16.0, Tone::Dark);
    let session = painter.clip(&payload.session.to_uppercase(), label, room);
    painter.text(&session, pad, y + painter.px(16.0), label);
    y += label_height;

    for (row, line) in (0..).zip(&rows) {
        painter.text(
            line,
            pad,
            y + painter.px(46.0) + row * line_height,
            headline,
        );
    }
    y += headline_height;

    let progress_x = squares(painter, payload.sessions, pad, y, square);
    let progress = painter.style(Weight::Bold, 28.0, Tone::Ink);
    let words = painter.clip(&payload.progress, progress, pad + room - progress_x);
    painter.text(&words, progress_x, y + painter.px(28.0), progress);

    if let Some(next) = &payload.next {
        let style = painter.style(Weight::Medium, 22.0, Tone::Dark);
        let line = painter.clip(&format!("Next: {next}"), style, room);
        painter.text(&line, pad, y + square + painter.px(46.0), style);
    }
    if let Some(stamp) = stamp {
        painter.stamp(stamp, pad);
    }
}

/// Draws one square per planned session, filled when done. Returns the x
/// where the progress words start.
fn squares(
    painter: &mut Painter<'_>,
    sessions: Option<Sessions>,
    x: i32,
    y: i32,
    side: i32,
) -> i32 {
    let Some(Sessions { done, total }) = sessions else {
        return x;
    };
    let pitch = side + painter.px(12.0);
    for (slot, index) in (0..).zip(0..total) {
        let area = Rect::new(x + slot * pitch, y, side, side);
        if index < done {
            painter.fill(area, Tone::Ink);
        } else {
            painter.outline(area, painter.px(3.0), Tone::Ink);
        }
    }
    x + total as i32 * pitch + painter.px(8.0)
}

use serde::{Deserialize, Serialize};

use super::painter::Painter;
use super::parts::Face;
use crate::{Error, Result};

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
    let top = painter.band("FOCUS", stamp);
    let ends = payload.ends.as_deref().and_then(clock_time);
    let (mut main, mut side) = match ends {
        Some(_) if painter.is_landscape() => painter.halves(top),
        _ => (painter.page(top), painter.page(top)),
    };

    painter.says(&mut main, &payload.session, Face::Small, 1);
    painter.says(&mut main, &payload.target, Face::Bold, 3);
    match payload.sessions {
        Some(sessions) => painter.squares(&mut main, sessions),
        None => painter.says(&mut main, &payload.progress, Face::Small, 1),
    }
    if let Some((hours, minutes)) = ends {
        let column = if painter.is_landscape() {
            &mut side
        } else {
            &mut main
        };
        painter.says(column, "ENDS AT", Face::Small, 1);
        painter.digits(column, hours, minutes);
    }
    if let Some(next) = &payload.next {
        painter.card(&mut main, "NEXT", |painter, inner| {
            painter.says(inner, next, Face::Body, 2);
        });
    }
}

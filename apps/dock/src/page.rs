//! A page the host served, and how far it can be trusted.

use alloc::string::String;

use crate::describe::{self, Buttons};
use crate::host::{self, Settings};

/// What a page's tag says about it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Trust {
    /// The page is from the card, or this reader has no secret to check with.
    Unchecked,
    /// Its tag verified, so its buttons may be pressed.
    Verified,
    /// It should have had a tag that verifies, and did not.
    Failed,
}

pub struct Page {
    /// The description, without the host's answer time and tag. Empty when
    /// there is none.
    pub text: String,
    /// When the host answered, or when a page of the deck was set, as the
    /// host wrote it.
    pub time: String,
    pub trust: Trust,
}

impl Page {
    /// The page kept on the card, or an empty one.
    pub fn kept() -> Page {
        host::kept()
            .map(|text| Page::open(text, None))
            .filter(Page::reads)
            .unwrap_or(Page {
                text: String::new(),
                time: String::new(),
                trust: Trust::Unchecked,
            })
    }

    /// Whether this app can draw it.
    pub fn reads(&self) -> bool {
        describe::read(&self.text, Buttons::default()).is_ok()
    }

    /// Whether its time has a date: `Dec 21, 13:42`.
    pub fn dated(&self) -> bool {
        self.time.bytes().any(|byte| byte == b',')
    }

    /// Keeps it on the card for the next start, with its time when that has a
    /// date: a bare one would be read as today's.
    pub fn keep(&mut self) {
        let length = self.text.len();
        if self.dated() {
            // The time was cut from this text, so there is room for it.
            self.text.push_str("now ");
            self.text.push_str(&self.time);
        }
        host::keep(&self.text);
        self.text.truncate(length);
    }

    /// Takes the tag and the answer time, its last lines, off a page as the
    /// host served it.
    pub fn open(mut text: String, settings: Option<&Settings>) -> Page {
        let trust = settings.map_or(Trust::Unchecked, |settings| settings.check(&mut text));
        let time = answered(&mut text);
        Page { text, time, trust }
    }
}

/// Takes the host's answer time, its last line, off a description.
fn answered(text: &mut String) -> String {
    let bytes = text.as_bytes().iter();
    let end = bytes
        .clone()
        .rposition(|&byte| byte != b'\n')
        .map_or(0, |at| at + 1);
    let start = bytes
        .take(end)
        .rposition(|&byte| byte == b'\n')
        .map_or(0, |at| at + 1);
    let last = text.get(start..end).unwrap_or_default();
    let Some(time) = last.strip_prefix("now ") else {
        return String::new();
    };
    let time = time.into();
    text.truncate(start);
    time
}

use std::fmt;

use serde::{Deserialize, Serialize};

/// How a reader is mounted in its dock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Orientation {
    /// Upright, as the reader is held.
    Portrait,
    /// On its side, turned clockwise from portrait.
    LandscapeCw,
    /// On its side, turned counter-clockwise from portrait.
    LandscapeCcw,
}

impl Orientation {
    /// True for both landscape directions.
    #[must_use]
    pub fn is_landscape(self) -> bool {
        self != Self::Portrait
    }

    /// The name used in device records and payloads.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Portrait => "portrait",
            Self::LandscapeCw => "landscape-cw",
            Self::LandscapeCcw => "landscape-ccw",
        }
    }
}

impl fmt::Display for Orientation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

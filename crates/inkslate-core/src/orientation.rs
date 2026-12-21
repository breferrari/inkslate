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
}

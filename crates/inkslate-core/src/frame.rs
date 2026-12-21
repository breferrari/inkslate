use serde::{Deserialize, Serialize};

use crate::{DeviceId, Orientation};

/// What is known about a stored frame, kept beside it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrameMeta {
    /// The reader the frame is for.
    pub device_id: DeviceId,
    /// The reader's hardware model.
    pub profile_id: String,
    /// The layout that was rendered.
    pub layout: String,
    /// How the reader was mounted when the frame was rendered.
    pub orientation: Orientation,
    /// The gray mode of the frame.
    pub mode: String,
    /// The panel controller the frame was dithered for.
    pub panel_variant: String,
    /// Width of the BMP in pixels.
    pub width: u32,
    /// Height of the BMP in pixels.
    pub height: u32,
    /// SHA-256 of the BMP, in lowercase hex.
    pub hash: String,
    /// When the frame was rendered, as an RFC 3339 UTC time.
    pub rendered_at: String,
    /// When the content was last set, as an RFC 3339 UTC time.
    pub data_updated_at: String,
    /// Whether the frame carries the payload-age stamp.
    pub show_stamp: bool,
}

/// What a reader was given on a pull.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PullOutcome {
    /// The stored frame.
    Frame,
    /// The placeholder, because no content had been set.
    Placeholder,
    /// The description of the screen, in place of a frame.
    Screen,
}

/// A reader's most recent authenticated pull.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRecord {
    /// When it happened, as an RFC 3339 UTC time.
    pub at: String,
    /// What the reader was given.
    pub outcome: PullOutcome,
    /// SHA-256 of what was served, in lowercase hex.
    pub hash: String,
}

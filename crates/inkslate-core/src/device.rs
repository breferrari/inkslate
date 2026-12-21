mod registry;

use serde::{Deserialize, Serialize};

use crate::gray::{self, GrayLevels};
use crate::{ActionSecret, DeviceId, DeviceProfile, Error, Orientation, PullToken, Result, Size};

pub use registry::DeviceRegistry;

/// The panel variant recorded when neither the operator nor the profile names one.
pub const UNKNOWN_PANEL: &str = "unknown";

/// One registered reader.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Device {
    /// The operator's name for this reader.
    #[serde(rename = "device_id")]
    pub id: DeviceId,
    /// The hardware model.
    pub profile_id: String,
    /// The controller probed on this unit.
    pub panel_variant: String,
    /// Measured grays for this unit, overriding the reference table.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gray_levels: Option<GrayLevels>,
    /// How the reader is mounted.
    pub orientation: Orientation,
    /// The device used when a command names none.
    pub is_primary: bool,
    /// The secret this reader sends to pull its frame.
    pub pull_token: PullToken,
    /// The secret this reader signs presses with, when actions are on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action_secret: Option<ActionSecret>,
}

impl Device {
    /// The size layouts are composed at for this reader's mounting.
    #[must_use]
    pub fn layout_size(&self, profile: &DeviceProfile) -> Size {
        profile.layout_size(self.orientation)
    }

    /// The grays the host dithers images against for this unit.
    #[must_use]
    pub fn dither_levels(&self) -> GrayLevels {
        self.gray_levels
            .unwrap_or_else(|| gray::reference_levels(&self.profile_id, &self.panel_variant))
    }

    pub(crate) fn validate(&self, profile: &DeviceProfile) -> Result<()> {
        let invalid = |reason: String| {
            Err(Error::InvalidDevice {
                id: self.id.clone(),
                reason,
            })
        };
        if !profile.allows_panel_variant(&self.panel_variant) {
            return invalid(format!(
                "panel variant {:?} is not one of {:?} for profile {}",
                self.panel_variant, profile.panel_controllers, profile.id
            ));
        }
        if let Some(levels) = &self.gray_levels
            && !gray::is_increasing(levels)
        {
            return invalid(format!(
                "gray levels {levels:?} must increase from black to white"
            ));
        }
        Ok(())
    }
}

/// What the operator supplies to register a reader.
#[derive(Debug, Clone)]
pub struct NewDevice {
    /// The name for the new reader.
    pub id: DeviceId,
    /// The hardware model.
    pub profile_id: String,
    /// The controller probed on the unit, or `None` for the profile's default.
    pub panel_variant: Option<String>,
    /// How the reader is mounted.
    pub orientation: Orientation,
    /// Measured grays for the unit, if any.
    pub gray_levels: Option<GrayLevels>,
}

impl NewDevice {
    /// A portrait reader with the profile's default panel and no measured grays.
    #[must_use]
    pub fn new(id: DeviceId, profile_id: impl Into<String>) -> Self {
        Self {
            id,
            profile_id: profile_id.into(),
            panel_variant: None,
            orientation: Orientation::Portrait,
            gray_levels: None,
        }
    }
}

mod registry;

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::id::is_slug;
use crate::{Error, Orientation, Result};

pub use registry::ProfileRegistry;

/// A size in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Size {
    /// Pixels across.
    pub width: u32,
    /// Pixels down.
    pub height: u32,
}

impl Size {
    /// A size of `width` by `height` pixels.
    #[must_use]
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    /// The same size turned a quarter turn.
    #[must_use]
    pub const fn rotated(self) -> Self {
        Self::new(self.height, self.width)
    }

    const fn is_empty(self) -> bool {
        self.width == 0 || self.height == 0
    }
}

impl fmt::Display for Size {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}x{}", self.width, self.height)
    }
}

/// The layout size of each way a model can be mounted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Orientations {
    /// Size when upright.
    pub portrait: Size,
    /// Size when on its side.
    pub landscape: Size,
}

/// What a model offers for input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inputs {
    /// Has a touch panel.
    pub touch: bool,
    /// Turns pages by tilting.
    pub tilt: bool,
    /// Names of the physical keys.
    pub keys: Vec<String>,
}

/// The microcontroller family a model is built on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mcu {
    /// ESP32-C3.
    #[serde(rename = "esp32-c3")]
    Esp32C3,
    /// ESP32-S3.
    #[serde(rename = "esp32-s3")]
    Esp32S3,
    /// ESP32-C61.
    #[serde(rename = "esp32-c61")]
    Esp32C61,
}

/// How a model can tell it is on external power.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PowerDetect {
    /// A USB bus-voltage pin.
    Vbus,
    /// A charger status pin.
    Stat,
    /// A power-management chip.
    Pmic,
    /// Not available, or not yet known.
    None,
}

/// How far a profile's fields have been checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VerificationStatus {
    /// Fields come from CrossPoint source or documentation.
    UpstreamDocumented,
    /// A physical unit of this model passed hardware verification.
    HardwareVerified,
}

/// The shared description of one hardware model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeviceProfile {
    /// The profile's slug.
    pub id: String,
    /// The model's display name.
    pub name: String,
    /// The microcontroller family.
    pub mcu: Mcu,
    /// Has external RAM.
    pub has_psram: bool,
    /// Width of the default orientation.
    pub width: u32,
    /// Height of the default orientation.
    pub height: u32,
    /// The exact size CrossPoint's sleep screen draws. Served frames match it.
    pub sleep_screen_size: Size,
    /// Layout sizes per mounting.
    pub orientations: Orientations,
    /// Controllers a unit of this model may probe. Empty when not yet known.
    pub panel_controllers: Vec<String>,
    /// The controller assumed until a unit reports its own.
    pub default_panel_variant: Option<String>,
    /// Touch, tilt and keys.
    pub inputs: Inputs,
    /// Has a frontlight.
    pub has_frontlight: bool,
    /// Has a real-time clock.
    pub has_rtc: bool,
    /// How external power is detected.
    pub power_detect: PowerDetect,
    /// How far the fields have been checked.
    pub verification_status: VerificationStatus,
    /// Fields that still need a physical measurement on this model.
    #[serde(default)]
    pub needs_confirmation: Vec<String>,
}

impl DeviceProfile {
    /// The layout size for a mounting.
    #[must_use]
    pub fn layout_size(&self, orientation: Orientation) -> Size {
        if orientation.is_landscape() {
            self.orientations.landscape
        } else {
            self.orientations.portrait
        }
    }

    /// True when a unit of this model may report `variant`.
    ///
    /// A profile with no known controllers accepts any variant.
    #[must_use]
    pub fn allows_panel_variant(&self, variant: &str) -> bool {
        self.panel_controllers.is_empty() || self.panel_controllers.iter().any(|c| c == variant)
    }

    /// Checks that the profile's sizes and controllers agree with each other.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidProfile`] naming the first inconsistency.
    pub fn validate(&self) -> Result<()> {
        match self.inconsistency() {
            None => Ok(()),
            Some(reason) => Err(Error::InvalidProfile {
                id: self.id.clone(),
                reason,
            }),
        }
    }

    fn inconsistency(&self) -> Option<String> {
        let Orientations {
            portrait,
            landscape,
        } = self.orientations;
        let default = Size::new(self.width, self.height);
        let sleep = self.sleep_screen_size;
        let matches_an_orientation = |size| size == portrait || size == landscape;

        if !is_slug(&self.id) {
            return Some("id must be lowercase letters, digits and hyphens".into());
        }
        if portrait.is_empty() {
            return Some(format!("portrait size {portrait} has a zero side"));
        }
        if landscape != portrait.rotated() {
            return Some(format!(
                "landscape {landscape} is not portrait {portrait} rotated"
            ));
        }
        if !matches_an_orientation(default) {
            return Some(format!("default size {default} matches no orientation"));
        }
        if !matches_an_orientation(sleep) {
            return Some(format!("sleep screen size {sleep} matches no orientation"));
        }
        if let Some(variant) = &self.default_panel_variant
            && !self.panel_controllers.contains(variant)
        {
            return Some(format!(
                "default panel variant {variant} is not in panel_controllers"
            ));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn builtin(id: &str) -> DeviceProfile {
        ProfileRegistry::builtin().unwrap().get(id).unwrap().clone()
    }

    fn assert_invalid(profile: &DeviceProfile) {
        assert!(matches!(
            profile.validate(),
            Err(Error::InvalidProfile { .. })
        ));
    }

    #[test]
    fn layout_size_per_orientation() {
        let profile = builtin("xteink-x4-pro");
        let size = |orientation| profile.layout_size(orientation);
        assert_eq!(size(Orientation::Portrait), Size::new(480, 800));
        assert_eq!(size(Orientation::LandscapeCw), Size::new(800, 480));
        assert_eq!(size(Orientation::LandscapeCcw), Size::new(800, 480));
    }

    #[test]
    fn landscape_must_rotate_portrait() {
        let mut profile = builtin("xteink-x4-pro");
        profile.orientations.landscape = Size::new(800, 600);
        assert_invalid(&profile);
    }

    #[test]
    fn sleep_size_must_match() {
        let mut profile = builtin("xteink-x4-pro");
        profile.sleep_screen_size = Size::new(552, 768);
        assert_invalid(&profile);
    }

    #[test]
    fn zero_size_rejected() {
        let mut profile = builtin("xteink-x4-pro");
        profile.orientations = Orientations {
            portrait: Size::new(0, 800),
            landscape: Size::new(800, 0),
        };
        assert_invalid(&profile);
    }

    #[test]
    fn default_variant_must_be_listed() {
        let mut profile = builtin("xteink-x4-pro");
        profile.default_panel_variant = Some("ssd1683".into());
        assert_invalid(&profile);
    }

    #[test]
    fn panel_variants() {
        let profile = builtin("xteink-x4-pro");
        assert!(profile.allows_panel_variant("uc8279"));
        assert!(!profile.allows_panel_variant("ssd1683"));
        assert!(builtin("xteink-x3").allows_panel_variant("anything"));
    }
}

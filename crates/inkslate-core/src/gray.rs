use crate::{DeviceId, Error, Result};

/// Perceived gray of a panel's four levels, black to white.
///
/// These steer host dithering only. The served BMP always carries the native
/// palette `0/85/170/255`.
pub type GrayLevels = [u8; 4];

/// Even spacing, used for any panel that has not been measured.
pub const EVEN_LEVELS: GrayLevels = [0, 85, 170, 255];

/// Reference levels for a model and the controller probed on a unit.
///
/// Keyed on both, because the Free-Ink SDK measures per board and the same
/// controller behind different glass gives different grays.
#[must_use]
pub fn reference_levels(profile_id: &str, panel_variant: &str) -> GrayLevels {
    match (profile_id, panel_variant) {
        ("xteink-x4-pro", "ssd1677") => [0, 89, 204, 255],
        ("xteink-x4-pro" | "xteink-x4c", "uc8279") => [0, 43, 125, 255],
        ("xteink-x4-pro" | "xteink-x4c", "uc8179") => [0, 60, 179, 255],
        ("eego-a4", "uc8279c") => [0, 87, 168, 255],
        ("boox-picco", "ssd2677") => [0, 92, 199, 255],
        _ => EVEN_LEVELS,
    }
}

/// Refuses levels measured on reader `id` that do not run strictly from
/// dark to light.
pub(crate) fn check(id: &DeviceId, levels: &GrayLevels) -> Result<()> {
    if levels.is_sorted_by(|a, b| a < b) {
        return Ok(());
    }
    Err(Error::InvalidDevice {
        id: id.clone(),
        reason: format!("gray levels {levels:?} must increase from black to white"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measured_pairs() {
        assert_eq!(
            reference_levels("xteink-x4-pro", "ssd1677"),
            [0, 89, 204, 255]
        );
        assert_eq!(
            reference_levels("xteink-x4-pro", "uc8279"),
            [0, 43, 125, 255]
        );
        assert_eq!(reference_levels("xteink-x4c", "uc8179"), [0, 60, 179, 255]);
        assert_eq!(reference_levels("eego-a4", "uc8279c"), [0, 87, 168, 255]);
        assert_eq!(reference_levels("boox-picco", "ssd2677"), [0, 92, 199, 255]);
    }

    #[test]
    fn unmeasured_pairs_even() {
        assert_eq!(reference_levels("waveshare-397", "ssd1677"), EVEN_LEVELS);
        assert_eq!(reference_levels("seeed-sticky", "ssd2677"), EVEN_LEVELS);
        assert_eq!(reference_levels("xteink-x3", "unknown"), EVEN_LEVELS);
    }

    #[test]
    fn increasing_check() {
        let id = DeviceId::new("desk").unwrap();
        assert!(check(&id, &[0, 43, 125, 255]).is_ok());
        assert!(check(&id, &[0, 125, 125, 255]).is_err());
        assert!(check(&id, &[255, 170, 85, 0]).is_err());
    }
}

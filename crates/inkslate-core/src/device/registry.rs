use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{Device, NewDevice, UNKNOWN_PANEL};
use crate::atomic::{self, Access};
use crate::{ActionSecret, DeviceId, Error, GrayLevels, ProfileRegistry, PullToken, Result, gray};

const VERSION: u32 = 1;

/// The readers registered on this host.
///
/// A non-empty registry always has exactly one primary device.
#[derive(Debug, Clone, Default)]
pub struct DeviceRegistry {
    devices: Vec<Device>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DevicesFile {
    version: u32,
    devices: Vec<Device>,
}

impl DeviceRegistry {
    /// Reads the devices file. A missing file is an empty registry.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] or [`Error::Parse`] when the file cannot be read,
    /// [`Error::UnsupportedVersion`] for a newer file, and
    /// [`Error::InvalidDevice`], [`Error::DuplicateDevice`] or
    /// [`Error::UnknownProfile`] when the records break a rule.
    pub fn load(path: &Path, profiles: &ProfileRegistry) -> Result<Self> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(Error::io(path, e)),
        };
        let file: DevicesFile =
            serde_json::from_str(&text).map_err(|e| Error::parse(path.display(), e))?;
        if file.version != VERSION {
            return Err(Error::UnsupportedVersion(file.version));
        }
        let registry = Self {
            devices: file.devices,
        };
        registry.validate(profiles)?;
        Ok(registry)
    }

    /// Writes the devices file, readable by its owner only where the platform
    /// has file modes.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] when the file cannot be written.
    pub fn save(&self, path: &Path) -> Result<()> {
        let file = DevicesFile {
            version: VERSION,
            devices: self.devices.clone(),
        };
        let mut text =
            serde_json::to_string_pretty(&file).map_err(|e| Error::parse(path.display(), e))?;
        text.push('\n');
        atomic::write(path, text.as_bytes(), Access::OwnerOnly)
    }

    /// Registers a reader with a fresh pull token. The first one becomes primary.
    ///
    /// # Errors
    ///
    /// [`Error::DuplicateDevice`], [`Error::UnknownProfile`],
    /// [`Error::InvalidDevice`], or [`Error::Random`].
    pub fn add(&mut self, new: NewDevice, profiles: &ProfileRegistry) -> Result<&Device> {
        if self.position(&new.id).is_some() {
            return Err(Error::DuplicateDevice(new.id));
        }
        let profile = profiles.get(&new.profile_id)?;
        let panel_variant = new
            .panel_variant
            .or_else(|| profile.default_panel_variant.clone())
            .unwrap_or_else(|| UNKNOWN_PANEL.to_owned());
        let device = Device {
            id: new.id,
            profile_id: new.profile_id,
            panel_variant,
            gray_levels: new.gray_levels,
            orientation: new.orientation,
            is_primary: self.devices.is_empty(),
            pull_token: PullToken::generate()?,
            action_secret: None,
        };
        device.validate(profile)?;
        self.devices.push(device);
        Ok(&self.devices[self.devices.len() - 1])
    }

    /// Removes a reader and returns its record.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownDevice`], or [`Error::PrimaryInUse`] when it is the
    /// primary and other devices remain.
    pub fn remove(&mut self, id: &DeviceId) -> Result<Device> {
        let index = self.require(id)?;
        if self.devices[index].is_primary && self.devices.len() > 1 {
            return Err(Error::PrimaryInUse(id.clone()));
        }
        Ok(self.devices.remove(index))
    }

    /// Makes one reader the primary and clears the flag on the rest.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownDevice`].
    pub fn set_primary(&mut self, id: &DeviceId) -> Result<()> {
        let index = self.require(id)?;
        for (i, device) in self.devices.iter_mut().enumerate() {
            device.is_primary = i == index;
        }
        Ok(())
    }

    /// Replaces a reader's pull token and returns the new one.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownDevice`] or [`Error::Random`].
    pub fn rotate_token(&mut self, id: &DeviceId) -> Result<&PullToken> {
        let index = self.require(id)?;
        let device = &mut self.devices[index];
        device.pull_token = PullToken::generate()?;
        Ok(&device.pull_token)
    }

    /// Turns actions on for a reader and returns its new secret.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownDevice`], [`Error::Random`], or
    /// [`Error::InvalidDevice`] when actions are already on.
    pub fn enable_actions(&mut self, id: &DeviceId) -> Result<&ActionSecret> {
        let index = self.require(id)?;
        if self.devices[index].action_secret.is_some() {
            return Err(Error::InvalidDevice {
                id: id.clone(),
                reason: "actions are already on; rotate the secret to replace it".to_owned(),
            });
        }
        Ok(self.devices[index]
            .action_secret
            .insert(ActionSecret::generate()?))
    }

    /// Replaces a reader's action secret and returns the new one.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownDevice`], [`Error::Random`], or
    /// [`Error::InvalidDevice`] when actions are off.
    pub fn rotate_action_secret(&mut self, id: &DeviceId) -> Result<&ActionSecret> {
        let index = self.require(id)?;
        if self.devices[index].action_secret.is_none() {
            return Err(Error::InvalidDevice {
                id: id.clone(),
                reason: "actions are off; enable them first".to_owned(),
            });
        }
        Ok(self.devices[index]
            .action_secret
            .insert(ActionSecret::generate()?))
    }

    /// Turns actions off for a reader. Its secret stops working at once.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownDevice`].
    pub fn disable_actions(&mut self, id: &DeviceId) -> Result<()> {
        let index = self.require(id)?;
        self.devices[index].action_secret = None;
        Ok(())
    }

    /// Sets the grays measured on a reader's panel, or clears them with
    /// `None` so the reference table applies again.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownDevice`], or [`Error::InvalidDevice`] when the levels
    /// do not increase from black to white.
    pub fn set_gray_levels(&mut self, id: &DeviceId, levels: Option<GrayLevels>) -> Result<()> {
        let index = self.require(id)?;
        if let Some(levels) = &levels
            && !gray::is_increasing(levels)
        {
            return Err(Error::InvalidDevice {
                id: id.clone(),
                reason: format!("gray levels {levels:?} must increase from black to white"),
            });
        }
        self.devices[index].gray_levels = levels;
        Ok(())
    }

    /// Looks up a reader.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownDevice`].
    pub fn get(&self, id: &DeviceId) -> Result<&Device> {
        self.require(id).map(|index| &self.devices[index])
    }

    /// The reader named `id`, if `token` is its pull token.
    ///
    /// An unknown id and a wrong token give the same answer.
    #[must_use]
    pub fn authenticate(&self, id: &str, token: &str) -> Option<&Device> {
        self.devices
            .iter()
            .find(|device| device.id.as_str() == id)
            .filter(|device| device.pull_token.matches(token))
    }

    /// The primary reader, or `None` when nothing is registered.
    #[must_use]
    pub fn primary(&self) -> Option<&Device> {
        self.devices.iter().find(|device| device.is_primary)
    }

    /// The named reader, or the primary when no id is given.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownDevice`], or [`Error::NoDevices`] when no id is given
    /// and nothing is registered.
    pub fn resolve(&self, id: Option<&DeviceId>) -> Result<&Device> {
        match id {
            Some(id) => self.get(id),
            None => self.primary().ok_or(Error::NoDevices),
        }
    }

    /// The readers in the order they were registered.
    pub fn iter(&self) -> impl Iterator<Item = &Device> {
        self.devices.iter()
    }

    /// How many readers are registered.
    #[must_use]
    pub fn len(&self) -> usize {
        self.devices.len()
    }

    /// True when no reader is registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.devices.is_empty()
    }

    fn position(&self, id: &DeviceId) -> Option<usize> {
        self.devices.iter().position(|device| &device.id == id)
    }

    fn require(&self, id: &DeviceId) -> Result<usize> {
        self.position(id)
            .ok_or_else(|| Error::UnknownDevice(id.clone()))
    }

    fn validate(&self, profiles: &ProfileRegistry) -> Result<()> {
        for (index, device) in self.devices.iter().enumerate() {
            device.validate(profiles.get(&device.profile_id)?)?;
            let earlier = &self.devices[..index];
            if earlier.iter().any(|other| other.id == device.id) {
                return Err(Error::DuplicateDevice(device.id.clone()));
            }
            let token = device.pull_token.expose();
            if earlier.iter().any(|other| other.pull_token.matches(token)) {
                return Err(Error::InvalidDevice {
                    id: device.id.clone(),
                    reason: "pull token is shared with another device".into(),
                });
            }
        }
        let primaries = self.devices.iter().filter(|d| d.is_primary).count();
        match self.devices.first() {
            Some(first) if primaries != 1 => Err(Error::InvalidDevice {
                id: first.id.clone(),
                reason: format!("found {primaries} primary devices; there must be exactly one"),
            }),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Orientation, Size};

    fn profiles() -> ProfileRegistry {
        ProfileRegistry::builtin().unwrap()
    }

    fn id(text: &str) -> DeviceId {
        DeviceId::new(text).unwrap()
    }

    fn registry_of(entries: &[(&str, &str)]) -> DeviceRegistry {
        let mut registry = DeviceRegistry::default();
        for (device, profile) in entries {
            registry
                .add(NewDevice::new(id(device), *profile), &profiles())
                .unwrap();
        }
        registry
    }

    fn desk_and_shelf() -> DeviceRegistry {
        registry_of(&[("desk", "xteink-x4-pro"), ("shelf", "xteink-x3")])
    }

    #[test]
    fn first_device_is_primary() {
        let registry = desk_and_shelf();
        assert_eq!(registry.primary().unwrap().id, id("desk"));
        assert!(!registry.get(&id("shelf")).unwrap().is_primary);
    }

    #[test]
    fn default_panel_from_profile() {
        let registry = desk_and_shelf();
        assert_eq!(registry.get(&id("desk")).unwrap().panel_variant, "ssd1677");
        assert_eq!(
            registry.get(&id("shelf")).unwrap().panel_variant,
            UNKNOWN_PANEL
        );
    }

    #[test]
    fn tokens_are_unique() {
        let registry = desk_and_shelf();
        let desk = &registry.get(&id("desk")).unwrap().pull_token;
        let shelf = &registry.get(&id("shelf")).unwrap().pull_token;
        assert!(!desk.matches(shelf.expose()));
    }

    #[test]
    fn duplicate_id_rejected() {
        let mut registry = registry_of(&[("desk", "xteink-x4-pro")]);
        let again = registry.add(NewDevice::new(id("desk"), "xteink-x3"), &profiles());
        assert!(matches!(again, Err(Error::DuplicateDevice(_))));
    }

    #[test]
    fn unknown_profile_rejected() {
        let mut registry = DeviceRegistry::default();
        let result = registry.add(NewDevice::new(id("desk"), "kindle"), &profiles());
        assert!(matches!(result, Err(Error::UnknownProfile(_))));
        assert!(registry.is_empty());
    }

    #[test]
    fn foreign_panel_rejected() {
        let mut new = NewDevice::new(id("desk"), "xteink-x4-pro");
        new.panel_variant = Some("ssd1683".into());
        let result = DeviceRegistry::default().add(new, &profiles()).cloned();
        assert!(matches!(result, Err(Error::InvalidDevice { .. })));
    }

    #[test]
    fn unordered_grays_rejected() {
        let mut new = NewDevice::new(id("desk"), "xteink-x4-pro");
        new.gray_levels = Some([0, 200, 100, 255]);
        let result = DeviceRegistry::default().add(new, &profiles()).cloned();
        assert!(matches!(result, Err(Error::InvalidDevice { .. })));
    }

    #[test]
    fn dither_levels_prefer_override() {
        let mut registry = DeviceRegistry::default();
        let mut new = NewDevice::new(id("desk"), "xteink-x4-pro");
        new.panel_variant = Some("uc8279".into());
        let table = registry.add(new.clone(), &profiles()).unwrap();
        assert_eq!(table.dither_levels(), [0, 43, 125, 255]);

        new.id = id("shelf");
        new.gray_levels = Some([0, 70, 150, 255]);
        let measured = registry.add(new, &profiles()).unwrap();
        assert_eq!(measured.dither_levels(), [0, 70, 150, 255]);
    }

    #[test]
    fn layout_size_from_profile() {
        let profiles = profiles();
        let mut registry = DeviceRegistry::default();
        let mut new = NewDevice::new(id("shelf"), "xteink-x3");
        new.orientation = Orientation::LandscapeCcw;
        let device = registry.add(new, &profiles).unwrap();
        let profile = profiles.get(&device.profile_id).unwrap();
        assert_eq!(device.layout_size(profile), Size::new(792, 528));
    }

    #[test]
    fn set_primary_moves_flag() {
        let mut registry = desk_and_shelf();
        registry.set_primary(&id("shelf")).unwrap();
        assert_eq!(registry.primary().unwrap().id, id("shelf"));
        assert_eq!(registry.iter().filter(|d| d.is_primary).count(), 1);
    }

    #[test]
    fn primary_removal_guarded() {
        let mut registry = desk_and_shelf();
        assert!(matches!(
            registry.remove(&id("desk")),
            Err(Error::PrimaryInUse(_))
        ));
        registry.remove(&id("shelf")).unwrap();
        registry.remove(&id("desk")).unwrap();
        assert!(registry.is_empty());
    }

    #[test]
    fn actions_enable_once() {
        let mut registry = registry_of(&[("desk", "xteink-x4-pro")]);
        assert!(registry.rotate_action_secret(&id("desk")).is_err());
        let first = registry.enable_actions(&id("desk")).unwrap().clone();
        assert!(registry.enable_actions(&id("desk")).is_err());
        let second = registry.rotate_action_secret(&id("desk")).unwrap().clone();
        assert_ne!(first.expose(), second.expose());
        registry.disable_actions(&id("desk")).unwrap();
        assert!(registry.get(&id("desk")).unwrap().action_secret.is_none());
    }

    #[test]
    fn rotation_replaces_token() {
        let mut registry = registry_of(&[("desk", "xteink-x4-pro")]);
        let old = registry.get(&id("desk")).unwrap().pull_token.clone();
        let new = registry.rotate_token(&id("desk")).unwrap().clone();
        assert!(!old.matches(new.expose()));
        let stored = &registry.get(&id("desk")).unwrap().pull_token;
        assert!(stored.matches(new.expose()));
    }

    #[test]
    fn resolve_defaults_to_primary() {
        let registry = desk_and_shelf();
        assert_eq!(registry.resolve(None).unwrap().id, id("desk"));
        assert_eq!(
            registry.resolve(Some(&id("shelf"))).unwrap().id,
            id("shelf")
        );
        assert!(matches!(
            registry.resolve(Some(&id("attic"))),
            Err(Error::UnknownDevice(_))
        ));
        assert!(matches!(
            DeviceRegistry::default().resolve(None),
            Err(Error::NoDevices)
        ));
    }

    #[test]
    fn gray_levels_can_change() {
        let mut registry = desk_and_shelf();
        registry
            .set_gray_levels(&id("desk"), Some([0, 100, 220, 255]))
            .unwrap();
        assert_eq!(
            registry.get(&id("desk")).unwrap().gray_levels,
            Some([0, 100, 220, 255])
        );

        let error = registry
            .set_gray_levels(&id("desk"), Some([0, 220, 100, 255]))
            .unwrap_err();
        assert!(matches!(error, Error::InvalidDevice { .. }));
        assert!(registry.set_gray_levels(&id("nope"), None).is_err());

        registry.set_gray_levels(&id("desk"), None).unwrap();
        assert_eq!(registry.get(&id("desk")).unwrap().gray_levels, None);
    }

    #[test]
    fn authentication() {
        let registry = desk_and_shelf();
        let desk = registry
            .get(&id("desk"))
            .unwrap()
            .pull_token
            .expose()
            .to_owned();
        let shelf = registry
            .get(&id("shelf"))
            .unwrap()
            .pull_token
            .expose()
            .to_owned();

        assert_eq!(registry.authenticate("desk", &desk).unwrap().id, id("desk"));
        assert!(registry.authenticate("desk", &shelf).is_none());
        assert!(registry.authenticate("desk", "").is_none());
        assert!(registry.authenticate("attic", &desk).is_none());
        assert!(registry.authenticate("../desk", &desk).is_none());
    }

    #[test]
    fn debug_hides_tokens() {
        let registry = registry_of(&[("desk", "xteink-x4-pro")]);
        let token = registry.primary().unwrap().pull_token.expose().to_owned();
        assert!(!format!("{registry:?}").contains(&token));
    }
}

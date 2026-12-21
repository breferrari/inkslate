use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::Path;

use super::DeviceProfile;
use crate::{Error, Result};

const BUILTIN: [&str; 11] = [
    include_str!("../../../../profiles/boox-picco.json"),
    include_str!("../../../../profiles/eego-a4.json"),
    include_str!("../../../../profiles/m5-papermono.json"),
    include_str!("../../../../profiles/metalio-eink4.json"),
    include_str!("../../../../profiles/onepage.json"),
    include_str!("../../../../profiles/seeed-sticky.json"),
    include_str!("../../../../profiles/waveshare-397.json"),
    include_str!("../../../../profiles/xteink-x3.json"),
    include_str!("../../../../profiles/xteink-x4.json"),
    include_str!("../../../../profiles/xteink-x4-pro.json"),
    include_str!("../../../../profiles/xteink-x4c.json"),
];

/// Every known profile, keyed by id.
#[derive(Debug, Clone, Default)]
pub struct ProfileRegistry {
    profiles: BTreeMap<String, DeviceProfile>,
}

impl ProfileRegistry {
    /// The profiles in the repository's `profiles/` directory, compiled in.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] or [`Error::InvalidProfile`] if a shipped file is broken.
    pub fn builtin() -> Result<Self> {
        let mut registry = Self::default();
        for text in BUILTIN {
            registry.insert_json(text, "a built-in profile")?;
        }
        Ok(registry)
    }

    /// Adds or replaces profiles from every `*.json` file in `dir`.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] when the directory or a file cannot be read, and
    /// [`Error::Parse`] or [`Error::InvalidProfile`] for a broken file.
    pub fn load_dir(&mut self, dir: &Path) -> Result<()> {
        let mut paths: Vec<_> = fs::read_dir(dir)
            .map_err(|e| Error::io(dir, e))?
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
            .collect();
        paths.sort();
        for path in paths {
            let text = fs::read_to_string(&path).map_err(|e| Error::io(&path, e))?;
            self.insert_json(&text, path.display())?;
        }
        Ok(())
    }

    /// Looks up a profile.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownProfile`] when no profile has this id. There is no
    /// fallback profile.
    pub fn get(&self, id: &str) -> Result<&DeviceProfile> {
        self.profiles
            .get(id)
            .ok_or_else(|| Error::UnknownProfile(id.to_owned()))
    }

    /// The profiles in id order.
    pub fn iter(&self) -> impl Iterator<Item = &DeviceProfile> {
        self.profiles.values()
    }

    /// How many profiles are known.
    #[must_use]
    pub fn len(&self) -> usize {
        self.profiles.len()
    }

    /// True when no profile is known.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.profiles.is_empty()
    }

    fn insert_json(&mut self, text: &str, origin: impl fmt::Display) -> Result<()> {
        let profile: DeviceProfile =
            serde_json::from_str(text).map_err(|e| Error::parse(origin, e))?;
        profile.validate()?;
        self.profiles.insert(profile.id.clone(), profile);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Mcu, Size, VerificationStatus};

    #[test]
    fn eleven_builtin_profiles() {
        let registry = ProfileRegistry::builtin().unwrap();
        let ids: Vec<_> = registry.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "boox-picco",
                "eego-a4",
                "m5-papermono",
                "metalio-eink4",
                "onepage",
                "seeed-sticky",
                "waveshare-397",
                "xteink-x3",
                "xteink-x4",
                "xteink-x4-pro",
                "xteink-x4c",
            ]
        );
    }

    #[test]
    fn all_upstream_documented() {
        let registry = ProfileRegistry::builtin().unwrap();
        for profile in registry.iter() {
            assert_eq!(
                profile.verification_status,
                VerificationStatus::UpstreamDocumented,
                "{}",
                profile.id
            );
        }
    }

    #[test]
    fn geometry_per_profile() {
        let registry = ProfileRegistry::builtin().unwrap();
        let portrait = |id| registry.get(id).unwrap().orientations.portrait;
        assert_eq!(portrait("xteink-x4-pro"), Size::new(480, 800));
        assert_eq!(portrait("xteink-x3"), Size::new(528, 792));
        assert_eq!(portrait("eego-a4"), Size::new(552, 768));
    }

    #[test]
    fn c3_without_psram() {
        let registry = ProfileRegistry::builtin().unwrap();
        for id in ["xteink-x4", "xteink-x3"] {
            let profile = registry.get(id).unwrap();
            assert_eq!(profile.mcu, Mcu::Esp32C3);
            assert!(!profile.has_psram);
        }
    }

    #[test]
    fn unknown_profile() {
        let registry = ProfileRegistry::builtin().unwrap();
        assert!(matches!(
            registry.get("kindle"),
            Err(Error::UnknownProfile(id)) if id == "kindle"
        ));
    }

    #[test]
    fn directory_overrides_builtin() {
        let dir = tempfile::tempdir().unwrap();
        let mut registry = ProfileRegistry::builtin().unwrap();
        let mut custom = registry.get("xteink-x4").unwrap().clone();
        custom.name = "Custom X4".into();
        let json = serde_json::to_string(&custom).unwrap();
        fs::write(dir.path().join("x4.json"), json).unwrap();
        fs::write(dir.path().join("notes.txt"), "ignored").unwrap();

        registry.load_dir(dir.path()).unwrap();
        assert_eq!(registry.len(), 11);
        assert_eq!(registry.get("xteink-x4").unwrap().name, "Custom X4");
    }

    #[test]
    fn broken_file_rejected() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("bad.json"), "{\"id\": \"bad\"}").unwrap();
        let mut registry = ProfileRegistry::default();
        assert!(matches!(
            registry.load_dir(dir.path()),
            Err(Error::Parse { .. })
        ));
    }
}

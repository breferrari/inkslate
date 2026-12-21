use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::atomic::{self, Access};
use crate::{DeviceId, Error, Result};

const ENV_OVERRIDE: &str = "INKSLATE_DATA_DIR";
const APP_DIR: &str = "inkslate";

/// The host directory that holds device records, frames and media.
///
/// It lives outside the repository, so tokens and frames are never committed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataDir {
    root: PathBuf,
}

impl DataDir {
    /// The directory named by `INKSLATE_DATA_DIR`, or the per-user data location.
    ///
    /// # Errors
    ///
    /// [`Error::NoDataDir`] when the environment names neither.
    pub fn from_env() -> Result<Self> {
        locate(|name| std::env::var_os(name))
            .map(Self::at)
            .ok_or(Error::NoDataDir)
    }

    /// A data directory at an explicit path.
    #[must_use]
    pub fn at(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// The directory itself.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The file that holds the device registry and its pull tokens.
    #[must_use]
    pub fn devices_file(&self) -> PathBuf {
        self.root.join("devices.json")
    }

    /// The directory for operator-supplied images.
    #[must_use]
    pub fn media_dir(&self) -> PathBuf {
        self.root.join("media")
    }

    /// The file that holds a reader's current frame.
    #[must_use]
    pub fn frame_file(&self, id: &DeviceId) -> PathBuf {
        self.frame_slot(id).join("frame.bmp")
    }

    /// Stores a reader's current frame, replacing the last one in one step.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] when the frame cannot be written.
    pub fn write_frame(&self, id: &DeviceId, bytes: &[u8]) -> Result<()> {
        atomic::write(&self.frame_file(id), bytes, Access::Default)
    }

    /// A reader's current frame, or `None` when none has been rendered.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] when a frame exists but cannot be read.
    pub fn read_frame(&self, id: &DeviceId) -> Result<Option<Vec<u8>>> {
        let path = self.frame_file(id);
        match fs::read(&path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(Error::io(path, e)),
        }
    }

    /// Deletes everything stored for a reader. A missing slot is not an error.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] when the slot exists but cannot be removed.
    pub fn remove_frame_slot(&self, id: &DeviceId) -> Result<()> {
        let slot = self.frame_slot(id);
        match fs::remove_dir_all(&slot) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(Error::io(slot, e)),
            _ => Ok(()),
        }
    }

    fn frame_slot(&self, id: &DeviceId) -> PathBuf {
        self.root.join("frames").join(id.as_str())
    }
}

fn locate(env: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let dir = |name| {
        env(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    if let Some(chosen) = dir(ENV_OVERRIDE) {
        return Some(chosen);
    }
    let base = if cfg!(windows) {
        dir("LOCALAPPDATA")
    } else if cfg!(target_os = "macos") {
        dir("HOME").map(|home| home.join("Library").join("Application Support"))
    } else {
        dir("XDG_DATA_HOME").or_else(|| dir("HOME").map(|home| home.join(".local").join("share")))
    };
    base.map(|base| base.join(APP_DIR))
}

#[cfg(test)]
mod tests {
    use super::*;

    type Env = &'static [(&'static str, &'static str)];

    fn lookup(pairs: Env) -> impl Fn(&str) -> Option<OsString> {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| OsString::from(value))
        }
    }

    fn id(text: &str) -> DeviceId {
        DeviceId::new(text).unwrap()
    }

    #[test]
    fn override_wins() {
        let env: Env = &[
            ("INKSLATE_DATA_DIR", "chosen"),
            ("LOCALAPPDATA", "local"),
            ("HOME", "home"),
            ("XDG_DATA_HOME", "xdg"),
        ];
        assert_eq!(locate(lookup(env)), Some(PathBuf::from("chosen")));
    }

    #[test]
    fn per_user_default() {
        let env: Env = &[
            ("LOCALAPPDATA", "base"),
            ("HOME", "base"),
            ("XDG_DATA_HOME", "base"),
        ];
        let located = locate(lookup(env)).unwrap();
        assert!(located.starts_with("base"));
        assert!(located.ends_with(APP_DIR));
    }

    #[test]
    fn empty_environment() {
        let env: Env = &[("INKSLATE_DATA_DIR", "")];
        assert_eq!(locate(lookup(env)), None);
    }

    #[test]
    fn frame_round_trip() {
        let temp = tempfile::tempdir().unwrap();
        let data = DataDir::at(temp.path());
        assert_eq!(data.read_frame(&id("desk")).unwrap(), None);

        data.write_frame(&id("desk"), b"one").unwrap();
        data.write_frame(&id("desk"), b"two").unwrap();
        data.write_frame(&id("shelf"), b"other").unwrap();
        assert_eq!(data.read_frame(&id("desk")).unwrap().unwrap(), b"two");
        assert_eq!(data.read_frame(&id("shelf")).unwrap().unwrap(), b"other");
    }

    #[test]
    fn slot_removal() {
        let temp = tempfile::tempdir().unwrap();
        let data = DataDir::at(temp.path());
        data.write_frame(&id("desk"), b"one").unwrap();
        data.write_frame(&id("shelf"), b"other").unwrap();

        data.remove_frame_slot(&id("desk")).unwrap();
        data.remove_frame_slot(&id("desk")).unwrap();
        assert_eq!(data.read_frame(&id("desk")).unwrap(), None);
        assert!(data.read_frame(&id("shelf")).unwrap().is_some());
    }
}

use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::atomic::{self, Access};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::lock::{self, DataLock};
use crate::{ActionStates, DeviceId, Error, FrameMeta, PullOutcome, PullRecord, Result};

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

    /// Holds the devices file, for a change that reads it and writes it back.
    /// Take it before [`DataDir::lock_slot`] when both are needed.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] when the lock file cannot be opened or locked.
    pub fn lock_devices(&self) -> Result<DataLock> {
        lock::acquire(&self.root.join("devices.lock"))
    }

    /// The file that holds the operator's actions and their commands.
    #[must_use]
    pub fn actions_file(&self) -> PathBuf {
        self.root.join("actions.json")
    }

    /// Holds the actions file, for a change that reads it and writes it back.
    /// Take it before [`DataDir::lock_slot`] when both are needed.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] when the lock file cannot be opened or locked.
    pub fn lock_actions(&self) -> Result<DataLock> {
        lock::acquire(&self.root.join("actions.lock"))
    }

    /// What is known of each action.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] or [`Error::Parse`] when the file exists but cannot be read.
    pub fn action_states(&self) -> Result<ActionStates> {
        Ok(read_json(&self.states_file())?.unwrap_or_default())
    }

    /// Changes what is known of the actions, held against every other change
    /// until it is stored. Nothing is stored when `change` fails.
    ///
    /// A caller that also needs a reader's slot takes the slot first, and
    /// `change` must take no lock.
    ///
    /// # Errors
    ///
    /// The errors of `change`, and [`Error::Io`] or [`Error::Parse`] when the
    /// file cannot be read or written.
    pub fn change_action_states<T, E: From<Error>>(
        &self,
        change: impl FnOnce(&mut ActionStates) -> std::result::Result<T, E>,
    ) -> std::result::Result<T, E> {
        let _lock = lock::acquire(&self.root.join("action-states.lock"))?;
        let mut states = self.action_states()?;
        let changed = change(&mut states)?;
        write_json(&self.states_file(), &states)?;
        Ok(changed)
    }

    /// Sets a damaged record of the actions' states aside, so that nothing is
    /// known of any. Returns the reason when it was damaged.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] when the file cannot be read or written.
    pub fn mend_action_states(&self) -> Result<Option<Error>> {
        let _lock = lock::acquire(&self.root.join("action-states.lock"))?;
        match self.action_states() {
            Err(damage @ Error::Parse { .. }) => {
                write_json(&self.states_file(), &ActionStates::default())?;
                Ok(Some(damage))
            }
            read => read.map(|_| None),
        }
    }

    /// Holds the data directory for a host that serves it. `None` when
    /// another host does.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] when the lock file cannot be opened or locked.
    pub fn lock_host(&self) -> Result<Option<DataLock>> {
        lock::try_acquire(&self.root.join("serve.lock"))
    }

    /// Holds a reader's slot, for a change to more than one of its files or
    /// one that depends on what a file holds. Waits for the present holder,
    /// so a thread that asks twice waits forever.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] when the lock file cannot be opened or locked.
    pub fn lock_slot(&self, id: &DeviceId) -> Result<DataLock> {
        lock::acquire(&self.root.join(format!("{id}.slot.lock")))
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
        read(&self.frame_file(id))
    }

    /// Stores the description of a reader's current frame.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] when the file cannot be written.
    pub fn write_frame_meta(&self, meta: &FrameMeta) -> Result<()> {
        write_json(&self.frame_meta_file(&meta.device_id), meta)
    }

    /// The description of a reader's current frame, or `None` when there is none.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] or [`Error::Parse`] when the file exists but cannot be read.
    pub fn read_frame_meta(&self, id: &DeviceId) -> Result<Option<FrameMeta>> {
        read_json(&self.frame_meta_file(id))
    }

    /// Stores a named file in a reader's slot, replacing it in one step.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] when `name` is not a plain file name or the file
    /// cannot be written.
    pub fn write_slot_file(&self, id: &DeviceId, name: &str, bytes: &[u8]) -> Result<()> {
        atomic::write(&self.slot_file(id, name)?, bytes, Access::Default)
    }

    /// A named file from a reader's slot, or `None` when it does not exist.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] when `name` is not a plain file name or the file
    /// exists but cannot be read.
    pub fn read_slot_file(&self, id: &DeviceId, name: &str) -> Result<Option<Vec<u8>>> {
        read(&self.slot_file(id, name)?)
    }

    /// A named JSON record from a reader's slot, or `None` when it does not
    /// exist.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] when the record is damaged, and [`Error::Io`] when
    /// `name` is not a plain file name or the file cannot be read.
    pub fn read_slot_json<T: DeserializeOwned>(
        &self,
        id: &DeviceId,
        name: &str,
    ) -> Result<Option<T>> {
        read_json(&self.slot_file(id, name)?)
    }

    /// Stores a named JSON record in a reader's slot, replacing it in one step.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] when the record cannot be written as JSON, and
    /// [`Error::Io`] when `name` is not a plain file name or the file cannot
    /// be written.
    pub fn write_slot_json<T: Serialize>(
        &self,
        id: &DeviceId,
        name: &str,
        record: &T,
    ) -> Result<()> {
        write_json(&self.slot_file(id, name)?, record)
    }

    /// Deletes a named file from a reader's slot. A missing file is not an error.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] when `name` is not a plain file name or the file
    /// exists but cannot be removed.
    pub fn remove_slot_file(&self, id: &DeviceId, name: &str) -> Result<()> {
        let path = self.slot_file(id, name)?;
        match fs::remove_file(&path) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(Error::io(path, e)),
            _ => Ok(()),
        }
    }

    /// Stores a reader's most recent pull. A pull of the screen is kept apart
    /// from a pull of a frame, so neither hides the other.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] when the file cannot be written.
    pub fn write_pull(&self, id: &DeviceId, record: &PullRecord) -> Result<()> {
        write_json(&self.pull_file(id, record.outcome), record)
    }

    /// A reader's most recent pull of a frame or the placeholder, or `None`
    /// when it has never pulled one.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] or [`Error::Parse`] when the file exists but cannot be read.
    pub fn read_pull(&self, id: &DeviceId) -> Result<Option<PullRecord>> {
        let record: Option<PullRecord> = read_json(&self.pull_file(id, PullOutcome::Frame))?;
        Ok(record.filter(|record| record.outcome != PullOutcome::Screen))
    }

    /// A reader's most recent pull of its screen's description, or `None`
    /// when it has never pulled one.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] or [`Error::Parse`] when the file exists but cannot be read.
    pub fn read_screen_pull(&self, id: &DeviceId) -> Result<Option<PullRecord>> {
        read_json(&self.pull_file(id, PullOutcome::Screen))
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

    fn states_file(&self) -> PathBuf {
        self.root.join("action-states.json")
    }

    fn slot_file(&self, id: &DeviceId, name: &str) -> Result<PathBuf> {
        let plain = !name.is_empty()
            && !name.starts_with('.')
            && name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.');
        if plain {
            Ok(self.frame_slot(id).join(name))
        } else {
            let source = std::io::Error::new(ErrorKind::InvalidInput, "not a plain file name");
            Err(Error::io(self.frame_slot(id).join(name), source))
        }
    }

    fn pull_file(&self, id: &DeviceId, outcome: PullOutcome) -> PathBuf {
        self.frame_slot(id).join(match outcome {
            PullOutcome::Frame | PullOutcome::Placeholder => "pull.json",
            PullOutcome::Screen => "screen-pull.json",
        })
    }

    fn frame_meta_file(&self, id: &DeviceId) -> PathBuf {
        self.frame_slot(id).join("frame.json")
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

/// A file's bytes, or `None` when it does not exist.
pub(crate) fn read(path: &Path) -> Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(Error::io(path, e)),
    }
}

fn write_json(path: &Path, record: &impl Serialize) -> Result<()> {
    let text = serde_json::to_vec_pretty(record).map_err(|e| Error::parse(path.display(), e))?;
    atomic::write(path, &text, Access::Default)
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    let Some(bytes) = read(path)? else {
        return Ok(None);
    };
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|e| Error::parse(path.display(), e))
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
    fn meta_round_trip() {
        let temp = tempfile::tempdir().unwrap();
        let data = DataDir::at(temp.path());
        assert_eq!(data.read_frame_meta(&id("desk")).unwrap(), None);

        let meta = FrameMeta {
            device_id: id("desk"),
            profile_id: "xteink-x4-pro".into(),
            layout: "command".into(),
            orientation: crate::Orientation::Portrait,
            mode: "gray4".into(),
            panel_variant: "uc8279".into(),
            width: 480,
            height: 800,
            hash: "ab".repeat(32),
            rendered_at: "2026-12-21T01:00:00Z".into(),
            data_updated_at: "2026-12-21T01:00:00Z".into(),
            show_stamp: true,
        };
        data.write_frame_meta(&meta).unwrap();
        assert_eq!(data.read_frame_meta(&id("desk")).unwrap(), Some(meta));
    }

    #[test]
    fn pull_round_trip() {
        let temp = tempfile::tempdir().unwrap();
        let data = DataDir::at(temp.path());
        assert_eq!(data.read_pull(&id("desk")).unwrap(), None);

        let record = PullRecord {
            at: "2026-12-21T01:53:57Z".into(),
            outcome: crate::PullOutcome::Placeholder,
            hash: "cd".repeat(32),
        };
        data.write_pull(&id("desk"), &record).unwrap();
        assert_eq!(data.read_pull(&id("desk")).unwrap(), Some(record));

        data.remove_frame_slot(&id("desk")).unwrap();
        assert_eq!(data.read_pull(&id("desk")).unwrap(), None);
    }

    #[test]
    fn slot_files() {
        let temp = tempfile::tempdir().unwrap();
        let data = DataDir::at(temp.path());
        assert_eq!(
            data.read_slot_file(&id("desk"), "playlist.json").unwrap(),
            None
        );

        data.write_slot_file(&id("desk"), "playlist.json", b"{}")
            .unwrap();
        let read = data.read_slot_file(&id("desk"), "playlist.json").unwrap();
        assert_eq!(read.as_deref(), Some(&b"{}"[..]));

        data.remove_slot_file(&id("desk"), "playlist.json").unwrap();
        data.remove_slot_file(&id("desk"), "playlist.json").unwrap();
        assert_eq!(
            data.read_slot_file(&id("desk"), "playlist.json").unwrap(),
            None
        );

        for name in ["", "..", "../devices.json", "a/b", "a\\b", ".hidden", "UP"] {
            assert!(
                data.write_slot_file(&id("desk"), name, b"x").is_err(),
                "{name}"
            );
            assert!(data.read_slot_file(&id("desk"), name).is_err(), "{name}");
        }
    }

    #[test]
    fn state_changes_are_whole() {
        let temp = tempfile::tempdir().unwrap();
        let data = DataDir::at(temp.path());
        let lamp = crate::ActionName::new("lamp").unwrap();
        let on = Some(crate::KeyState::new("on").unwrap());
        data.change_action_states(|states| states.set(&lamp, on.clone()))
            .unwrap();
        let refused: Result<()> = data.change_action_states(|states| {
            states.set(&lamp, None)?;
            Err(Error::NoDevices)
        });
        assert!(refused.is_err());
        assert_eq!(data.action_states().unwrap().of(&lamp).state(), on);

        assert!(data.mend_action_states().unwrap().is_none());
        fs::write(temp.path().join("action-states.json"), "{").unwrap();
        assert!(data.action_states().is_err());
        assert!(data.mend_action_states().unwrap().is_some());
        assert_eq!(data.action_states().unwrap(), ActionStates::default());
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

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{Action, ActionName};
use crate::atomic::{self, Access};
use crate::{Error, Result, store};

const VERSION: u32 = 1;

/// The actions the operator added, in that order.
#[derive(Debug, Clone, Default)]
pub struct ActionRegistry {
    actions: Vec<Action>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ActionsFile {
    version: u32,
    actions: Vec<Action>,
}

impl ActionRegistry {
    /// Reads the actions file. A missing file is an empty registry.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] when the file cannot be read, and [`Error::Parse`] when
    /// it is damaged, names an action twice, or is from a newer inkslate.
    pub fn load(path: &Path) -> Result<Self> {
        let Some(bytes) = store::read(path)? else {
            return Ok(Self::default());
        };
        // The parser's own message can quote the file, and so a command.
        let file: ActionsFile = serde_json::from_slice(&bytes).map_err(|e| {
            let place = format!("damaged at line {}, column {}", e.line(), e.column());
            Error::parse(path.display(), place)
        })?;
        if file.version != VERSION {
            return Err(Error::parse(
                path.display(),
                format!("it has version {}, not {VERSION}", file.version),
            ));
        }
        let mut registry = Self::default();
        for action in file.actions {
            registry
                .add(action)
                .map_err(|e| Error::parse(path.display(), e))?;
        }
        Ok(registry)
    }

    /// Writes the actions file, readable by its owner only where the platform
    /// has file modes.
    ///
    /// # Errors
    ///
    /// [`Error::Io`] when the file cannot be written.
    pub fn save(&self, path: &Path) -> Result<()> {
        let file = ActionsFile {
            version: VERSION,
            actions: self.actions.clone(),
        };
        let mut text =
            serde_json::to_string_pretty(&file).map_err(|e| Error::parse(path.display(), e))?;
        text.push('\n');
        atomic::write(path, text.as_bytes(), Access::OwnerOnly)
    }

    /// Adds an action.
    ///
    /// # Errors
    ///
    /// [`Error::DuplicateAction`] when its name is taken.
    pub fn add(&mut self, action: Action) -> Result<()> {
        if self.find(&action.name).is_some() {
            return Err(Error::DuplicateAction(action.name));
        }
        self.actions.push(action);
        Ok(())
    }

    /// Removes an action.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownAction`].
    pub fn remove(&mut self, name: &ActionName) -> Result<()> {
        let before = self.actions.len();
        self.actions.retain(|action| &action.name != name);
        if self.actions.len() == before {
            return Err(Error::UnknownAction(name.clone()));
        }
        Ok(())
    }

    /// The action of this name.
    #[must_use]
    pub fn find(&self, name: &ActionName) -> Option<&Action> {
        self.actions.iter().find(|action| &action.name == name)
    }

    /// The action of this name, for a caller that needs it.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownAction`].
    pub fn get(&self, name: &ActionName) -> Result<&Action> {
        self.find(name)
            .ok_or_else(|| Error::UnknownAction(name.clone()))
    }

    /// The actions in the order they were added.
    pub fn iter(&self) -> impl Iterator<Item = &Action> {
        self.actions.iter()
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::{ActionCommand, ActionLabel, Taps};

    fn action(name: &str) -> Action {
        let words = ["lampctl", "--key", "hunter2"].map(str::to_owned);
        Action {
            name: ActionName::new(name).unwrap(),
            label: ActionLabel::new("Desk Lamp").unwrap(),
            taps: Taps::One,
            command: Some(ActionCommand::new(words.into()).unwrap()),
        }
    }

    #[test]
    fn save_then_load() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("actions.json");
        assert_eq!(ActionRegistry::load(&path).unwrap().iter().count(), 0);

        let mut registry = ActionRegistry::default();
        registry.add(action("lamp")).unwrap();
        let bare = Action {
            taps: Taps::Two,
            command: None,
            ..action("note")
        };
        registry.add(bare.clone()).unwrap();
        registry.save(&path).unwrap();
        let read = ActionRegistry::load(&path).unwrap();
        assert!(read.iter().eq([&action("lamp"), &bare]));
    }

    #[cfg(unix)]
    #[test]
    fn owner_only_file() {
        use std::os::unix::fs::PermissionsExt;
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("actions.json");
        fs::write(&path, "{}").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        ActionRegistry::default().save(&path).unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn names_are_unique() {
        let mut registry = ActionRegistry::default();
        registry.add(action("lamp")).unwrap();
        let again = registry.add(action("lamp"));
        assert!(matches!(again, Err(Error::DuplicateAction(_))));
        let name = action("lamp").name;
        registry.remove(&name).unwrap();
        assert!(matches!(
            registry.remove(&name),
            Err(Error::UnknownAction(_))
        ));
    }

    #[test]
    fn commands_stay_hidden() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("actions.json");
        let mut registry = ActionRegistry::default();
        registry.add(action("lamp")).unwrap();
        let mut shown = vec![format!("{registry:?}")];
        registry.save(&path).unwrap();

        let good = fs::read_to_string(&path).unwrap();
        for (from, to) in [
            ("[\n        \"lampctl\"", "\"lampctl hunter2\", [\"x\""),
            ("\"lampctl\"", "\"\""),
            ("\"command\"", "\"hunter2\""),
            ("\"taps\": 1", "\"taps\": \"hunter2\""),
            ("\"version\": 1", "\"version\": 2"),
        ] {
            let bad = good.replace(from, to);
            fs::write(&path, &bad).unwrap();
            if let Err(e) = ActionRegistry::load(&path) {
                shown.push(format!("{e} {e:?}"));
            }
        }
        assert_eq!(shown.len(), 6);
        for text in shown {
            assert!(!text.contains("hunter2"), "{text}");
            assert!(!text.contains("lampctl"), "{text}");
        }
    }
}

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{ActionName, KeyState};
use crate::random::random_id;
use crate::{Error, Result};

/// One run of an action's command, told apart from every other.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RunId(String);

/// How a run ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ended {
    /// Without an error, and with the state its output named, if any. One
    /// that only the host sets counts as none.
    Well(Option<KeyState>),
    /// With an error, by the host at its time limit, or before it began.
    Badly,
}

/// What the host knows of one action.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ActionRecord {
    #[serde(skip_serializing_if = "Option::is_none")]
    state: Option<KeyState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pressed_at: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    run: Option<RunId>,
}

impl ActionRecord {
    /// What the action's key says.
    #[must_use]
    pub fn state(&self) -> Option<KeyState> {
        match self.run {
            Some(_) => Some(KeyState::reserved(KeyState::RUNNING)),
            None => self.state.clone(),
        }
    }

    /// When a press was last taken, in Unix seconds.
    #[must_use]
    pub fn pressed_at(&self) -> Option<u64> {
        self.pressed_at
    }
}

/// What the host knows of its actions, one record each, whichever readers
/// show them. It holds no command.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ActionStates(BTreeMap<ActionName, ActionRecord>);

impl ActionStates {
    /// An action's record. An action nothing is known of has an empty one.
    #[must_use]
    pub fn of(&self, name: &ActionName) -> ActionRecord {
        self.0.get(name).cloned().unwrap_or_default()
    }

    /// Whether the action's command runs now.
    #[must_use]
    pub fn is_running(&self, name: &ActionName) -> bool {
        self.0.get(name).is_some_and(|record| record.run.is_some())
    }

    /// Sets what an action's key says, or that it says nothing.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidAction`] while its command runs, and for a state that
    /// says how a run went.
    pub fn set(&mut self, name: &ActionName, state: Option<KeyState>) -> Result<()> {
        if let Some(state) = state.as_ref().filter(|state| state.is_reserved()) {
            return Err(Error::InvalidAction(format!(
                "{state} is a state only a command's run sets"
            )));
        }
        if self.is_running(name) {
            return Err(Error::InvalidAction(format!(
                "{name} is running, and its state is set when it ends"
            )));
        }
        self.0.entry(name.clone()).or_default().state = state;
        Ok(())
    }

    /// Records a press that runs nothing.
    pub fn press(&mut self, name: &ActionName, now: u64) {
        self.0.entry(name.clone()).or_default().pressed_at = Some(now);
    }

    /// Records a press, and that its command runs.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidAction`] when it runs already, and [`Error::Random`]
    /// when the operating system cannot supply randomness.
    pub fn start(&mut self, name: &ActionName, now: u64) -> Result<RunId> {
        if self.is_running(name) {
            return Err(Error::InvalidAction(format!("{name} is running")));
        }
        let run = RunId(random_id()?);
        self.press(name, now);
        self.0.entry(name.clone()).or_default().run = Some(run.clone());
        Ok(run)
    }

    /// Records how a run ended. Nothing changes when it is not the action's
    /// run any more: the action was removed, or the host was started again.
    pub fn finish(&mut self, name: &ActionName, run: &RunId, ended: Ended) {
        let Some(record) = self
            .0
            .get_mut(name)
            .filter(|record| record.run.as_ref() == Some(run))
        else {
            return;
        };
        record.run = None;
        match ended {
            Ended::Well(Some(state)) if !state.is_reserved() => record.state = Some(state),
            // The command named no state it may set. The one from before stays,
            // but not one that says an earlier run went badly.
            Ended::Well(_) => {
                record.state = record.state.take().filter(|state| !state.is_reserved());
            }
            Ended::Badly => record.state = Some(KeyState::reserved(KeyState::FAILED)),
        }
    }

    /// Marks every run as one nobody waits for, and names their actions.
    pub fn abandon(&mut self) -> Vec<ActionName> {
        let mut names = Vec::new();
        for (name, record) in &mut self.0 {
            if record.run.take().is_some() {
                record.state = Some(KeyState::reserved(KeyState::UNKNOWN));
                names.push(name.clone());
            }
        }
        names
    }

    /// Forgets an action.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidAction`] while its command runs: a second one could be
    /// started under the same name.
    pub fn remove(&mut self, name: &ActionName) -> Result<()> {
        if self.is_running(name) {
            return Err(Error::InvalidAction(format!(
                "{name} is running; try again when it has ended, \
                 or start inkslate serve once if no host is running"
            )));
        }
        self.0.remove(name);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(text: &str) -> ActionName {
        ActionName::new(text).unwrap()
    }

    fn state(text: &str) -> Option<KeyState> {
        Some(KeyState::new(text).unwrap())
    }

    fn shown(states: &ActionStates) -> Option<String> {
        states.of(&name("lamp")).state().map(String::from)
    }

    #[test]
    fn run_sets_the_state() {
        let mut states = ActionStates::default();
        for (ended, says) in [
            (Ended::Well(state("on")), Some("ON")),
            (Ended::Well(None), Some("ON")),
            (Ended::Badly, Some("FAILED")),
            (Ended::Well(None), None),
        ] {
            let run = states.start(&name("lamp"), 7).unwrap();
            assert_eq!(shown(&states).as_deref(), Some("RUNNING"));
            states.finish(&name("lamp"), &run, ended);
            assert_eq!(shown(&states).as_deref(), says);
        }
        assert_eq!(states.of(&name("lamp")).pressed_at(), Some(7));
    }

    #[test]
    fn printed_reserved_state_ignored() {
        let mut states = ActionStates::default();
        states.set(&name("lamp"), state("on")).unwrap();
        for text in ["running", "failed", "unknown"] {
            let run = states.start(&name("lamp"), 1).unwrap();
            states.finish(&name("lamp"), &run, Ended::Well(state(text)));
            assert_eq!(shown(&states).as_deref(), Some("ON"), "{text}");
        }
    }

    #[test]
    fn one_run_at_a_time() {
        let mut states = ActionStates::default();
        states.start(&name("lamp"), 1).unwrap();
        assert!(states.start(&name("lamp"), 2).is_err());
        assert!(states.set(&name("lamp"), state("on")).is_err());
        assert!(states.set(&name("lamp"), None).is_err());
        assert!(states.is_running(&name("lamp")));
    }

    #[test]
    fn reserved_states_refused() {
        let mut states = ActionStates::default();
        for text in ["running", "FAILED", "unknown"] {
            assert!(states.set(&name("lamp"), state(text)).is_err());
        }
        states.set(&name("lamp"), state("pass")).unwrap();
        assert_eq!(shown(&states).as_deref(), Some("PASS"));
        states.set(&name("lamp"), None).unwrap();
        assert_eq!(shown(&states), None);
    }

    #[test]
    fn abandoned_run_stays_unknown() {
        let mut states = ActionStates::default();
        let run = states.start(&name("lamp"), 1).unwrap();
        states.press(&name("note"), 1);
        assert_eq!(states.abandon(), [name("lamp")]);
        states.finish(&name("lamp"), &run, Ended::Well(state("on")));
        assert_eq!(shown(&states).as_deref(), Some("UNKNOWN"));
        assert!(states.abandon().is_empty());
    }

    #[test]
    fn removed_action_stays_gone() {
        let mut states = ActionStates::default();
        let run = states.start(&name("lamp"), 1).unwrap();
        assert!(states.remove(&name("lamp")).is_err());
        states.abandon();
        states.remove(&name("lamp")).unwrap();
        states.finish(&name("lamp"), &run, Ended::Badly);
        assert_eq!(states, ActionStates::default());
    }
}

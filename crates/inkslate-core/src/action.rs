mod registry;
mod states;

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

pub use registry::ActionRegistry;
pub use states::{ActionRecord, ActionStates, Ended, RunId};

/// The operator's name for an action: 1 to 24 lowercase letters, digits, and
/// hyphens.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ActionName(String);

impl ActionName {
    /// The most characters a name holds.
    pub const MAX_CHARS: usize = 24;

    /// Checks `text` and wraps it.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidAction`] when it is empty, too long, or holds another
    /// kind of character.
    pub fn new(text: impl Into<String>) -> Result<Self> {
        let text = text.into();
        let plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
        if (1..=Self::MAX_CHARS).contains(&text.len()) && text.bytes().all(plain) {
            Ok(Self(text))
        } else {
            Err(Error::InvalidAction(format!(
                "a name is 1 to {} lowercase letters, digits, and hyphens, got {text:?}",
                Self::MAX_CHARS
            )))
        }
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ActionName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for ActionName {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        Self::new(text)
    }
}

impl TryFrom<String> for ActionName {
    type Error = Error;

    fn try_from(text: String) -> Result<Self> {
        Self::new(text)
    }
}

impl From<ActionName> for String {
    fn from(name: ActionName) -> Self {
        name.0
    }
}

/// What a key says: 1 to 16 characters on one line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ActionLabel(String);

impl ActionLabel {
    /// The most characters a label holds.
    pub const MAX_CHARS: usize = 16;

    /// Checks `text` and trims it.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidAction`] when it is empty, too long, or holds a line
    /// break or another control character.
    pub fn new(text: &str) -> Result<Self> {
        let text = text.trim();
        let fits = (1..=Self::MAX_CHARS).contains(&text.chars().count());
        if fits && !text.chars().any(char::is_control) {
            Ok(Self(text.to_owned()))
        } else {
            Err(Error::InvalidAction(format!(
                "a label is 1 to {} characters on one line, got {text:?}",
                Self::MAX_CHARS
            )))
        }
    }

    /// The label as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ActionLabel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for ActionLabel {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        Self::new(text)
    }
}

impl TryFrom<String> for ActionLabel {
    type Error = Error;

    fn try_from(text: String) -> Result<Self> {
        Self::new(&text)
    }
}

impl From<ActionLabel> for String {
    fn from(label: ActionLabel) -> Self {
        label.0
    }
}

/// How many taps send a key's press.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub enum Taps {
    /// The first tap sends it.
    One,
    /// The first tap arms the key, and a second one sends it.
    #[default]
    Two,
}

impl Taps {
    /// The number of taps.
    #[must_use]
    pub fn count(self) -> u8 {
        match self {
            Self::One => 1,
            Self::Two => 2,
        }
    }
}

impl TryFrom<u8> for Taps {
    type Error = Error;

    fn try_from(count: u8) -> Result<Self> {
        match count {
            1 => Ok(Self::One),
            2 => Ok(Self::Two),
            _ => Err(Error::InvalidAction("a key takes 1 or 2 taps".to_owned())),
        }
    }
}

impl From<Taps> for u8 {
    fn from(taps: Taps) -> Self {
        taps.count()
    }
}

/// A program and its arguments, as the operator typed them.
///
/// It can hold a password or a key, so `Debug` shows nothing of it, and
/// neither does an error.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<String>", into = "Vec<String>")]
pub struct ActionCommand {
    program: String,
    arguments: Vec<String>,
}

impl ActionCommand {
    /// A command from its program, followed by its arguments.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidAction`] when no program is named, or a part holds a
    /// NUL, which no program can be given.
    pub fn new(words: Vec<String>) -> Result<Self> {
        if words.iter().any(|word| word.contains('\0')) {
            return Err(Error::InvalidAction("a command holds a NUL".to_owned()));
        }
        let mut words = words.into_iter();
        match words.next().filter(|program| !program.is_empty()) {
            Some(program) => Ok(Self {
                program,
                arguments: words.collect(),
            }),
            None => Err(Error::InvalidAction(
                "a command names no program".to_owned(),
            )),
        }
    }

    /// The program.
    #[must_use]
    pub fn program(&self) -> &str {
        &self.program
    }

    /// The program's arguments.
    #[must_use]
    pub fn arguments(&self) -> &[String] {
        &self.arguments
    }
}

impl fmt::Debug for ActionCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ActionCommand(..)")
    }
}

impl TryFrom<Vec<String>> for ActionCommand {
    type Error = Error;

    fn try_from(words: Vec<String>) -> Result<Self> {
        Self::new(words)
    }
}

impl From<ActionCommand> for Vec<String> {
    fn from(command: ActionCommand) -> Self {
        let mut words = vec![command.program];
        words.extend(command.arguments);
        words
    }
}

/// Something a key can do on the host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Action {
    /// What a press and a macropad call it.
    pub name: ActionName,
    /// What its key says.
    pub label: ActionLabel,
    /// How many taps send its press.
    pub taps: Taps,
    /// What a press runs. A press is only recorded when there is none.
    pub command: Option<ActionCommand>,
}

/// What a key says of its action: 1 to 8 capital letters or digits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct KeyState(String);

impl KeyState {
    /// The most characters a state holds.
    pub const MAX_CHARS: usize = 8;

    const ON: &str = "ON";
    const RUNNING: &str = "RUNNING";
    const FAILED: &str = "FAILED";
    const UNKNOWN: &str = "UNKNOWN";

    /// Checks `text` and puts it in capitals.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidAction`] when it is empty, too long, or holds another
    /// kind of character.
    pub fn new(text: &str) -> Result<Self> {
        let fits = (1..=Self::MAX_CHARS).contains(&text.len());
        if fits && text.bytes().all(|b| b.is_ascii_alphanumeric()) {
            Ok(Self(text.to_ascii_uppercase()))
        } else {
            Err(Error::InvalidAction(format!(
                "a state is 1 to {} letters or digits",
                Self::MAX_CHARS
            )))
        }
    }

    /// The state as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether the key is solid.
    #[must_use]
    pub fn is_on(&self) -> bool {
        self.0 == Self::ON
    }

    /// Whether the state says how a run went, which only the host may say.
    fn is_reserved(&self) -> bool {
        [Self::RUNNING, Self::FAILED, Self::UNKNOWN].contains(&self.as_str())
    }

    fn reserved(text: &str) -> Self {
        Self(text.to_owned())
    }
}

impl fmt::Display for KeyState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for KeyState {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        Self::new(text)
    }
}

impl TryFrom<String> for KeyState {
    type Error = Error;

    fn try_from(text: String) -> Result<Self> {
        Self::new(&text)
    }
}

impl From<KeyState> for String {
    fn from(state: KeyState) -> Self {
        state.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_rule() {
        for text in ["a", "desk-lamp", "7", "-", &"a".repeat(24)] {
            assert!(ActionName::new(text).is_ok(), "{text}");
        }
        for text in ["", "Lamp", "a b", "a_b", "é", "a\n", &"a".repeat(25)] {
            assert!(ActionName::new(text).is_err(), "{text}");
        }
    }

    #[test]
    fn label_rule() {
        assert_eq!(
            ActionLabel::new(" Desk Lamp ").unwrap().as_str(),
            "Desk Lamp"
        );
        assert!(ActionLabel::new(&"é".repeat(16)).is_ok());
        for text in ["", "  ", "one\ntwo", &"a".repeat(17)] {
            assert!(ActionLabel::new(text).is_err(), "{text}");
        }
    }

    #[test]
    fn state_rule() {
        assert_eq!(KeyState::new("pass").unwrap().as_str(), "PASS");
        assert!(KeyState::new("on").unwrap().is_on());
        for text in ["", "-", "TOO LONG", "123456789", "é", "ON\n"] {
            assert!(KeyState::new(text).is_err(), "{text}");
        }
    }

    #[test]
    fn command_rule() {
        let words = |words: &[&str]| words.iter().map(|&word| word.to_owned()).collect();
        let command = ActionCommand::new(words(&["curl", "-s", ""])).unwrap();
        assert_eq!(command.program(), "curl");
        assert_eq!(command.arguments(), ["-s", ""]);
        for bad in [&[][..], &["", "x"], &["a", "b\0"]] {
            assert!(ActionCommand::new(words(bad)).is_err());
        }
    }

    #[test]
    fn taps_default_to_two() {
        assert_eq!(Taps::default().count(), 2);
        assert!(serde_json::from_str::<Taps>("3").is_err());
    }
}

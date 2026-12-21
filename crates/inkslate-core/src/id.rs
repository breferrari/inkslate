use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

const MAX_LEN: usize = 32;

/// True for up to 32 lowercase letters, digits and single interior hyphens.
pub(crate) fn is_slug(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= MAX_LEN
        && !text.starts_with('-')
        && !text.ends_with('-')
        && !text.contains("--")
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// The operator's name for one registered reader.
///
/// Always a slug, so it is safe to place in a URL or a file path.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct DeviceId(String);

impl DeviceId {
    /// Checks `text` and wraps it.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidId`] when `text` is not a slug.
    pub fn new(text: impl Into<String>) -> Result<Self> {
        let text = text.into();
        if is_slug(&text) {
            Ok(Self(text))
        } else {
            Err(Error::InvalidId(text))
        }
    }

    /// The id as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DeviceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for DeviceId {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        Self::new(text)
    }
}

impl TryFrom<String> for DeviceId {
    type Error = Error;

    fn try_from(text: String) -> Result<Self> {
        Self::new(text)
    }
}

impl From<DeviceId> for String {
    fn from(id: DeviceId) -> Self {
        id.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_accepted() {
        for text in ["desk", "desk-x4-pro", "a1", &"a".repeat(32)] {
            assert!(DeviceId::new(text).is_ok(), "{text}");
        }
    }

    #[test]
    fn unsafe_text_rejected() {
        let too_long = "a".repeat(33);
        for text in [
            "", "Desk", "desk_1", "-desk", "desk-", "a--b", "../x", "a/b", "a b", &too_long,
        ] {
            assert!(
                matches!(DeviceId::new(text), Err(Error::InvalidId(_))),
                "{text}"
            );
        }
    }

    #[test]
    fn json_validates() {
        assert!(serde_json::from_str::<DeviceId>("\"desk\"").is_ok());
        assert!(serde_json::from_str::<DeviceId>("\"../etc\"").is_err());
    }
}

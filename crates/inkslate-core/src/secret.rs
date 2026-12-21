use std::fmt;

use serde::{Deserialize, Serialize};

use crate::random::random;
use crate::{Error, Result, hex};

const RANDOM_BYTES: usize = 32;

/// The secret a reader and the host share to sign pages and presses.
///
/// It is 64 lowercase hex digits, and those 64 characters are the HMAC key as
/// written. `Debug` never shows the value.
#[derive(Clone, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ActionSecret(String);

impl ActionSecret {
    /// A fresh secret from 32 random bytes.
    ///
    /// # Errors
    ///
    /// [`Error::Random`] when the operating system cannot supply randomness.
    pub fn generate() -> Result<Self> {
        Ok(Self(hex(&random::<RANDOM_BYTES>()?)))
    }

    /// The secret itself, for the reader's settings file or the devices file.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// The key to sign with.
    #[must_use]
    pub fn key(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl fmt::Debug for ActionSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ActionSecret(..)")
    }
}

impl TryFrom<String> for ActionSecret {
    type Error = Error;

    fn try_from(text: String) -> Result<Self> {
        let digits = text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        if text.len() == RANDOM_BYTES * 2 && digits {
            Ok(Self(text))
        } else {
            Err(Error::InvalidSecret)
        }
    }
}

impl From<ActionSecret> for String {
    fn from(secret: ActionSecret) -> Self {
        secret.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_secrets_differ() {
        let first = ActionSecret::generate().unwrap();
        let second = ActionSecret::generate().unwrap();
        assert_eq!(first.expose().len(), 64);
        assert_eq!(first.key().len(), 64);
        assert_ne!(first.expose(), second.expose());
    }

    #[test]
    fn debug_hides_value() {
        let secret = ActionSecret::generate().unwrap();
        assert_eq!(format!("{secret:?}"), "ActionSecret(..)");
    }

    #[test]
    fn shape_is_checked() {
        let good = "0123456789abcdef".repeat(4);
        assert!(ActionSecret::try_from(good.clone()).is_ok());
        assert!(ActionSecret::try_from(good.to_uppercase()).is_err());
        assert!(ActionSecret::try_from(good[..62].to_owned()).is_err());
        assert!(ActionSecret::try_from(format!("{}zz", &good[..62])).is_err());
    }

    #[test]
    fn round_trips_json() {
        let secret = ActionSecret::generate().unwrap();
        let json = serde_json::to_string(&secret).unwrap();
        let back: ActionSecret = serde_json::from_str(&json).unwrap();
        assert_eq!(back.expose(), secret.expose());
    }
}

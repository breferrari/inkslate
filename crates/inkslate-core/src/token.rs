use std::fmt;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;

use crate::random::random;
use crate::{Error, Result};

const RANDOM_BYTES: usize = 32;
const MIN_LEN: usize = 32;

/// The secret a reader sends to pull its frame.
///
/// `Debug` never shows the value. Compare with [`PullToken::matches`], which
/// takes the same time whether or not the candidate is right.
#[derive(Clone, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct PullToken(String);

impl PullToken {
    /// A fresh token from 32 random bytes.
    ///
    /// # Errors
    ///
    /// [`Error::Random`] when the operating system cannot supply randomness.
    pub fn generate() -> Result<Self> {
        Ok(Self(URL_SAFE_NO_PAD.encode(random::<RANDOM_BYTES>()?)))
    }

    /// The secret itself, for writing to the reader's config or the devices file.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// True when `candidate` is this token, compared in constant time.
    #[must_use]
    pub fn matches(&self, candidate: &str) -> bool {
        self.0.as_bytes().ct_eq(candidate.as_bytes()).into()
    }
}

impl fmt::Debug for PullToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PullToken(..)")
    }
}

impl TryFrom<String> for PullToken {
    type Error = Error;

    fn try_from(text: String) -> Result<Self> {
        let url_safe = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
        if text.len() >= MIN_LEN && text.bytes().all(url_safe) {
            Ok(Self(text))
        } else {
            Err(Error::InvalidToken)
        }
    }
}

impl From<PullToken> for String {
    fn from(token: PullToken) -> Self {
        token.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_tokens_differ() {
        let first = PullToken::generate().unwrap();
        let second = PullToken::generate().unwrap();
        assert_eq!(first.expose().len(), 43);
        assert!(!first.matches(second.expose()));
    }

    #[test]
    fn matches_only_itself() {
        let token = PullToken::generate().unwrap();
        assert!(token.matches(token.expose()));
        assert!(!token.matches(""));
        assert!(!token.matches(&token.expose()[1..]));
        assert!(!token.matches(&format!("{}x", token.expose())));
    }

    #[test]
    fn debug_hides_value() {
        let token = PullToken::generate().unwrap();
        assert_eq!(format!("{token:?}"), "PullToken(..)");
    }

    #[test]
    fn weak_tokens_rejected() {
        for text in [
            "",
            "replace-me",
            &"a".repeat(31),
            &format!("{} ", "a".repeat(32)),
        ] {
            assert!(PullToken::try_from(text.to_owned()).is_err(), "{text:?}");
        }
        assert!(PullToken::try_from("a".repeat(32)).is_ok());
    }
}

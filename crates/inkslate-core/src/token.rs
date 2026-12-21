use std::fmt;

use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;

use crate::{Error, Result};

const RANDOM_BYTES: usize = 32;
const MIN_LEN: usize = 32;
const BASE64_URL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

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
        let mut bytes = [0u8; RANDOM_BYTES];
        getrandom::fill(&mut bytes).map_err(|e| Error::Random(e.to_string()))?;
        Ok(Self(base64_url(&bytes)))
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
        if text.len() >= MIN_LEN && text.bytes().all(|b| BASE64_URL.contains(&b)) {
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

/// Unpadded URL-safe base64.
fn base64_url(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let group = chunk
            .iter()
            .enumerate()
            .fold(0u32, |acc, (i, &b)| acc | u32::from(b) << (16 - 8 * i));
        for position in 0..=chunk.len() {
            let sextet = (group >> (18 - 6 * position)) & 0x3f;
            text.push(char::from(BASE64_URL[sextet as usize]));
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_vectors() {
        assert_eq!(base64_url(b""), "");
        assert_eq!(base64_url(b"f"), "Zg");
        assert_eq!(base64_url(b"fo"), "Zm8");
        assert_eq!(base64_url(b"foo"), "Zm9v");
        assert_eq!(base64_url(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64_url(&[0xfb, 0xff]), "-_8");
    }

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

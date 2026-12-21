use hmac::{Hmac, Mac};
use inkslate_core::ActionSecret;
use sha2::Sha256;

/// The digits of a tag or a press's signature: HMAC-SHA256 in lowercase hex.
pub(crate) const TAG_DIGITS: usize = 64;

/// The HMAC-SHA256 of `signed` under a reader's action secret, in lowercase
/// hex. `None` when the key cannot be used, so nothing is served as signed.
pub(crate) fn tag(secret: &ActionSecret, signed: &[u8]) -> Option<String> {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.key()).ok()?;
    mac.update(signed);
    Some(
        mac.finalize()
            .into_bytes()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect(),
    )
}

/// Whether `hex` is the tag of `signed`, compared in constant time.
pub(crate) fn verifies(secret: &ActionSecret, signed: &[u8], hex: &str) -> bool {
    let Some(claimed) = bytes_of(hex) else {
        return false;
    };
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret.key()) else {
        return false;
    };
    mac.update(signed);
    mac.verify_slice(&claimed).is_ok()
}

fn bytes_of(hex: &str) -> Option<[u8; TAG_DIGITS / 2]> {
    let digits = hex.as_bytes();
    if digits.len() != TAG_DIGITS {
        return None;
    }
    let value = |digit: u8| match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        _ => None,
    };
    let mut bytes = [0u8; TAG_DIGITS / 2];
    for (byte, pair) in bytes.iter_mut().zip(digits.chunks(2)) {
        *byte = value(pair[0])? << 4 | value(pair[1])?;
    }
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secret(text: &str) -> ActionSecret {
        ActionSecret::try_from(text.to_owned()).unwrap()
    }

    #[test]
    fn known_vector() {
        // The key is the 64 characters as written, not the bytes they spell.
        let secret = secret(&"0123456789abcdef".repeat(4));
        let tag = tag(&secret, b"inkslate 3\n").unwrap();
        assert_eq!(
            tag,
            "8b72e81380a2c72234a5f1455f10be3f646ad9181ce7bdc633d425c997d6da32"
        );
        assert!(verifies(&secret, b"inkslate 3\n", &tag));
    }

    #[test]
    fn wrong_text_or_key_fails() {
        let one = secret(&"0123456789abcdef".repeat(4));
        let other = secret(&"fedcba9876543210".repeat(4));
        let tag = tag(&one, b"press 1\n").unwrap();
        assert!(!verifies(&one, b"press 2\n", &tag));
        assert!(!verifies(&other, b"press 1\n", &tag));
    }

    #[test]
    fn malformed_tags_fail() {
        let secret = secret(&"0123456789abcdef".repeat(4));
        let good = tag(&secret, b"x").unwrap();
        assert!(!verifies(&secret, b"x", &good[..62]));
        assert!(!verifies(
            &secret,
            b"x",
            &good.to_uppercase().replace('0', "G")
        ));
        assert!(!verifies(&secret, b"x", ""));
    }
}

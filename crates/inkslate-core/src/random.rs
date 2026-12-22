use crate::{Error, Result, hex};

/// `N` random bytes from the operating system.
pub(crate) fn random<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0u8; N];
    getrandom::fill(&mut bytes).map_err(|e| Error::Random(e.to_string()))?;
    Ok(bytes)
}

/// A random identity of 16 lowercase hex digits.
///
/// # Errors
///
/// [`Error::Random`] when the operating system cannot supply randomness.
pub fn random_id() -> Result<String> {
    Ok(hex(&random::<8>()?))
}

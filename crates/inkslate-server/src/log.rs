use std::fmt::Display;
use std::io::{self, Write};

use crate::clock;

/// Writes one line of the log, after the time. A line that cannot be written
/// is dropped: the readers are served whether or not anything reads the log.
pub(crate) fn line(said: impl Display) {
    let _ = writeln!(io::stdout(), "{}  {said}", clock::log_time());
}

/// Writes an error to standard error, or drops it as [`line`] does.
pub(crate) fn error(said: impl Display) {
    let _ = writeln!(io::stderr(), "error: {said}");
}

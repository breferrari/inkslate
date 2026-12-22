use std::fmt;
use std::path::{Path, PathBuf};

use crate::{ActionName, DeviceId};

/// Result alias for every fallible operation in this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Everything that can go wrong loading or changing the device model.
#[derive(Debug)]
pub enum Error {
    /// A file or directory could not be read or written.
    Io {
        /// The path the operation was on.
        path: PathBuf,
        /// The underlying I/O failure.
        source: std::io::Error,
    },
    /// A JSON document does not match the expected shape.
    Parse {
        /// Where the document came from.
        origin: String,
        /// The parser's message.
        reason: String,
    },
    /// The devices file was written by a newer inkslate.
    UnsupportedVersion(u32),
    /// A profile is internally inconsistent.
    InvalidProfile {
        /// The profile's id.
        id: String,
        /// What is wrong with it.
        reason: String,
    },
    /// No profile has this id.
    UnknownProfile(String),
    /// An id is not a lowercase slug.
    InvalidId(String),
    /// A pull token is too short or has characters outside the URL-safe set.
    InvalidToken,
    /// An action secret is not 64 lowercase hex digits.
    InvalidSecret,
    /// An approval breaks a limit, or is not in a state that allows the change.
    InvalidApproval(String),
    /// An action, or a state set for one, breaks a rule.
    InvalidAction(String),
    /// No action has this name.
    UnknownAction(ActionName),
    /// An action with this name is already there.
    DuplicateAction(ActionName),
    /// A device does not fit its profile, or the registry breaks a rule.
    InvalidDevice {
        /// The device's id.
        id: DeviceId,
        /// What is wrong with it.
        reason: String,
    },
    /// No registered device has this id.
    UnknownDevice(DeviceId),
    /// A device with this id is already registered.
    DuplicateDevice(DeviceId),
    /// No device is registered, so there is no primary to default to.
    NoDevices,
    /// The primary device cannot be removed while other devices remain.
    PrimaryInUse(DeviceId),
    /// No data directory could be worked out from the environment.
    NoDataDir,
    /// The operating system could not supply random bytes.
    Random(String),
}

impl Error {
    pub(crate) fn io(path: impl AsRef<Path>, source: std::io::Error) -> Self {
        Self::Io {
            path: path.as_ref().to_path_buf(),
            source,
        }
    }

    pub(crate) fn parse(origin: impl fmt::Display, reason: impl fmt::Display) -> Self {
        Self::Parse {
            origin: origin.to_string(),
            reason: reason.to_string(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Parse { origin, reason } => write!(f, "cannot parse {origin}: {reason}"),
            Self::UnsupportedVersion(version) => {
                write!(
                    f,
                    "devices file has version {version}, which this build cannot read"
                )
            }
            Self::InvalidProfile { id, reason } => write!(f, "profile {id:?} is invalid: {reason}"),
            Self::UnknownProfile(id) => write!(f, "unknown profile {id:?}"),
            Self::InvalidId(id) => write!(
                f,
                "{id:?} is not a valid id; use up to 32 lowercase letters, digits and single hyphens"
            ),
            Self::InvalidToken => write!(f, "pull token is too short or has invalid characters"),
            Self::InvalidSecret => write!(f, "action secret is not 64 lowercase hex digits"),
            Self::InvalidApproval(reason) => write!(f, "approval refused: {reason}"),
            Self::InvalidAction(reason) => write!(f, "action refused: {reason}"),
            Self::UnknownAction(name) => write!(f, "no action is named {name}"),
            Self::DuplicateAction(name) => write!(f, "an action is already named {name}"),
            Self::InvalidDevice { id, reason } => write!(f, "device {id} is invalid: {reason}"),
            Self::UnknownDevice(id) => write!(f, "unknown device {id}"),
            Self::DuplicateDevice(id) => write!(f, "device {id} is already registered"),
            Self::NoDevices => write!(f, "no device is registered"),
            Self::PrimaryInUse(id) => write!(
                f,
                "device {id} is the primary; make another device primary before removing it"
            ),
            Self::NoDataDir => write!(
                f,
                "cannot find a data directory; set INKSLATE_DATA_DIR to choose one"
            ),
            Self::Random(reason) => write!(f, "cannot generate a token: {reason}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

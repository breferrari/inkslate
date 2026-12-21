use std::fmt;

use inkslate_core::Size;

use crate::BmpError;

/// Result alias for every fallible operation in this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Everything that can go wrong producing a frame.
#[derive(Debug)]
pub enum Error {
    /// A bundled font could not be parsed.
    Font(&'static str),
    /// A canvas was composed at a size other than the target's layout size.
    CanvasSize {
        /// The layout size the target needs.
        expected: Size,
        /// The size of the canvas given.
        actual: Size,
    },
    /// An image's pixel buffer does not match the area it is drawn into.
    ImageSize {
        /// Pixels the area holds.
        expected: usize,
        /// Pixels supplied.
        actual: usize,
    },
    /// Image bytes could not be decoded.
    Decode(String),
    /// Content breaks a limit of its layout.
    Payload(String),
    /// The frame could not be encoded.
    Encode(BmpError),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Font(reason) => write!(f, "cannot load a bundled font: {reason}"),
            Self::CanvasSize { expected, actual } => {
                write!(f, "canvas is {actual}, but the device needs {expected}")
            }
            Self::ImageSize { expected, actual } => {
                write!(
                    f,
                    "image has {actual} pixels, but its area holds {expected}"
                )
            }
            Self::Decode(reason) => write!(f, "cannot read the image: {reason}"),
            Self::Payload(reason) => write!(f, "invalid payload: {reason}"),
            Self::Encode(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Encode(e) => Some(e),
            _ => None,
        }
    }
}

impl From<BmpError> for Error {
    fn from(e: BmpError) -> Self {
        Self::Encode(e)
    }
}

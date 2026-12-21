use std::fmt;

pub(crate) type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub(crate) enum Error {
    Core(inkslate_core::Error),
    Server(inkslate_server::Error),
    Output(std::io::Error),
    Payload { path: String, reason: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Core(e) => e.fmt(f),
            Self::Server(e) => e.fmt(f),
            Self::Output(e) => write!(f, "cannot write output: {e}"),
            Self::Payload { path, reason } => write!(f, "cannot use payload {path}: {reason}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<inkslate_core::Error> for Error {
    fn from(e: inkslate_core::Error) -> Self {
        Self::Core(e)
    }
}

impl From<inkslate_server::Error> for Error {
    fn from(e: inkslate_server::Error) -> Self {
        Self::Server(e)
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Output(e)
    }
}

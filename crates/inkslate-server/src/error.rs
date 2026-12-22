use std::fmt;
use std::net::SocketAddr;
use std::path::PathBuf;

use inkslate_core::DeviceId;

/// Result alias for every fallible operation in this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Everything that can go wrong running the dock or its listeners.
#[derive(Debug)]
pub enum Error {
    /// The device model or the data directory failed.
    Core(inkslate_core::Error),
    /// A frame could not be rendered.
    Render(inkslate_render::Error),
    /// A caller's image could not be found, read, or accepted.
    Image(String),
    /// A playlist request is invalid, or there is no playlist to act on.
    Playlist(String),
    /// A deck or one of its pages is invalid.
    Deck(String),
    /// A macropad is invalid, or the reader cannot have one.
    Macropad(String),
    /// A reader's registration changed while its frame was being rendered.
    DeviceChanged(DeviceId),
    /// An approval cannot be asked, read, or withdrawn.
    Approval(String),
    /// Another host serves this data directory.
    HostRunning(PathBuf),
    /// A listener could not take its address.
    Bind {
        /// The address asked for.
        address: SocketAddr,
        /// The underlying I/O failure.
        source: std::io::Error,
    },
    /// A listener stopped with an I/O failure, or its runtime could not start.
    Serve(std::io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Core(e) => e.fmt(f),
            Self::Render(e) => e.fmt(f),
            Self::Image(reason) => write!(f, "cannot use the image: {reason}"),
            Self::Playlist(reason) => write!(f, "playlist: {reason}"),
            Self::Deck(reason) => write!(f, "deck: {reason}"),
            Self::Macropad(reason) => write!(f, "macropad: {reason}"),
            Self::Approval(reason) => write!(f, "approval: {reason}"),
            Self::DeviceChanged(id) => write!(
                f,
                "device {id} was changed while its frame was rendered; try again"
            ),
            Self::HostRunning(root) => write!(
                f,
                "another inkslate serve already uses {}; stop it first, \
                 or set INKSLATE_DATA_DIR to another folder",
                root.display()
            ),
            Self::Bind { address, source } => write!(f, "cannot listen on {address}: {source}"),
            Self::Serve(e) => write!(f, "the listener stopped: {e}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Core(e) => Some(e),
            Self::Render(e) => Some(e),
            Self::Image(_)
            | Self::Playlist(_)
            | Self::Deck(_)
            | Self::Macropad(_)
            | Self::Approval(_)
            | Self::HostRunning(_)
            | Self::DeviceChanged(_) => None,
            Self::Bind { source, .. } | Self::Serve(source) => Some(source),
        }
    }
}

impl From<inkslate_core::Error> for Error {
    fn from(e: inkslate_core::Error) -> Self {
        Self::Core(e)
    }
}

impl From<inkslate_render::Error> for Error {
    fn from(e: inkslate_render::Error) -> Self {
        Self::Render(e)
    }
}

//! The dock's operations and its network listeners.
//!
//! [`Dock`] is what the CLI and the listeners both call: set a layout or an
//! image, list devices, hand a reader its frame. [`serve_frames`] runs the public pull
//! listener, which serves one route behind a bearer token on localhost.

mod clock;
mod dock;
mod error;
mod media;
mod pull;

pub use dock::{
    Dock, EntryRequest, ImageRequest, MAX_ENTRIES, MIN_INTERVAL_SECONDS, Playlist, PlaylistRequest,
    Status, Tick,
};
pub use error::{Error, Result};
pub use media::{ImageSource, MAX_IMAGE_BYTES};
pub use pull::{PullConfig, pull_router, serve_frames};

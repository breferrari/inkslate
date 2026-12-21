//! The dock's operations and its network listeners.
//!
//! [`Dock`] is what the CLI and the listeners both call: set a layout or an
//! image, manage a playlist, hand a reader its frame. [`serve`] runs the
//! listeners on localhost: the public frame pull, which serves one route
//! behind a bearer token, and optionally the MCP endpoint for the tailnet.

mod clock;
mod dock;
mod error;
mod limit;
mod listen;
mod mcp;
mod media;
mod pull;

pub use dock::{
    Dock, EntryRequest, ImageRequest, MAX_ENTRIES, MIN_INTERVAL_SECONDS, Playlist, PlaylistRequest,
    Status, Tick,
};
pub use error::{Error, Result};
pub use listen::{ServeConfig, serve};
pub use mcp::{McpConfig, mcp_router};
pub use media::{ImageSource, MAX_IMAGE_BYTES};
pub use pull::{PullConfig, pull_router};

//! The dock's operations and its network listeners.
//!
//! [`Dock`] is what the CLI and the listeners both call: set a layout or an
//! image, manage a playlist or a deck, ask for an approval, hand a reader its frame.
//! [`serve`] runs the listeners on localhost: the public pull listener, which
//! serves a frame, a screen description, and one action route behind a bearer
//! token, and optionally the MCP endpoint for the tailnet.

mod clock;
mod dock;
mod error;
mod limit;
mod listen;
mod log;
mod mcp;
mod media;
mod pull;
mod sign;

pub use dock::{
    Deck, DeckPage, DeckRequest, Dock, EntryRequest, ImageRequest, MAX_DECK_PAGES, MAX_ENTRIES,
    MIN_INTERVAL_SECONDS, Outcome, PageName, Playlist, PlaylistRequest, Status, Tick,
};
pub use error::{Error, Result};
pub use listen::{ServeConfig, serve};
pub use mcp::{McpConfig, mcp_router};
pub use media::{ImageSource, MAX_IMAGE_BYTES};
pub use pull::{PullConfig, pull_router};

//! Rendering for inkslate: layouts drawn at a reader's size, reduced to four
//! gray levels, and encoded as the 2-bit BMP the reader pulls.
//!
//! A [`Renderer`] composes [`Content`] on a [`Canvas`]. Interface elements are
//! drawn in the four native levels and snap to them exactly; only image areas
//! are dithered. A [`Target`] carries what one reader needs: its layout size,
//! its sleep-screen size, the rotation between them, and its panel's grays.

mod bmp;
mod canvas;
mod cover;
mod describe;
mod error;
mod font;
mod frame;
mod layout;
mod picture;
mod quantize;

pub use bmp::{
    BmpError, MAX_FRAME_BYTES, MONO_PALETTE, NATIVE_PALETTE, encode_1bit, encode_2bit, encoded_len,
    encoded_len_1bit,
};
pub use canvas::{Canvas, Rect, Tone};
pub use cover::Cover;
pub use describe::{
    ACTION_APPROVE, ACTION_REJECT, Component, DESCRIPTION_VERSION, Description, Key,
    MAX_DESCRIPTION_BYTES, PageMark, PillKind, TextRole, first_of_deck, is_current, with_keys,
};
pub use error::{Error, Result};
pub use font::{Align, Fonts, TextStyle, Weight};
pub use frame::{Frame, Rotation, Target};
pub use layout::{
    AgentFeedPayload, CommandPayload, Content, Feed, FeedItem, FocusPayload, ImageContent, Layout,
    MAX_FEEDS, MAX_ITEMS, MAX_MEDIA_KEYS, MAX_SESSIONS, MediaPayload, Presentation, Renderer,
    Sessions, UpNext,
};
pub use picture::{Fit, MAX_PICTURE_SIDE, Picture};
pub use quantize::{Dither, Mode, Output};

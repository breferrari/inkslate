use inkslate_core::ActionName;
use serde::{Deserialize, Serialize};

use super::painter::Painter;
use super::parts::Face;
use crate::Picture;

/// The most keys a Now Playing page holds.
pub const MAX_MEDIA_KEYS: usize = 3;

/// Content of the Now Playing layout: the last played track.
///
/// A sleep snapshot cannot show playback moving, so the progress fields are
/// accepted and not drawn. The artwork fields say where the host finds the
/// image; the renderer draws the decoded [`crate::Content::artwork`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MediaPayload {
    /// The track title.
    pub title: String,
    /// The artist.
    #[serde(default)]
    pub artist: String,
    /// The album.
    #[serde(default)]
    pub album: String,
    /// Where it played, such as `Apple Music`.
    #[serde(default)]
    pub source: String,
    /// Album artwork as base64.
    #[serde(default)]
    pub artwork_base64: Option<String>,
    /// Album artwork as a path inside the host's media directory.
    #[serde(default)]
    pub artwork_path: Option<String>,
    /// Seconds played.
    #[serde(default)]
    pub progress_sec: Option<u32>,
    /// Track length in seconds.
    #[serde(default)]
    pub duration_sec: Option<u32>,
    /// Whether the track was playing when the payload was sent.
    #[serde(default)]
    pub is_playing: Option<bool>,
    /// The actions of the page's keys in the reader's app, by name, in order:
    /// at most [`MAX_MEDIA_KEYS`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<ActionName>,
}

pub(super) fn draw(
    painter: &mut Painter<'_>,
    payload: &MediaPayload,
    artwork: Option<&Picture>,
    stamp: Option<&str>,
) {
    let top = painter.band("LAST PLAYED", stamp);
    let mut column = match artwork {
        Some(picture) if painter.is_landscape() => {
            let (mut left, right) = painter.halves(top);
            painter.square_picture(&mut left, picture, 0);
            right
        }
        Some(picture) => {
            let mut column = painter.page(top);
            let words = painter.px(190.0);
            painter.square_picture(&mut column, picture, words);
            column
        }
        None => painter.page(top),
    };
    painter.says(&mut column, &payload.source, Face::Small, 1);
    painter.says(&mut column, &payload.title, Face::Bold, 2);
    painter.says(&mut column, &payload.artist, Face::Body, 1);
    painter.says(&mut column, &payload.album, Face::Small, 1);
}

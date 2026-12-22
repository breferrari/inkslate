mod agent_feed;
mod chart;
mod command;
mod focus;
mod image;
mod media;
mod painter;
mod parts;
mod placeholder;
mod waiting;

use inkslate_core::{Approval, Size};
use serde::{Deserialize, Serialize};

use crate::{Canvas, Fonts, Frame, Output, Picture, Result, Target};
use painter::Painter;

pub use agent_feed::{AgentFeedPayload, FeedItem, MAX_ITEMS};
pub use command::{CommandPayload, Feed, MAX_FEEDS, UpNext};
pub(crate) use focus::clock_time;
pub use focus::{FocusPayload, MAX_SESSIONS, Sessions};
pub use image::{ImageContent, Presentation};
pub use media::{MAX_MEDIA_KEYS, MediaPayload};

/// A layout and the content it shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "layout",
    content = "payload",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Layout {
    /// The operator's glance screen.
    Command(CommandPayload),
    /// One deep-work target.
    Focus(FocusPayload),
    /// The latest messages from agents.
    AgentFeed(AgentFeedPayload),
    /// The last played track.
    Media(MediaPayload),
}

impl Layout {
    /// The layout's name, as it appears in payloads and frame metadata.
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            Self::Command(_) => "command",
            Self::Focus(_) => "focus",
            Self::AgentFeed(_) => "agent_feed",
            Self::Media(_) => "media",
        }
    }

    fn validate(&self) -> Result<()> {
        match self {
            Self::Command(payload) => payload.validate(),
            Self::Focus(payload) => payload.validate(),
            Self::AgentFeed(payload) => payload.validate(),
            Self::Media(_) => Ok(()),
        }
    }
}

/// One frame's worth of content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Content {
    /// The layout and its payload.
    pub layout: Layout,
    /// The payload-age stamp, already formatted, or `None` to leave it off.
    pub stamp: Option<String>,
    /// Decoded album artwork for the Now Playing layout.
    pub artwork: Option<Picture>,
}

/// Turns content into frames. Holds the parsed fonts, so make one and reuse it.
#[derive(Debug)]
pub struct Renderer {
    fonts: Fonts,
}

impl Renderer {
    /// A renderer with the bundled fonts loaded.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Font`] if a bundled font cannot be parsed.
    pub fn new() -> Result<Self> {
        Ok(Self {
            fonts: Fonts::load()?,
        })
    }

    /// Draws content at a layout size, before any reduction to four levels.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Payload`] when the content breaks its layout's limits.
    pub fn compose(&self, content: &Content, size: Size) -> Result<Canvas> {
        content.layout.validate()?;
        let mut canvas = Canvas::new(size);
        let mut painter = Painter::new(&mut canvas, &self.fonts);
        let stamp = content.stamp.as_deref();
        match &content.layout {
            Layout::Command(payload) => command::draw(&mut painter, payload, stamp),
            Layout::Focus(payload) => focus::draw(&mut painter, payload, stamp),
            Layout::AgentFeed(payload) => agent_feed::draw(&mut painter, payload, stamp),
            Layout::Media(payload) => {
                media::draw(&mut painter, payload, content.artwork.as_ref(), stamp)
            }
        }
        Ok(canvas)
    }

    /// Draws an image frame at a layout size, before any reduction to four levels.
    #[must_use]
    pub fn compose_image(&self, content: &ImageContent, size: Size) -> Canvas {
        let mut canvas = Canvas::new(size);
        image::draw(&mut Painter::new(&mut canvas, &self.fonts), content);
        canvas
    }

    /// Composes an image frame for a reader and encodes it.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Encode`] when the frame cannot be written.
    pub fn render_image(
        &self,
        content: &ImageContent,
        target: &Target,
        output: Output,
    ) -> Result<Frame> {
        let canvas = self.compose_image(content, target.layout_size);
        Frame::from_canvas(&canvas, target, output)
    }

    /// The frame served to a reader before any content has been set for it.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Encode`] when the frame cannot be written.
    pub fn placeholder(&self, target: &Target) -> Result<Frame> {
        let mut canvas = Canvas::new(target.layout_size);
        placeholder::draw(&mut Painter::new(&mut canvas, &self.fonts));
        Frame::from_canvas(&canvas, target, Output::default())
    }

    /// The frame for a reader that sleeps while an approval waits: the
    /// request, asked at `asked`, and no control.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Encode`] when the frame cannot be written.
    pub fn waiting(&self, approval: &Approval, asked: &str, target: &Target) -> Result<Frame> {
        let canvas = self.compose_waiting(approval, asked, target.layout_size);
        Frame::from_canvas(&canvas, target, Output::default())
    }

    /// Draws the waiting frame at a layout size, before any reduction to
    /// four levels.
    #[must_use]
    pub fn compose_waiting(&self, approval: &Approval, asked: &str, size: Size) -> Canvas {
        let mut canvas = Canvas::new(size);
        waiting::draw(&mut Painter::new(&mut canvas, &self.fonts), approval, asked);
        canvas
    }

    /// The gray calibration chart: the four native levels as bands, drawn
    /// along the reader's long side as it is mounted.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Encode`] when the frame cannot be written.
    pub fn chart(&self, target: &Target) -> Result<Frame> {
        let mut canvas = Canvas::new(target.layout_size);
        chart::draw(&mut Painter::new(&mut canvas, &self.fonts));
        Frame::from_canvas(&canvas, target, Output::default())
    }

    /// Composes content for a reader and encodes the frame it will pull.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Payload`] for invalid content, and
    /// [`crate::Error::Encode`] when the frame cannot be written.
    pub fn render(&self, content: &Content, target: &Target, output: Output) -> Result<Frame> {
        let canvas = self.compose(content, target.layout_size)?;
        Frame::from_canvas(&canvas, target, output)
    }
}

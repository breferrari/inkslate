mod approval;
mod playlist;

use inkslate_core::{
    DataDir, Device, DeviceId, DeviceRegistry, FrameMeta, Orientation, ProfileRegistry,
    PullOutcome, PullRecord,
};
use inkslate_render::{
    Content, DESCRIPTION_VERSION, Description, Dither, Fit, Frame, ImageContent, Layout,
    MediaPayload, Mode, Output, Picture, Presentation, Renderer, Target,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{Error, ImageSource, Result, clock};

pub use approval::Outcome;
pub(crate) use approval::Pressed;
pub use playlist::{
    EntryRequest, MAX_ENTRIES, MIN_INTERVAL_SECONDS, Playlist, PlaylistRequest, Tick,
};

const CHART: &str = "chart";
pub(crate) const IMAGE: &str = "image";
const SCREEN_FILE: &str = "screen.txt";

/// The dock's operations, shared by the CLI and the listeners.
///
/// It keeps no device state in memory. Every call reads the devices file, so
/// a token rotated from the CLI takes effect on a running server at once.
#[derive(Debug)]
pub struct Dock {
    data: DataDir,
    profiles: ProfileRegistry,
    renderer: Renderer,
}

/// An image to show, and how.
#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "ImageFields")]
pub struct ImageRequest {
    /// Where the image comes from.
    pub source: ImageSource,
    /// How it fills its area.
    pub fit: Fit,
    /// How the frame is dressed.
    pub presentation: Presentation,
    /// A short name, drawn when captioned.
    pub title: Option<String>,
    /// A one-line credit, drawn when captioned.
    pub caption: Option<String>,
    /// Whether to draw the payload-age stamp.
    pub show_stamp: bool,
    /// The gray depth and dithering of the frame.
    pub output: Output,
}

/// An image request as callers write it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ImageFields {
    file_path: Option<String>,
    image_base64: Option<String>,
    media_type: Option<String>,
    #[serde(default)]
    fit: Fit,
    #[serde(default)]
    presentation: Presentation,
    title: Option<String>,
    caption: Option<String>,
    #[serde(default)]
    show_stamp: bool,
    #[serde(default)]
    mode: Mode,
    #[serde(default)]
    dither: Dither,
}

const MEDIA_TYPES: [&str; 4] = ["image/png", "image/jpeg", "image/bmp", "image/webp"];

impl TryFrom<ImageFields> for ImageRequest {
    type Error = Error;

    fn try_from(fields: ImageFields) -> Result<Self> {
        let source = match (fields.file_path, fields.image_base64) {
            (Some(path), None) => ImageSource::MediaFile(path),
            (None, Some(text)) => {
                let known = fields
                    .media_type
                    .as_deref()
                    .is_some_and(|media_type| MEDIA_TYPES.contains(&media_type));
                if !known {
                    return Err(Error::Image(format!(
                        "image_base64 needs media_type, one of {}",
                        MEDIA_TYPES.join(", ")
                    )));
                }
                ImageSource::from_base64(&text)?
            }
            _ => {
                return Err(Error::Image(
                    "give exactly one of file_path or image_base64".into(),
                ));
            }
        };
        Ok(Self {
            source,
            fit: fields.fit,
            presentation: fields.presentation,
            title: fields.title,
            caption: fields.caption,
            show_stamp: fields.show_stamp,
            output: Output {
                mode: fields.mode,
                dither: fields.dither,
            },
        })
    }
}

/// What a reader will show after its next sleep, and when it last pulled.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Status {
    /// The reader.
    pub device_id: DeviceId,
    /// Its hardware model.
    pub profile_id: String,
    /// The panel controller it reports.
    pub panel_variant: String,
    /// How it sits in its dock.
    pub orientation: Orientation,
    /// Whether it is the default for commands that name no reader.
    pub is_primary: bool,
    /// The stored frame, or `None` when the reader would get the placeholder.
    pub frame: Option<FrameMeta>,
    /// Its most recent authenticated pull.
    pub last_pull: Option<PullRecord>,
    /// Its playlist, when one is set.
    pub playlist: Option<Playlist>,
    /// The last approval asked on it, when one was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approval: Option<Outcome>,
}

/// What the pull listener answers a request for a screen description.
#[derive(Debug)]
pub(crate) enum ServedScreen {
    /// An unknown reader or a wrong token.
    Denied,
    /// The reader has no description: nothing is set, or an image is.
    Absent,
    /// The description.
    Text(String),
}

/// The description of a layout, as the reader fetches it.
pub(crate) fn describe(layout: &Layout) -> String {
    Description::of(layout).to_text()
}

/// A frame as the pull listener serves it.
#[derive(Debug)]
pub(crate) struct ServedFrame {
    pub(crate) bmp: Vec<u8>,
    pub(crate) hash: String,
    pub(crate) device: Device,
    /// `None` for the placeholder served before any content is set.
    pub(crate) rendered_at: Option<String>,
}

impl Dock {
    /// Opens the dock on a data directory.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Core`] for broken built-in profiles, and
    /// [`crate::Error::Render`] if the bundled fonts cannot be loaded.
    pub fn open(data: DataDir) -> Result<Self> {
        Ok(Self {
            data,
            profiles: ProfileRegistry::builtin()?,
            renderer: Renderer::new()?,
        })
    }

    /// The registered readers, read from the devices file.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Core`] when the file cannot be read or is invalid.
    pub fn devices(&self) -> Result<DeviceRegistry> {
        Ok(DeviceRegistry::load(
            &self.data.devices_file(),
            &self.profiles,
        )?)
    }

    /// Renders a layout for a reader, or for the primary when none is named,
    /// and stores the frame for its next pull. The reader's playlist, if it
    /// has one, is removed so the frame stays.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Core`] for an unknown device or a storage failure, and
    /// [`crate::Error::Render`] for content the layout rejects.
    pub fn set_layout(
        &self,
        device: Option<&DeviceId>,
        layout: Layout,
        output: Output,
    ) -> Result<FrameMeta> {
        let devices = self.devices()?;
        let device = devices.resolve(device)?;
        let now = clock::now();
        let frame = self.render_layout(device, &layout, &now.stamp, output)?;
        self.drop_playlist(device)?;
        let screen = describe(&layout);
        self.publish(device, &frame, layout.name(), &now.utc, true, Some(&screen))
    }

    /// Renders a caller's image for a reader, or for the primary when none is
    /// named, and stores the frame for its next pull. The reader's playlist,
    /// if it has one, is removed so the frame stays.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Image`] when the image cannot be found or is too
    /// large, [`crate::Error::Render`] when it cannot be decoded, and
    /// [`crate::Error::Core`] for an unknown device or a storage failure.
    pub fn set_image(
        &self,
        device: Option<&DeviceId>,
        request: &ImageRequest,
    ) -> Result<FrameMeta> {
        let devices = self.devices()?;
        let device = devices.resolve(device)?;
        let now = clock::now();
        let frame = self.render_image(device, request, &now.stamp)?;
        self.drop_playlist(device)?;
        self.publish(device, &frame, IMAGE, &now.utc, request.show_stamp, None)
    }

    /// Stores the gray calibration chart as a reader's frame, or the
    /// primary's when none is named, and removes the reader's playlist.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Core`] for an unknown device or a storage failure.
    pub fn set_chart(&self, device: Option<&DeviceId>) -> Result<FrameMeta> {
        let devices = self.devices()?;
        let device = devices.resolve(device)?;
        let frame = self.renderer.chart(&self.target(device)?)?;
        self.drop_playlist(device)?;
        self.publish(device, &frame, CHART, &clock::now().utc, false, None)
    }

    fn render_layout(
        &self,
        device: &Device,
        layout: &Layout,
        stamp: &str,
        output: Output,
    ) -> Result<Frame> {
        let artwork = match layout {
            Layout::Media(payload) => self.artwork(payload)?,
            _ => None,
        };
        let content = Content {
            layout: layout.clone(),
            stamp: Some(stamp.to_owned()),
            artwork,
        };
        Ok(self
            .renderer
            .render(&content, &self.target(device)?, output)?)
    }

    fn render_image(&self, device: &Device, request: &ImageRequest, stamp: &str) -> Result<Frame> {
        let content = ImageContent {
            picture: request.source.load(&self.data)?,
            fit: request.fit,
            presentation: request.presentation,
            title: request.title.clone(),
            caption: request.caption.clone(),
            stamp: request.show_stamp.then(|| stamp.to_owned()),
        };
        Ok(self
            .renderer
            .render_image(&content, &self.target(device)?, request.output)?)
    }

    fn artwork(&self, payload: &MediaPayload) -> Result<Option<Picture>> {
        let source = match (&payload.artwork_path, &payload.artwork_base64) {
            (None, None) => return Ok(None),
            (Some(path), None) => ImageSource::MediaFile(path.clone()),
            (None, Some(text)) => ImageSource::from_base64(text)?,
            (Some(_), Some(_)) => {
                return Err(Error::Image(
                    "give artwork_path or artwork_base64, not both".into(),
                ));
            }
        };
        source.load(&self.data).map(Some)
    }

    fn publish(
        &self,
        device: &Device,
        frame: &Frame,
        layout: &str,
        data_updated_at: &str,
        show_stamp: bool,
        screen: Option<&str>,
    ) -> Result<FrameMeta> {
        let meta = FrameMeta {
            device_id: device.id.clone(),
            profile_id: device.profile_id.clone(),
            layout: layout.to_owned(),
            orientation: device.orientation,
            mode: frame.mode.as_str().to_owned(),
            panel_variant: device.panel_variant.clone(),
            width: frame.size.width,
            height: frame.size.height,
            hash: sha256_hex(&frame.bmp),
            rendered_at: clock::now().utc,
            data_updated_at: data_updated_at.to_owned(),
            show_stamp,
        };
        self.data.write_frame(&device.id, &frame.bmp)?;
        self.data.write_frame_meta(&meta)?;
        match screen {
            Some(text) => self
                .data
                .write_slot_file(&device.id, SCREEN_FILE, text.as_bytes())?,
            None => self.data.remove_slot_file(&device.id, SCREEN_FILE)?,
        }
        Ok(meta)
    }

    /// What a reader, or the primary when none is named, will show next and
    /// when it last pulled.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Core`] for an unknown device or unreadable records.
    pub fn status(&self, device: Option<&DeviceId>) -> Result<Status> {
        let devices = self.devices()?;
        let device = devices.resolve(device)?;
        Ok(Status {
            device_id: device.id.clone(),
            profile_id: device.profile_id.clone(),
            panel_variant: device.panel_variant.clone(),
            orientation: device.orientation,
            is_primary: device.is_primary,
            frame: self.data.read_frame_meta(&device.id)?,
            last_pull: self.data.read_pull(&device.id)?,
            playlist: self.playlist_of(device)?,
            approval: self.approval(Some(&device.id))?,
        })
    }

    /// The screen description for the reader named `device_id`, if `token` is
    /// its pull token.
    ///
    /// A served description is recorded for [`Dock::status`]. A reader still
    /// gets it when that record cannot be written.
    pub(crate) fn pull_screen(&self, device_id: &str, token: &str) -> Result<ServedScreen> {
        let devices = self.devices()?;
        let Some(device) = devices.authenticate(device_id, token) else {
            return Ok(ServedScreen::Denied);
        };
        let Some(text) = self.screen_text(device)? else {
            return Ok(ServedScreen::Absent);
        };
        let record = PullRecord {
            at: clock::now().utc,
            outcome: PullOutcome::Screen,
            hash: sha256_hex(text.as_bytes()),
        };
        let _ = self.data.write_pull(&device.id, &record);
        Ok(ServedScreen::Text(approval::served(device, &text)))
    }

    /// What a reader's screen is now, as it is stored: its pending approval,
    /// or else the description of the layout last set. `None` when nothing
    /// is set, an image is, or the description is of an earlier version.
    fn screen_text(&self, device: &Device) -> Result<Option<String>> {
        if let Some(page) = self.waiting_page(device)? {
            return Ok(Some(page));
        }
        let stored = self.data.read_slot_file(&device.id, SCREEN_FILE)?;
        Ok(stored
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .filter(|text| text.lines().next() == Some(DESCRIPTION_VERSION)))
    }

    /// A reader's screen as it would be served now.
    fn screen_now(&self, device: &Device) -> Result<Option<String>> {
        Ok(self
            .screen_text(device)?
            .map(|text| approval::served(device, &text)))
    }

    /// The frame for the reader named `device_id`, if `token` is its pull
    /// token. `None` covers both an unknown reader and a wrong token.
    ///
    /// The pull is recorded for [`Dock::status`]. A reader still gets its
    /// frame when that record cannot be written.
    pub(crate) fn pull(&self, device_id: &str, token: &str) -> Result<Option<ServedFrame>> {
        let devices = self.devices()?;
        let Some(device) = devices.authenticate(device_id, token) else {
            return Ok(None);
        };
        let waiting = self.waiting_frame(device)?;
        let (bmp, rendered_at, outcome) = match (waiting, self.data.read_frame(&device.id)?) {
            (Some(bmp), _) => (bmp, None, PullOutcome::Frame),
            (None, Some(bmp)) => {
                let meta = self.data.read_frame_meta(&device.id)?;
                (bmp, meta.map(|meta| meta.rendered_at), PullOutcome::Frame)
            }
            (None, None) => {
                let frame = self.renderer.placeholder(&self.target(device)?)?;
                (frame.bmp, None, PullOutcome::Placeholder)
            }
        };
        let hash = sha256_hex(&bmp);
        let record = PullRecord {
            at: clock::now().utc,
            outcome,
            hash: hash.clone(),
        };
        let _ = self.data.write_pull(&device.id, &record);
        Ok(Some(ServedFrame {
            hash,
            bmp,
            device: device.clone(),
            rendered_at,
        }))
    }

    fn target(&self, device: &Device) -> Result<Target> {
        let profile = self.profiles.get(&device.profile_id)?;
        Ok(Target::for_device(device, profile))
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}

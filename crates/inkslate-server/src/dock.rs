mod approval;
mod count;
mod deck;
mod image;
mod macropad;
mod page_keys;
mod playlist;
mod press;
mod run;
mod status;

use inkslate_core::{
    ActionName, DataDir, DataLock, Device, DeviceId, DeviceRegistry, FrameMeta, ProfileRegistry,
    PullOutcome, PullRecord, hex,
};
use inkslate_render::{
    Content, Cover, Description, Frame, ImageContent, Layout, MAX_MEDIA_KEYS, MediaPayload, Output,
    Picture, Renderer, Target, first_of_deck, with_keys,
};
use sha2::{Digest, Sha256};

use crate::{Error, ImageSource, Result, clock, log, sign};

pub use approval::Outcome;
pub use deck::{Deck, DeckPage, DeckRequest, MAX_DECK_PAGES, PageName};
pub use image::ImageRequest;
pub(crate) use image::MEDIA_TYPES;
pub use macropad::{ActionView, MAX_KEYS, Macropad, MacropadChange};
pub use playlist::{
    EntryRequest, MAX_ENTRIES, MIN_INTERVAL_SECONDS, Playlist, PlaylistRequest, Tick,
};
pub(crate) use press::Pressed;
pub use run::RunLimits;
pub use status::Status;

const CHART: &str = "chart";
pub(crate) const IMAGE: &str = "image";
const SCREEN_FILE: &str = "screen.txt";

const COVER_FILE: &str = "cover.bmp";

/// The dock's operations, shared by the CLI and the listeners.
///
/// It keeps no device state in memory. Every call reads the devices file, so
/// a token rotated from the CLI takes effect on a running server at once.
#[derive(Debug)]
pub struct Dock {
    data: DataDir,
    profiles: ProfileRegistry,
    renderer: Renderer,
    limits: RunLimits,
    clock: fn() -> u64,
}

/// A reader whose slot is held: what every change to its files takes, so none
/// is made without the lock.
struct Slot {
    device: Device,
    _lock: DataLock,
}

/// A frame ready to publish, and what is recorded with it.
struct Rendered {
    frame: Frame,
    layout: &'static str,
    show_stamp: bool,
    /// The description the reader's app is served, or `None` for a picture.
    screen: Option<String>,
    /// The keys of its page, stored with the description.
    keys: Vec<ActionName>,
    /// The cover its description names.
    cover: Option<Vec<u8>>,
}

/// What the pull listener answers a request for a page's cover.
#[derive(Debug)]
pub(crate) enum ServedCover {
    /// An unknown reader or a wrong token.
    Denied,
    /// The page has none.
    Absent,
    /// The file.
    Bmp(Vec<u8>),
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

/// A reader's screen now, without its last lines.
struct Screen {
    text: String,
    /// The answer time as the reader is to show it.
    time: String,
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
            limits: RunLimits::default(),
            clock: clock::unix_now,
        })
    }

    /// The dock with other limits on the commands that presses run.
    #[must_use]
    pub fn with_limits(self, limits: RunLimits) -> Self {
        Self { limits, ..self }
    }

    /// The dock with another clock, in Unix seconds, for what a reader's app
    /// is served and the presses it sends.
    #[must_use]
    pub fn with_clock(self, clock: fn() -> u64) -> Self {
        Self { clock, ..self }
    }

    fn now(&self) -> u64 {
        (self.clock)()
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

    /// Holds a reader's slot. Fails when the reader was removed during the
    /// wait, so nothing is stored for it.
    fn hold(&self, id: &DeviceId) -> Result<Slot> {
        let lock = self.data.lock_slot(id)?;
        let device = self.devices()?.get(id)?.clone();
        Ok(Slot {
            device,
            _lock: lock,
        })
    }

    /// Holds the slot of a reader a frame was rendered for. Fails when the
    /// reader is no longer registered as it was for the render.
    fn hold_rendered(&self, rendered: &Device) -> Result<Slot> {
        let look = |device: &Device| {
            (
                device.profile_id.clone(),
                device.panel_variant.clone(),
                device.gray_levels,
                device.orientation,
            )
        };
        let slot = self.hold(&rendered.id)?;
        if look(&slot.device) == look(rendered) {
            Ok(slot)
        } else {
            Err(Error::DeviceChanged(rendered.id.clone()))
        }
    }

    /// Renders a layout for a reader, or for the primary when none is named,
    /// and stores the frame for its next pull. The reader's playlist, if it
    /// has one, is removed so the frame stays, and so is its macropad.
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
        let rendered = self.render_layout(device, &layout, &now.stamp, output)?;
        self.replace(device, &rendered, &now.utc)
    }

    /// Renders a caller's image for a reader, or for the primary when none is
    /// named, and stores the frame for its next pull. The reader's playlist,
    /// if it has one, is removed so the frame stays, and so is its macropad.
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
        let rendered = self.render_image(device, request, &now.stamp)?;
        self.replace(device, &rendered, &now.utc)
    }

    /// Stores the gray calibration chart as a reader's frame, or the
    /// primary's when none is named, and removes the reader's playlist and
    /// macropad.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Core`] for an unknown device or a storage failure.
    pub fn set_chart(&self, device: Option<&DeviceId>) -> Result<FrameMeta> {
        let devices = self.devices()?;
        let device = devices.resolve(device)?;
        let rendered = Rendered {
            frame: self.renderer.chart(&self.target(device)?)?,
            layout: CHART,
            show_stamp: false,
            screen: None,
            keys: Vec::new(),
            cover: None,
        };
        self.replace(device, &rendered, &clock::now().utc)
    }

    fn render_layout(
        &self,
        device: &Device,
        layout: &Layout,
        stamp: &str,
        output: Output,
    ) -> Result<Rendered> {
        let artwork = match layout {
            Layout::Media(payload) => self.artwork(payload)?,
            _ => None,
        };
        let target = self.target(device)?;
        let keys = match layout {
            Layout::Media(payload) => payload.keys.clone(),
            _ => Vec::new(),
        };
        let cover = match &artwork {
            Some(picture) => {
                Cover::new(picture, target.layout_size, !keys.is_empty(), output.dither)?
            }
            None => None,
        };
        let described = match layout {
            Layout::Media(payload) if cover.is_some() || !keys.is_empty() => {
                Description::now_playing(payload, cover.as_ref(), device.orientation)
            }
            _ => Description::of(layout),
        };
        let content = Content {
            layout: layout.clone(),
            stamp: Some(stamp.to_owned()),
            artwork,
        };
        Ok(Rendered {
            frame: self.renderer.render(&content, &target, output)?,
            layout: layout.name(),
            show_stamp: true,
            screen: Some(described.to_text()),
            keys,
            cover: cover.map(|cover| cover.bmp),
        })
    }

    fn render_image(
        &self,
        device: &Device,
        request: &ImageRequest,
        stamp: &str,
    ) -> Result<Rendered> {
        let content = ImageContent {
            picture: request.source.load(&self.data)?,
            fit: request.fit,
            presentation: request.presentation,
            title: request.title.clone(),
            caption: request.caption.clone(),
            stamp: request.show_stamp.then(|| stamp.to_owned()),
        };
        Ok(Rendered {
            frame: self
                .renderer
                .render_image(&content, &self.target(device)?, request.output)?,
            layout: IMAGE,
            show_stamp: request.show_stamp,
            screen: None,
            keys: Vec::new(),
            cover: None,
        })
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

    /// Publishes a frame set on its own, in place of the reader's playlist and
    /// macropad.
    fn replace(
        &self,
        device: &Device,
        rendered: &Rendered,
        data_updated_at: &str,
    ) -> Result<FrameMeta> {
        let slot = self.hold_rendered(device)?;
        self.check_keys(&slot.device, &rendered.keys, MAX_MEDIA_KEYS)?;
        self.drop_playlist(&slot)?;
        let meta = self.publish(&slot, rendered, data_updated_at)?;
        self.drop_macropad(&slot)?;
        Ok(meta)
    }

    fn publish(
        &self,
        slot: &Slot,
        rendered: &Rendered,
        data_updated_at: &str,
    ) -> Result<FrameMeta> {
        let device = &slot.device;
        let frame = &rendered.frame;
        let meta = FrameMeta {
            device_id: device.id.clone(),
            profile_id: device.profile_id.clone(),
            layout: rendered.layout.to_owned(),
            orientation: device.orientation,
            mode: frame.mode.as_str().to_owned(),
            panel_variant: device.panel_variant.clone(),
            width: frame.size.width,
            height: frame.size.height,
            hash: sha256_hex(&frame.bmp),
            rendered_at: clock::now().utc,
            data_updated_at: data_updated_at.to_owned(),
            show_stamp: rendered.show_stamp,
        };
        // A publish that is cut short must not leave the last description
        // beside this frame. The metadata goes last, so that it does not match
        // the frame until everything is there.
        self.data.remove_slot_file(&device.id, SCREEN_FILE)?;
        self.data.write_frame(&device.id, &frame.bmp)?;
        match &rendered.cover {
            Some(bmp) => self.data.write_slot_file(&device.id, COVER_FILE, bmp)?,
            None => self.data.remove_slot_file(&device.id, COVER_FILE)?,
        }
        if let Some(text) = &rendered.screen {
            let text = page_keys::stored(text, &rendered.keys);
            self.data
                .write_slot_file(&device.id, SCREEN_FILE, text.as_bytes())?;
        }
        self.data.write_frame_meta(&meta)?;
        Ok(meta)
    }

    /// What is known about the stored frame. `None`, with the reason added to
    /// `problems`, when the record is damaged or describes another frame, as
    /// a publish that was cut short leaves it.
    fn frame_meta(&self, slot: &Slot, problems: &mut Vec<String>) -> Result<Option<FrameMeta>> {
        let id = &slot.device.id;
        let known = problems.len();
        let meta = readable(self.data.read_frame_meta(id), problems)?;
        if problems.len() > known {
            return Ok(None);
        }
        let stored = self.data.read_frame(id)?.map(|bmp| sha256_hex(&bmp));
        if meta.as_ref().map(|meta| &meta.hash) == stored.as_ref() {
            return Ok(meta);
        }
        problems.push(format!(
            "the frame stored for {id} and its metadata do not match; set its content again"
        ));
        Ok(None)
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
        if device.action_secret.is_some() {
            self.mend_count(device)?;
        }
        let Some(Screen { text, time }) = self.settled_screen(device)? else {
            return Ok(ServedScreen::Absent);
        };
        let record = PullRecord {
            at: clock::now().utc,
            outcome: PullOutcome::Screen,
            hash: sha256_hex(text.as_bytes()),
        };
        let _ = self.data.write_pull(&device.id, &record);
        Ok(ServedScreen::Text(sign::served(device, &text, &time)))
    }

    /// As [`Dock::screen`], for a caller that does not hold the slot. A
    /// description is absent for a moment during a publish, so its absence is
    /// believed only with the slot held.
    fn settled_screen(&self, device: &Device) -> Result<Option<Screen>> {
        if let Some(screen) = self.screen(device)? {
            return Ok(Some(screen));
        }
        let _lock = self.data.lock_slot(&device.id)?;
        self.screen(device)
    }

    /// What a reader's screen is now: its pending approval, or else its
    /// macropad, or else the description of the layout last set. The last two
    /// are the first page when the reader has a deck. `None` when nothing is
    /// set, an image is, or the description is of an earlier version.
    fn screen(&self, device: &Device) -> Result<Option<Screen>> {
        let now = self.now();
        if let Some(text) = self.waiting_page(device)? {
            let time = clock::hour_minute(now);
            return Ok(Some(Screen { text, time }));
        }
        let first = match self.macropad_page(device)? {
            Some(text) => Some(text),
            None => self.layout_page(device)?,
        };
        let Some(text) = first else {
            return Ok(None);
        };
        Ok(Some(match readable_or_logged(self.stored_deck(device))? {
            Some(deck) => Screen {
                text: first_of_deck(&text, deck.pages.len() + 1),
                time: clock::dated(now),
            },
            None => Screen {
                text,
                time: clock::hour_minute(now),
            },
        }))
    }

    fn layout_page(&self, device: &Device) -> Result<Option<String>> {
        let Some((text, _)) = self.stored_page(device)? else {
            return Ok(None);
        };
        let Some(pad) = self.page_pad(device)? else {
            return Ok(Some(text));
        };
        let (keys, mark) = self.keys_now(device, pad)?;
        Ok(Some(with_keys(&text, &keys, mark.as_ref())))
    }

    /// A reader's screen as it would be served now.
    fn screen_now(&self, device: &Device) -> Result<Option<String>> {
        Ok(self
            .screen(device)?
            .map(|Screen { text, time }| sign::served(device, &text, &time)))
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
        let (bmp, meta, outcome) = match (waiting, self.data.read_frame(&device.id)?) {
            (Some(bmp), _) => (bmp, None, PullOutcome::Frame),
            (None, Some(bmp)) => {
                let meta = readable_or_logged(self.data.read_frame_meta(&device.id))?;
                (bmp, meta, PullOutcome::Frame)
            }
            (None, None) => {
                let frame = self.renderer.placeholder(&self.target(device)?)?;
                (frame.bmp, None, PullOutcome::Placeholder)
            }
        };
        let hash = sha256_hex(&bmp);
        // A pull takes no lock, so a publish can fall between the two reads.
        let rendered_at = meta
            .filter(|meta| meta.hash == hash)
            .map(|meta| meta.rendered_at);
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

    /// The cover of the page of the reader named `device_id`, if `token` is
    /// its pull token.
    pub(crate) fn pull_cover(&self, device_id: &str, token: &str) -> Result<ServedCover> {
        let devices = self.devices()?;
        let Some(device) = devices.authenticate(device_id, token) else {
            return Ok(ServedCover::Denied);
        };
        let cover = self.data.read_slot_file(&device.id, COVER_FILE)?;
        Ok(cover.map_or(ServedCover::Absent, ServedCover::Bmp))
    }

    fn target(&self, device: &Device) -> Result<Target> {
        let profile = self.profiles.get(&device.profile_id)?;
        Ok(Target::for_device(device, profile))
    }
}

/// Whether a stored record is there and cannot be understood.
fn is_damage(e: &Error) -> bool {
    matches!(e, Error::Core(inkslate_core::Error::Parse { .. }))
}

/// A stored record, or `None` with the reason added to `problems` when it is
/// damaged. A file that cannot be read still fails.
fn readable<T, E: Into<Error>>(
    record: std::result::Result<Option<T>, E>,
    problems: &mut Vec<String>,
) -> Result<Option<T>> {
    match record.map_err(Into::into) {
        Err(e) if is_damage(&e) => {
            problems.push(e.to_string());
            Ok(None)
        }
        other => other,
    }
}

/// As [`readable`], with the reason logged.
fn readable_or_logged<T, E: Into<Error>>(
    record: std::result::Result<Option<T>, E>,
) -> Result<Option<T>> {
    let mut problems = Vec::new();
    let read = readable(record, &mut problems)?;
    for problem in problems {
        log::error(problem);
    }
    Ok(read)
}

fn sha256_hex(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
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

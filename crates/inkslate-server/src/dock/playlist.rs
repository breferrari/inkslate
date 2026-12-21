use inkslate_core::{Device, DeviceId, FrameMeta};
use inkslate_render::{Fit, Layout, Output, Presentation};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};

use super::{Dock, IMAGE, ImageRequest, Slot, describe, readable};
use crate::{Error, ImageSource, Result, clock};

/// The shortest time a playlist may show one entry.
pub const MIN_INTERVAL_SECONDS: u64 = 60;

/// The most entries a playlist may hold.
pub const MAX_ENTRIES: usize = 32;

const STATE_FILE: &str = "playlist.json";
const LAYOUT_KEY: &str = "layout";

/// A new playlist for a reader.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaylistRequest {
    /// Seconds each entry is shown before the scheduler moves on.
    pub interval_seconds: u64,
    /// The entries, in the order they are shown.
    pub entries: Vec<EntryRequest>,
}

/// One entry of a new playlist.
#[derive(Debug, Clone)]
pub enum EntryRequest {
    /// A layout and its payload.
    Layout(Layout),
    /// An image and how to show it.
    Image(ImageRequest),
}

impl<'de> Deserialize<'de> for EntryRequest {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut value = serde_json::Value::deserialize(deserializer)?;
        let is_image = value.get(LAYOUT_KEY).and_then(|name| name.as_str()) == Some(IMAGE);
        if is_image {
            if let Some(fields) = value.as_object_mut() {
                fields.remove(LAYOUT_KEY);
            }
            serde_json::from_value(value).map(Self::Image)
        } else {
            serde_json::from_value(value).map(Self::Layout)
        }
        .map_err(D::Error::custom)
    }
}

/// A reader's playlist and where it stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Playlist {
    /// The reader.
    pub device_id: DeviceId,
    /// The entry being shown, counted from zero.
    pub index: usize,
    /// Seconds each entry is shown.
    pub interval_seconds: u64,
    /// When the scheduler next moves on, as an RFC 3339 UTC time.
    pub next_at: String,
    /// The layout name of each entry, in order.
    pub entries: Vec<String>,
    /// The reader's stored frame.
    pub frame: Option<FrameMeta>,
}

/// What the scheduler did for one reader whose playlist was due.
#[derive(Debug)]
pub struct Tick {
    /// The reader.
    pub device_id: DeviceId,
    /// The frame it moved to, or why it could not.
    pub outcome: Result<FrameMeta>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct State {
    interval_seconds: u64,
    index: usize,
    /// When the entries were set, as an RFC 3339 UTC time.
    set_at: String,
    /// The payload-age stamp every entry is drawn with.
    stamp: String,
    next_at: String,
    entries: Vec<Entry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Entry {
    Layout { content: Layout },
    Image(StoredImage),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredImage {
    file: StoredFile,
    fit: Fit,
    presentation: Presentation,
    title: Option<String>,
    caption: Option<String>,
    show_stamp: bool,
    #[serde(default)]
    output: Output,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum StoredFile {
    /// A path inside the media directory.
    Media(String),
    /// A file in the reader's slot, holding bytes that came inline.
    Slot(String),
}

impl Entry {
    fn name(&self) -> &'static str {
        match self {
            Self::Layout { content } => content.name(),
            Self::Image(_) => IMAGE,
        }
    }

    fn screen(&self) -> Option<String> {
        match self {
            Self::Layout { content } => Some(describe(content)),
            Self::Image(_) => None,
        }
    }
}

fn inline_file(index: usize) -> String {
    format!("playlist-{index}.img")
}

impl Dock {
    /// Replaces a reader's playlist and shows its first entry.
    ///
    /// Every entry is rendered once here, so a bad entry is refused now
    /// rather than at a later tick.
    ///
    /// # Errors
    ///
    /// [`Error::Playlist`] for an interval or entry count outside the limits,
    /// and the errors of [`Dock::set_layout`] and [`Dock::set_image`] for a
    /// bad entry.
    pub fn set_playlist(
        &self,
        device: Option<&DeviceId>,
        request: &PlaylistRequest,
    ) -> Result<Playlist> {
        if request.interval_seconds < MIN_INTERVAL_SECONDS {
            return Err(Error::Playlist(format!(
                "the interval must be at least {MIN_INTERVAL_SECONDS} seconds"
            )));
        }
        if request.entries.is_empty() || request.entries.len() > MAX_ENTRIES {
            return Err(Error::Playlist(format!(
                "give 1 to {MAX_ENTRIES} entries, got {}",
                request.entries.len()
            )));
        }
        let devices = self.devices()?;
        let device = devices.resolve(device)?;
        let now = clock::now();

        let mut entries = Vec::with_capacity(request.entries.len());
        let mut inline = Vec::new();
        let mut first = None;
        for (index, entry) in request.entries.iter().enumerate() {
            let frame = match entry {
                EntryRequest::Layout(layout) => {
                    entries.push(Entry::Layout {
                        content: layout.clone(),
                    });
                    self.render_layout(device, layout, &now.stamp, Output::default())?
                }
                EntryRequest::Image(image) => {
                    let file = match &image.source {
                        ImageSource::MediaFile(path) => StoredFile::Media(path.clone()),
                        ImageSource::Inline(bytes) => {
                            inline.push((inline_file(index), bytes));
                            StoredFile::Slot(inline_file(index))
                        }
                    };
                    entries.push(Entry::Image(StoredImage {
                        file,
                        fit: image.fit,
                        presentation: image.presentation,
                        title: image.title.clone(),
                        caption: image.caption.clone(),
                        show_stamp: image.show_stamp,
                        output: image.output,
                    }));
                    self.render_image(device, image, &now.stamp)?
                }
            };
            first.get_or_insert(frame);
        }

        let slot = self.hold_rendered(device)?;
        self.drop_playlist(&slot)?;
        for (name, bytes) in inline {
            self.data.write_slot_file(&device.id, &name, bytes)?;
        }
        let state = State {
            interval_seconds: request.interval_seconds,
            index: 0,
            set_at: now.utc,
            stamp: now.stamp,
            next_at: clock::after(request.interval_seconds),
            entries,
        };
        self.save(&slot, &state)?;
        let shown = &state.entries[0];
        let frame = first
            .map(|frame| {
                self.publish(
                    &slot,
                    &frame,
                    shown.name(),
                    &state.set_at,
                    shows_stamp(shown),
                    shown.screen().as_deref(),
                )
            })
            .transpose()?;
        Ok(view(device, &state, frame))
    }

    /// A reader's playlist, or `None` when it has none.
    ///
    /// # Errors
    ///
    /// [`Error::Core`] for an unknown device or an unreadable playlist.
    pub fn playlist(&self, device: Option<&DeviceId>) -> Result<Option<Playlist>> {
        let devices = self.devices()?;
        let device = devices.resolve(device)?;
        let Some(state) = self.load(device)? else {
            return Ok(None);
        };
        let frame = readable(self.data.read_frame_meta(&device.id), &mut Vec::new())?;
        Ok(Some(view(device, &state, frame)))
    }

    /// Shows the next entry of a reader's playlist now.
    ///
    /// # Errors
    ///
    /// [`Error::Playlist`] when the reader has no playlist, and the render
    /// errors of the entry it moves to. The playlist still moves on, so one
    /// bad entry cannot hold it in place.
    pub fn advance_playlist(&self, device: Option<&DeviceId>) -> Result<Playlist> {
        let devices = self.devices()?;
        let slot = self.hold(&devices.resolve(device)?.id)?;
        let device = &slot.device;
        let Some(state) = self.load(device)? else {
            return Err(Error::Playlist(format!("{} has no playlist", device.id)));
        };
        let (state, frame) = self.advance(&slot, state)?;
        Ok(view(device, &state, Some(frame)))
    }

    /// Removes a reader's playlist. The frame it last showed stays. Returns
    /// whether there was a playlist.
    ///
    /// # Errors
    ///
    /// [`Error::Core`] for an unknown device or a storage failure.
    pub fn clear_playlist(&self, device: Option<&DeviceId>) -> Result<bool> {
        let devices = self.devices()?;
        let slot = self.hold(&devices.resolve(device)?.id)?;
        let device = &slot.device;
        let existed = self.load(device)?.is_some();
        self.drop_playlist(&slot)?;
        Ok(existed)
    }

    /// Removes a reader's playlist files, damaged or not.
    pub(super) fn drop_playlist(&self, slot: &Slot) -> Result<()> {
        let device = &slot.device;
        self.data.remove_slot_file(&device.id, STATE_FILE)?;
        for index in 0..MAX_ENTRIES {
            self.data
                .remove_slot_file(&device.id, &inline_file(index))?;
        }
        Ok(())
    }

    /// Moves every playlist that is due to its next entry. Called by the
    /// scheduler; a reader's pull never does this.
    ///
    /// # Errors
    ///
    /// [`Error::Core`] when the devices file cannot be read.
    pub fn tick(&self) -> Result<Vec<Tick>> {
        let devices = self.devices()?;
        let mut ticks = Vec::new();
        for device in devices.iter() {
            if let Some(outcome) = self.tick_one(device).transpose() {
                ticks.push(Tick {
                    device_id: device.id.clone(),
                    outcome,
                });
            }
        }
        Ok(ticks)
    }

    /// Moves a reader's playlist on if it is due.
    fn tick_one(&self, device: &Device) -> Result<Option<FrameMeta>> {
        let due = |state: &State| clock::is_due(&state.next_at);
        if !self.load(device)?.is_some_and(|state| due(&state)) {
            return Ok(None);
        }
        let slot = self.hold(&device.id)?;
        match self.load(&slot.device)? {
            Some(state) if due(&state) => self.advance(&slot, state).map(|moved| Some(moved.1)),
            _ => Ok(None),
        }
    }

    fn advance(&self, slot: &Slot, mut state: State) -> Result<(State, FrameMeta)> {
        let device = &slot.device;
        state.index = (state.index + 1) % state.entries.len().max(1);
        state.next_at = clock::after(state.interval_seconds);
        self.save(slot, &state)?;

        let Some(entry) = state.entries.get(state.index) else {
            return Err(Error::Playlist(format!(
                "{} has an empty playlist",
                device.id
            )));
        };
        let frame = match entry {
            Entry::Layout { content } => {
                self.render_layout(device, content, &state.stamp, Output::default())?
            }
            Entry::Image(image) => {
                let request = self.stored_request(device, image)?;
                self.render_image(device, &request, &state.stamp)?
            }
        };
        let meta = self.publish(
            slot,
            &frame,
            entry.name(),
            &state.set_at,
            shows_stamp(entry),
            entry.screen().as_deref(),
        )?;
        Ok((state, meta))
    }

    fn stored_request(&self, device: &Device, image: &StoredImage) -> Result<ImageRequest> {
        let source = match &image.file {
            StoredFile::Media(path) => ImageSource::MediaFile(path.clone()),
            StoredFile::Slot(name) => self
                .data
                .read_slot_file(&device.id, name)?
                .map(ImageSource::Inline)
                .ok_or_else(|| Error::Image(format!("the stored image {name} is missing")))?,
        };
        Ok(ImageRequest {
            source,
            fit: image.fit,
            presentation: image.presentation,
            title: image.title.clone(),
            caption: image.caption.clone(),
            show_stamp: image.show_stamp,
            output: image.output,
        })
    }

    pub(super) fn load(&self, device: &Device) -> Result<Option<State>> {
        Ok(self.data.read_slot_json(&device.id, STATE_FILE)?)
    }

    fn save(&self, slot: &Slot, state: &State) -> Result<()> {
        let text = serde_json::to_vec_pretty(state)
            .map_err(|e| Error::Playlist(format!("cannot store the playlist: {e}")))?;
        Ok(self
            .data
            .write_slot_file(&slot.device.id, STATE_FILE, &text)?)
    }
}

pub(super) fn view(device: &Device, state: &State, frame: Option<FrameMeta>) -> Playlist {
    Playlist {
        device_id: device.id.clone(),
        index: state.index,
        interval_seconds: state.interval_seconds,
        next_at: state.next_at.clone(),
        entries: state
            .entries
            .iter()
            .map(|entry| entry.name().to_owned())
            .collect(),
        frame,
    }
}

fn shows_stamp(entry: &Entry) -> bool {
    match entry {
        Entry::Layout { .. } => true,
        Entry::Image(image) => image.show_stamp,
    }
}

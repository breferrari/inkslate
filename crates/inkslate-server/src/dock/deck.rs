use inkslate_core::{Device, DeviceId};
use inkslate_render::{Description, Layout, MAX_DESCRIPTION_BYTES, Output};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use super::{Dock, is_damage, readable_or_logged};
use crate::{Error, Result, clock, sign};

/// The most pages a deck may hold, without the reader's own screen.
pub const MAX_DECK_PAGES: usize = 8;

const DECK_FILE: &str = "deck.json";

/// What a reader without a deck is served. The runtime's download call takes
/// an empty body for a host that is away.
const NO_DECK: &str = "none\n";

const NAME_KEY: &str = "name";

/// A deck page's name, in capitals: 1 to 8 letters, digits, spaces, or ASCII
/// marks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct PageName(String);

impl PageName {
    /// The most characters a name holds. A longer one leaves no room for a
    /// page's place and its date in the band of a 480 px panel.
    pub const MAX_CHARS: usize = 8;

    /// Checks a name, trims it, and puts it in capitals.
    ///
    /// # Errors
    ///
    /// [`Error::Deck`] when the name is empty, too long, or holds another
    /// kind of character.
    pub fn new(name: &str) -> Result<Self> {
        let name = name.trim().to_uppercase();
        let drawn = |c: char| c.is_alphanumeric() || c == ' ' || c.is_ascii_punctuation();
        if (1..=Self::MAX_CHARS).contains(&name.chars().count()) && name.chars().all(drawn) {
            Ok(Self(name))
        } else {
            Err(Error::Deck(format!(
                "a page's name is 1 to {} letters, digits, spaces, or ASCII marks, got {name:?}",
                Self::MAX_CHARS
            )))
        }
    }

    /// The name as it is drawn.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One page of a deck: a layout with its payload, and a name of its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeckPage {
    /// The name in the page's band. The layout's when there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<PageName>,
    /// What the page shows.
    #[serde(flatten)]
    pub content: Layout,
}

impl<'de> Deserialize<'de> for DeckPage {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        // A flattened layout would let an unknown field pass.
        let mut value = Value::deserialize(deserializer)?;
        let name = value
            .as_object_mut()
            .and_then(|fields| fields.remove(NAME_KEY))
            .map(serde_json::from_value::<String>)
            .transpose()
            .map_err(D::Error::custom)?;
        Ok(Self {
            name: name
                .map(|name| PageName::new(&name))
                .transpose()
                .map_err(D::Error::custom)?,
            content: serde_json::from_value(value).map_err(D::Error::custom)?,
        })
    }
}

/// A new deck for a reader.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeckRequest {
    /// The pages, in the order they follow the reader's own screen.
    pub pages: Vec<DeckPage>,
}

/// A reader's deck.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Deck {
    /// The reader.
    pub device_id: DeviceId,
    /// When the pages were set, as an RFC 3339 UTC time.
    pub set_at: String,
    /// The pages, in the order they follow the reader's own screen.
    pub pages: Vec<DeckPage>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct State {
    /// When the pages were set, in Unix seconds.
    set_at: u64,
    pub(super) pages: Vec<DeckPage>,
}

impl Dock {
    /// Replaces the pages that follow a reader's own screen, or the
    /// primary's when none is named. The screen, the sleep frame, the
    /// playlist, and an approval stay as they are.
    ///
    /// # Errors
    ///
    /// [`Error::Deck`] for a page count outside the limits or a page its
    /// layout rejects, and [`Error::Core`] for an unknown device or a storage
    /// failure. The deck from before then stays.
    pub fn set_deck(&self, device: Option<&DeviceId>, request: DeckRequest) -> Result<Deck> {
        let mut pages = request.pages;
        if pages.is_empty() || pages.len() > MAX_DECK_PAGES {
            return Err(Error::Deck(format!(
                "give 1 to {MAX_DECK_PAGES} pages, got {}",
                pages.len()
            )));
        }
        let devices = self.devices()?;
        let device = devices.resolve(device)?;
        let now = clock::now();
        for (index, page) in pages.iter_mut().enumerate() {
            // The layouts check their payloads when they are drawn.
            self.render_layout(device, &page.content, &now.stamp, Output::default())
                .map_err(|e| Error::Deck(format!("page {} of the list: {e}", index + 1)))?;
            if let Layout::Media(payload) = &mut page.content {
                payload.artwork_path = None;
                payload.artwork_base64 = None;
                payload.keys.clear();
            }
        }
        let slot = self.hold(&device.id)?;
        let state = State {
            set_at: self.now(),
            pages,
        };
        self.data
            .write_slot_json(&slot.device.id, DECK_FILE, &state)?;
        Ok(view(&slot.device, state))
    }

    /// A reader's deck, or the primary's when none is named. `None` when it
    /// has none.
    ///
    /// # Errors
    ///
    /// [`Error::Core`] for an unknown device or an unreadable deck.
    pub fn deck(&self, device: Option<&DeviceId>) -> Result<Option<Deck>> {
        let devices = self.devices()?;
        let device = devices.resolve(device)?;
        Ok(self.stored_deck(device)?.map(|state| view(device, state)))
    }

    /// Removes a reader's deck, damaged or not. Returns whether there was
    /// one.
    ///
    /// # Errors
    ///
    /// [`Error::Core`] for an unknown device or a storage failure.
    pub fn clear_deck(&self, device: Option<&DeviceId>) -> Result<bool> {
        let devices = self.devices()?;
        let slot = self.hold(&devices.resolve(device)?.id)?;
        let existed = match self.stored_deck(&slot.device) {
            Err(e) if is_damage(&e) => true,
            stored => stored?.is_some(),
        };
        self.data.remove_slot_file(&slot.device.id, DECK_FILE)?;
        Ok(existed)
    }

    /// The deck for the reader named `device_id`, if `token` is its pull
    /// token: each page in as many bytes as a description may hold, filled
    /// with line feeds. `None` for an unknown reader or a wrong token.
    pub(crate) fn pull_deck(&self, device_id: &str, token: &str) -> Result<Option<String>> {
        let devices = self.devices()?;
        let Some(device) = devices.authenticate(device_id, token) else {
            return Ok(None);
        };
        let Some(state) = readable_or_logged(self.stored_deck(device))? else {
            return Ok(Some(NO_DECK.to_owned()));
        };
        let time = clock::dated(state.set_at);
        let last = state.pages.len() + 1;
        let mut body = String::with_capacity(state.pages.len() * MAX_DESCRIPTION_BYTES);
        for (place, page) in (2..).zip(&state.pages) {
            let name = page.name.as_ref().map(PageName::as_str);
            let described = Description::deck_page(&page.content, name, place, last).to_text();
            let served = sign::served(device, &described, &time);
            let fill = MAX_DESCRIPTION_BYTES.saturating_sub(served.len());
            body.push_str(&served);
            body.extend(std::iter::repeat_n('\n', fill));
        }
        Ok(Some(body))
    }

    pub(super) fn stored_deck(&self, device: &Device) -> Result<Option<State>> {
        Ok(self.data.read_slot_json(&device.id, DECK_FILE)?)
    }
}

fn view(device: &Device, state: State) -> Deck {
    Deck {
        device_id: device.id.clone(),
        set_at: clock::utc(state.set_at),
        pages: state.pages,
    }
}

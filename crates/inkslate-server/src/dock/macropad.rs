use std::collections::BTreeMap;

use inkslate_core::{
    Action, ActionLabel, ActionName, ActionRegistry, ActionStates, Device, DeviceId, KeyState,
    Taps, random_id,
};
use inkslate_render::{Description, Key, PageMark};
use serde::{Deserialize, Serialize};

use super::{Dock, Slot, is_damage, readable_or_logged, sha256_hex};
use crate::{Error, Result, clock};

/// The most keys a macropad may hold.
pub const MAX_KEYS: usize = 6;

const MACROPAD_FILE: &str = "macropad.json";

/// How long a page keeps its identity, in seconds. A press is taken for the
/// page of now and the one before it, so it is good for up to twice this.
const PAGE_SECONDS: u64 = 5 * 60;

/// The digits of a page's identity.
const PAGE_DIGITS: usize = 16;

/// What the host keeps for a reader's macropad.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    /// What the page's identity is derived from.
    page: String,
    keys: Vec<ActionName>,
}

/// A macropad as it is served now. An action holds its command, so this has
/// no `Debug` and never leaves the dock.
pub(super) struct Pad {
    page: String,
    pub(super) actions: Vec<Action>,
}

impl Pad {
    /// The identity of the page at `now`. It covers the keys that are left,
    /// for an action can be gone before its key is taken off.
    fn page_at(&self, now: u64) -> String {
        let mut source = format!("{}\n{}", self.page, now / PAGE_SECONDS);
        for action in &self.actions {
            source.push('\n');
            source.push_str(action.name.as_str());
        }
        let mut digits = sha256_hex(source.as_bytes());
        digits.truncate(PAGE_DIGITS);
        digits
    }

    /// Whether a press for `page` still counts at `now`.
    pub(super) fn takes(&self, page: &str, now: u64) -> bool {
        [now, now.saturating_sub(PAGE_SECONDS)]
            .iter()
            .any(|&at| self.page_at(at) == page)
    }
}

/// A change to a reader's macropad and to the states of actions, made whole
/// or not at all.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MacropadChange {
    /// The keys by the names of their actions, in order. An empty list clears
    /// the macropad, and `None` leaves it.
    pub keys: Option<Vec<ActionName>>,
    /// What actions now say, or that they say nothing.
    pub states: BTreeMap<ActionName, Option<KeyState>>,
}

/// A reader's macropad, and every action a key could be made of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Macropad {
    /// The reader.
    pub device_id: DeviceId,
    /// Its keys by the names of their actions, in order. Empty without a
    /// macropad.
    pub keys: Vec<ActionName>,
    /// Every action on the host.
    pub actions: Vec<ActionView>,
}

/// An action as others than the operator may see it: without its command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ActionView {
    /// The name a macropad is set with.
    pub name: ActionName,
    /// What its key is called.
    pub label: ActionLabel,
    /// How many taps send its press.
    pub taps: Taps,
    /// What its key says.
    pub state: Option<KeyState>,
    /// When a press was last taken, as an RFC 3339 UTC time.
    pub last_press: Option<String>,
    /// Whether a press runs something.
    pub has_command: bool,
}

impl Dock {
    /// A reader's macropad, or the primary's when none is named, and every
    /// action.
    ///
    /// # Errors
    ///
    /// [`Error::Core`] for an unknown device or unreadable records.
    pub fn macropad(&self, device: Option<&DeviceId>) -> Result<Macropad> {
        let devices = self.devices()?;
        self.macropad_of(devices.resolve(device)?)
    }

    /// Changes a reader's macropad, or the primary's when none is named, and
    /// the states of actions. Keys take the place of the layout in the
    /// reader's app. Its sleep frame, playlist, and deck stay as they are.
    ///
    /// # Errors
    ///
    /// [`Error::Macropad`] for more than [`MAX_KEYS`] keys, a key given
    /// twice, or a reader whose actions are off, and [`Error::Core`] for an
    /// unknown device or action, a state that cannot be set, or a storage
    /// failure. Everything then stays as it was.
    pub fn change_macropad(
        &self,
        device: Option<&DeviceId>,
        change: &MacropadChange,
    ) -> Result<Macropad> {
        let devices = self.devices()?;
        let slot = self.hold(&devices.resolve(device)?.id)?;
        if let Some(keys) = &change.keys {
            self.check_keys(&slot.device, keys, MAX_KEYS)?;
        }
        if change.states.is_empty() {
            self.keep_keys(&slot, change.keys.as_deref())?;
        } else {
            self.data.change_action_states(|states| {
                self.set_states(states, &change.states)?;
                self.keep_keys(&slot, change.keys.as_deref())
            })?;
        }
        self.macropad_of(&slot.device)
    }

    /// Removes a reader's macropad, damaged or not, so that its app shows the
    /// layout again. Returns whether there was one.
    ///
    /// # Errors
    ///
    /// [`Error::Core`] for an unknown device or a storage failure.
    pub fn clear_macropad(&self, device: Option<&DeviceId>) -> Result<bool> {
        let devices = self.devices()?;
        let slot = self.hold(&devices.resolve(device)?.id)?;
        let existed = match self.stored_macropad(&slot.device) {
            Err(e) if is_damage(&e) => true,
            stored => stored?.is_some(),
        };
        self.drop_macropad(&slot)?;
        Ok(existed)
    }

    /// Every action, without its command.
    ///
    /// # Errors
    ///
    /// [`Error::Core`] when the actions or their states cannot be read.
    pub fn actions(&self) -> Result<Vec<ActionView>> {
        let states = self.data.action_states()?;
        Ok(self
            .registry()?
            .iter()
            .map(|action| {
                let record = states.of(&action.name);
                ActionView {
                    name: action.name.clone(),
                    label: action.label.clone(),
                    taps: action.taps,
                    state: record.state(),
                    last_press: record.pressed_at().map(clock::utc),
                    has_command: action.command.is_some(),
                }
            })
            .collect())
    }

    /// Sets what an action's key says, or that it says nothing.
    ///
    /// # Errors
    ///
    /// [`Error::Core`] for an unknown action, a state that cannot be set, or
    /// a storage failure.
    pub fn set_action_state(&self, name: &ActionName, state: Option<KeyState>) -> Result<()> {
        let change = BTreeMap::from([(name.clone(), state)]);
        self.data
            .change_action_states(|states| self.set_states(states, &change))
    }

    /// Forgets the state of an action that was removed, and takes its key off
    /// every macropad and every page. For a removal, and before a name is used again, in case
    /// the last removal was cut short.
    ///
    /// # Errors
    ///
    /// [`Error::Macropad`] while the action is still there, and
    /// [`Error::Core`] while its command runs, or for a storage failure.
    pub fn forget_action(&self, name: &ActionName) -> Result<()> {
        if self.registry()?.find(name).is_some() {
            return Err(Error::Macropad(format!("{name} is still an action")));
        }
        self.data
            .change_action_states(|states| states.remove(name))?;
        for device in self.devices()?.iter() {
            let slot = match self.hold(&device.id) {
                Err(Error::Core(inkslate_core::Error::UnknownDevice(_))) => continue,
                held => held?,
            };
            self.drop_page_key(&slot, name)?;
            let Some(mut stored) = readable_or_logged(self.stored_macropad(device))? else {
                continue;
            };
            let before = stored.keys.len();
            stored.keys.retain(|key| key != name);
            if stored.keys.len() != before {
                self.keep_keys(&slot, Some(&stored.keys))?;
            }
        }
        Ok(())
    }

    /// The page of a reader's macropad, without the answer time and the tag.
    pub(super) fn macropad_page(&self, device: &Device) -> Result<Option<String>> {
        let Some(pad) = self.pad(device)? else {
            return Ok(None);
        };
        let (keys, mark) = self.keys_now(device, pad)?;
        Ok(Some(
            Description::macropad(&keys, device.orientation, mark).to_text(),
        ))
    }

    /// The keys of a page as they are now, and what ties a press to it.
    pub(super) fn keys_now(
        &self,
        device: &Device,
        pad: Pad,
    ) -> Result<(Vec<Key>, Option<PageMark>)> {
        let page = pad.page_at(self.now());
        let states = readable_or_logged(self.data.action_states().map(Some))?.unwrap_or_default();
        let keys: Vec<Key> = pad
            .actions
            .into_iter()
            .map(|action| Key {
                state: states.of(&action.name).state(),
                action: action.name,
                label: action.label,
                taps: action.taps,
            })
            .collect();
        let mark = match device.action_secret {
            Some(_) => Some(PageMark {
                id: page,
                count: self.count(&device.id)?,
            }),
            None => None,
        };
        Ok((keys, mark))
    }

    /// The keys a press may name: the macropad's, or else those of the
    /// layout last set.
    pub(super) fn pressable(&self, device: &Device) -> Result<Option<Pad>> {
        match self.pad(device)? {
            Some(pad) => Ok(Some(pad)),
            None => self.page_pad(device),
        }
    }

    /// A reader's macropad with the actions that are still there. `None` when
    /// it has none, or it cannot be read.
    fn pad(&self, device: &Device) -> Result<Option<Pad>> {
        let Some(Stored { page, keys }) = readable_or_logged(self.stored_macropad(device))? else {
            return Ok(None);
        };
        self.pad_of(page, &keys)
    }

    /// `keys` with the actions that are still there, for a page derived from
    /// `page`. `None` when none is.
    pub(super) fn pad_of(&self, page: String, keys: &[ActionName]) -> Result<Option<Pad>> {
        let registry = readable_or_logged(self.registry().map(Some))?.unwrap_or_default();
        let actions: Vec<Action> = keys
            .iter()
            .filter_map(|name| registry.find(name).cloned())
            .collect();
        if actions.is_empty() {
            return Ok(None);
        }
        Ok(Some(Pad { page, actions }))
    }

    pub(super) fn drop_macropad(&self, slot: &Slot) -> Result<()> {
        Ok(self.data.remove_slot_file(&slot.device.id, MACROPAD_FILE)?)
    }

    fn macropad_of(&self, device: &Device) -> Result<Macropad> {
        let actions = self.actions()?;
        let known = |name: &ActionName| actions.iter().any(|action| &action.name == name);
        let mut keys = self
            .stored_macropad(device)?
            .map(|stored| stored.keys)
            .unwrap_or_default();
        keys.retain(known);
        Ok(Macropad {
            device_id: device.id.clone(),
            keys,
            actions,
        })
    }

    /// Checks the keys of a page that may have `most` of them. None is fine.
    pub(super) fn check_keys(
        &self,
        device: &Device,
        keys: &[ActionName],
        most: usize,
    ) -> Result<()> {
        if keys.is_empty() {
            return Ok(());
        }
        if device.action_secret.is_none() {
            return Err(Error::Macropad(format!(
                "actions are off for {id}; turn them on with: inkslate device actions enable {id}",
                id = device.id
            )));
        }
        if keys.len() > most {
            return Err(Error::Macropad(format!(
                "give 1 to {most} keys, got {}",
                keys.len()
            )));
        }
        let registry = self.registry()?;
        for (index, name) in keys.iter().enumerate() {
            registry.get(name)?;
            if keys[..index].contains(name) {
                return Err(Error::Macropad(format!("{name} is given twice")));
            }
        }
        Ok(())
    }

    /// Stores a macropad as a new page, removes it for an empty list, and
    /// leaves it for `None`.
    fn keep_keys(&self, slot: &Slot, keys: Option<&[ActionName]>) -> Result<()> {
        match keys {
            None => Ok(()),
            Some([]) => self.drop_macropad(slot),
            Some(keys) => {
                let stored = Stored {
                    page: random_id()?,
                    keys: keys.to_vec(),
                };
                Ok(self
                    .data
                    .write_slot_json(&slot.device.id, MACROPAD_FILE, &stored)?)
            }
        }
    }

    /// Sets states inside a change to them. The actions are read here, so that
    /// one removed meanwhile is either refused or forgotten after this.
    fn set_states(
        &self,
        states: &mut ActionStates,
        change: &BTreeMap<ActionName, Option<KeyState>>,
    ) -> Result<()> {
        let registry = self.registry()?;
        for (name, state) in change {
            registry.get(name)?;
            states.set(name, state.clone())?;
        }
        Ok(())
    }

    pub(super) fn registry(&self) -> Result<ActionRegistry> {
        Ok(ActionRegistry::load(&self.data.actions_file())?)
    }

    fn stored_macropad(&self, device: &Device) -> Result<Option<Stored>> {
        Ok(self.data.read_slot_json(&device.id, MACROPAD_FILE)?)
    }
}

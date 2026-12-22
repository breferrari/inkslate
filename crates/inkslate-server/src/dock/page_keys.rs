use inkslate_core::{ActionName, Device};
use inkslate_render::{Layout, is_current};

use super::macropad::Pad;
use super::{Dock, SCREEN_FILE, Slot, readable_or_logged};
use crate::Result;

/// What the last line of a stored description starts with when its page has
/// keys. It never leaves the host.
const KEYS: &str = "keys";

/// A description as it is stored: with the names of its page's keys, so that
/// one file holds both and is replaced in one step.
pub(super) fn stored(text: &str, keys: &[ActionName]) -> String {
    let mut stored = text.to_owned();
    if !keys.is_empty() {
        stored.push_str(KEYS);
        for key in keys {
            stored.push(' ');
            stored.push_str(key.as_str());
        }
        stored.push('\n');
    }
    stored
}

/// The description and the keys of a stored text.
fn split(stored: &str) -> (&str, Vec<ActionName>) {
    let end = stored.trim_end_matches('\n');
    let at = end.rfind('\n').map_or(0, |at| at + 1);
    let mut words = end[at..].split(' ');
    if words.next() != Some(KEYS) {
        return (stored, Vec::new());
    }
    let keys = words.filter_map(|name| ActionName::new(name).ok());
    (&stored[..at], keys.collect())
}

impl Dock {
    /// The description of the layout last set, and its keys. `None` when
    /// nothing is set, an image is, or an earlier version wrote it.
    pub(super) fn stored_page(&self, device: &Device) -> Result<Option<(String, Vec<ActionName>)>> {
        let stored = self.data.read_slot_file(&device.id, SCREEN_FILE)?;
        Ok(stored
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .filter(|text| is_current(text))
            .map(|text| {
                let (page, keys) = split(&text);
                (page.to_owned(), keys)
            }))
    }

    /// The keys of the layout last set, with the actions that are still
    /// there. Its content is what its identity is derived from.
    pub(super) fn page_pad(&self, device: &Device) -> Result<Option<Pad>> {
        match self.stored_page(device)? {
            Some((text, keys)) if !keys.is_empty() => self.pad_of(text, &keys),
            _ => Ok(None),
        }
    }

    /// Takes the key of a removed action off a reader's page and off the
    /// entries of its playlist.
    pub(super) fn drop_page_key(&self, slot: &Slot, name: &ActionName) -> Result<()> {
        let device = &slot.device;
        if let Some((text, mut keys)) = self.stored_page(device)?
            && keys.contains(name)
        {
            keys.retain(|key| key != name);
            let text = stored(&text, &keys);
            self.data
                .write_slot_file(&device.id, SCREEN_FILE, text.as_bytes())?;
        }
        if let Some(mut playlist) = readable_or_logged(self.load(device))? {
            let mut changed = false;
            for layout in playlist.layouts_mut() {
                if let Layout::Media(payload) = layout {
                    let before = payload.keys.len();
                    payload.keys.retain(|key| key != name);
                    changed |= payload.keys.len() != before;
                }
            }
            if changed {
                self.save(slot, &playlist)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_stored_and_split() {
        let text = "inkslate 3\nband NOW PLAYING\ntext bold keys lamp\n";
        let keys = ["prev", "next"].map(|name| ActionName::new(name).unwrap());
        let kept = stored(text, &keys);
        assert!(kept.ends_with("\nkeys prev next\n"));
        assert_eq!(split(&kept), (text, keys.to_vec()));
        assert_eq!(split(&stored(text, &[])), (text, Vec::new()));
        assert_eq!(split(""), ("", Vec::new()));
    }
}

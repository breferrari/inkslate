use inkslate_core::{Device, DeviceId};
use serde::{Deserialize, Serialize};

use super::{Dock, Slot, is_damage};
use crate::{Result, clock};

const COUNT_FILE: &str = "count.json";

/// The highest press counter accepted for a reader, whatever page the press
/// was for.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    count: u64,
}

impl Dock {
    /// A reader's press counter: the one stored, or the one an approval of an
    /// earlier version holds.
    pub(super) fn count(&self, id: &DeviceId) -> Result<u64> {
        match self.data.read_slot_json::<Stored>(id, COUNT_FILE)? {
            Some(stored) => Ok(stored.count),
            None => self.count_of_old(id),
        }
    }

    /// As [`Dock::count`], and stored, so that nothing that happens to an
    /// approval changes it.
    pub(super) fn settle_count(&self, slot: &Slot) -> Result<u64> {
        let id = &slot.device.id;
        let count = match self.data.read_slot_json::<Stored>(id, COUNT_FILE) {
            Ok(Some(stored)) => return Ok(stored.count),
            Ok(None) => self.count_of_old(id),
            Err(e) => Err(e.into()),
        };
        let count = match count {
            // Counters go up by one a press, so the clock is above every one
            // the lost record could have held.
            Err(e) if is_damage(&e) => clock::unix_now(),
            count => count?,
        };
        self.keep_count(slot, count)?;
        Ok(count)
    }

    /// Replaces a counter that cannot be read, so that the next page carries
    /// one a press can go on from. Takes the slot for that.
    pub(super) fn mend_count(&self, device: &Device) -> Result<()> {
        match self.count(&device.id) {
            Err(e) if is_damage(&e) => {
                let slot = self.hold(&device.id)?;
                self.settle_count(&slot).map(|_| ())
            }
            count => count.map(|_| ()),
        }
    }

    pub(super) fn keep_count(&self, slot: &Slot, count: u64) -> Result<()> {
        Ok(self
            .data
            .write_slot_json(&slot.device.id, COUNT_FILE, &Stored { count })?)
    }
}

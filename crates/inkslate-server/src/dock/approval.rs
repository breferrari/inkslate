use inkslate_core::{Approval, ApprovalState, Device, DeviceId, NewApproval};
use inkslate_render::{ACTION_APPROVE, ACTION_REJECT, Description, PageMark};
use serde::{Deserialize, Serialize};

use super::press::{Press, Pressed};
use super::{Dock, Slot, is_damage, readable_or_logged};
use crate::{Error, Result, clock, sign};

const APPROVAL_FILE: &str = "approval.json";
const WAITING_FILE: &str = "waiting.bmp";

/// What the host keeps for a reader's approval.
#[derive(Serialize, Deserialize)]
pub(super) struct Held {
    pub(super) approval: Approval,
    /// The reader's press counter, in a record from before it had a file of
    /// its own.
    #[serde(default, skip_serializing)]
    count: Option<u64>,
}

/// Where an approval stands, as its asker reads it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Outcome {
    /// The reader it was asked on.
    pub device_id: DeviceId,
    /// The approval's id.
    pub id: String,
    /// What was asked.
    pub question: String,
    /// Pending, approved, rejected, withdrawn, or expired.
    pub state: ApprovalState,
    /// When it reached that state, as an RFC 3339 UTC time.
    pub at: String,
    /// When a pending approval expires, as an RFC 3339 UTC time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
}

impl Dock {
    /// Asks the owner for a decision on a reader, or on the primary when
    /// none is named. The request takes the reader's screen and sleep frame
    /// until it is answered, withdrawn, or past its time limit.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Approval`] when one is already pending or the reader
    /// has actions off, and [`crate::Error::Core`] for an unknown device, a
    /// request over its limits, or a storage failure.
    pub fn ask(&self, device: Option<&DeviceId>, new: NewApproval) -> Result<Outcome> {
        let devices = self.devices()?;
        let slot = self.hold(&devices.resolve(device)?.id)?;
        let device = &slot.device;
        if device.action_secret.is_none() {
            return Err(Error::Approval(format!(
                "actions are off for {id}; turn them on with: inkslate device actions enable {id}",
                id = device.id
            )));
        }
        let now = clock::unix_now();
        match self.stored(&device.id) {
            Ok(Some(held)) if held.approval.is_pending(now) => {
                return Err(Error::Approval(format!(
                    "{} already has a pending approval; wait for its answer or withdraw it",
                    device.id
                )));
            }
            Err(e) if !is_damage(&e) => return Err(e),
            _ => {}
        }
        let approval = Approval::ask(new, now)?;
        let frame =
            self.renderer
                .waiting(&approval, &clock::hour_minute(now), &self.target(device)?)?;
        self.data
            .write_slot_file(&device.id, WAITING_FILE, &frame.bmp)?;
        let held = Held {
            approval,
            count: None,
        };
        self.keep(&slot, &held)?;
        Ok(outcome(device, &held.approval, now))
    }

    /// The last approval asked on a reader, or on the primary when none is
    /// named, and where it stands. `None` when none was ever asked. With an
    /// `id`, only that approval's outcome is given.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Approval`] when `id` is not the approval the reader
    /// holds, and [`crate::Error::Core`] for an unknown device, a damaged
    /// record, or a storage failure.
    pub fn approval(&self, device: Option<&DeviceId>, id: Option<&str>) -> Result<Option<Outcome>> {
        let devices = self.devices()?;
        let device = devices.resolve(device)?;
        let last = self.last_outcome(device)?;
        match (&last, id) {
            (Some(last), _) => expect_id(device, &last.id, id)?,
            (None, Some(id)) => {
                return Err(Error::Approval(format!(
                    "no approval has been asked on {}, so {id} is not one of its",
                    device.id
                )));
            }
            (None, None) => {}
        }
        Ok(last)
    }

    /// Where the last approval asked on a reader stands.
    pub(super) fn last_outcome(&self, device: &Device) -> Result<Option<Outcome>> {
        let held = self.stored(&device.id)?;
        Ok(held.map(|held| outcome(device, &held.approval, clock::unix_now())))
    }

    /// Takes back a reader's pending approval, or the primary's when none is
    /// named. The reader shows what it showed before. With an `id`, only that
    /// approval is taken back.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Approval`] when none is pending or the reader holds
    /// another approval than `id`, and
    /// [`crate::Error::Core`] for an unknown device or a storage failure.
    pub fn withdraw(&self, device: Option<&DeviceId>, id: Option<&str>) -> Result<Outcome> {
        let devices = self.devices()?;
        let slot = self.hold(&devices.resolve(device)?.id)?;
        let device = &slot.device;
        let now = clock::unix_now();
        let Some(mut held) = self.held(&device.id)? else {
            return Err(Error::Approval(format!(
                "{} has no pending approval",
                device.id
            )));
        };
        expect_id(device, held.approval.id(), id)?;
        let (state, at) = held.approval.state(now);
        if state != ApprovalState::Pending {
            return Err(Error::Approval(format!(
                "{} has no pending approval; {} is {} since {}",
                device.id,
                held.approval.id(),
                state.name(),
                clock::utc(at)
            )));
        }
        held.approval.settle(ApprovalState::Withdrawn, now)?;
        self.keep(&slot, &held)?;
        Ok(outcome(device, &held.approval, now))
    }

    /// Takes a fresh press for a reader's pending approval, and gives the page
    /// that says what was decided.
    pub(super) fn decide(
        &self,
        slot: &Slot,
        mut held: Held,
        press: &Press<'_>,
        now: u64,
    ) -> Result<Pressed> {
        let state = match press.action {
            ACTION_APPROVE => ApprovalState::Approved,
            ACTION_REJECT => ApprovalState::Rejected,
            _ => return Ok(Pressed::Refused),
        };
        held.approval.settle(state, now)?;
        self.keep_count(slot, press.count)?;
        self.keep(slot, &held)?;
        let time = clock::hour_minute(now);
        let decided = Description::approval(&held.approval, state, &time, None).to_text();
        let page = sign::served(&slot.device, &decided, &time);
        Ok(Pressed::Accepted(Some(page)))
    }

    /// The page of a reader's pending approval, as it is stored: without the
    /// answer time and the tag.
    pub(super) fn waiting_page(&self, device: &Device) -> Result<Option<String>> {
        let now = clock::unix_now();
        let Some(held) = self.pending(&device.id, now)? else {
            return Ok(None);
        };
        let count = self.count(&device.id)?;
        let mark = device.action_secret.as_ref().map(|_| PageMark {
            id: held.approval.id().to_owned(),
            count,
        });
        let (_, asked_at) = held.approval.state(now);
        let page = Description::approval(
            &held.approval,
            ApprovalState::Pending,
            &clock::hour_minute(asked_at),
            mark,
        );
        Ok(Some(page.to_text()))
    }

    /// The sleep frame of a reader's pending approval.
    pub(super) fn waiting_frame(&self, device: &Device) -> Result<Option<Vec<u8>>> {
        if self.pending(&device.id, clock::unix_now())?.is_none() {
            return Ok(None);
        }
        Ok(self.data.read_slot_file(&device.id, WAITING_FILE)?)
    }

    /// A reader's approval, or `None` without one that can be read. A damaged
    /// record is logged and set aside, so the reader keeps its screen.
    fn held(&self, id: &DeviceId) -> Result<Option<Held>> {
        readable_or_logged(self.stored(id))
    }

    /// A reader's approval while it waits for its answer. It is on top of
    /// whatever else the reader shows.
    pub(super) fn pending(&self, id: &DeviceId, now: u64) -> Result<Option<Held>> {
        Ok(self.held(id)?.filter(|held| held.approval.is_pending(now)))
    }

    fn stored(&self, id: &DeviceId) -> Result<Option<Held>> {
        Ok(self.data.read_slot_json(id, APPROVAL_FILE)?)
    }

    /// The press counter in a reader's approval of an earlier version.
    pub(super) fn count_of_old(&self, id: &DeviceId) -> Result<u64> {
        Ok(self.stored(id)?.and_then(|held| held.count).unwrap_or(0))
    }

    /// Stores a reader's approval. The counter is settled first, for the
    /// record this replaces can be the only one that holds it.
    fn keep(&self, slot: &Slot, held: &Held) -> Result<()> {
        self.settle_count(slot)?;
        Ok(self
            .data
            .write_slot_json(&slot.device.id, APPROVAL_FILE, held)?)
    }
}

/// Refuses when `id` names another approval than the one the reader holds.
fn expect_id(device: &Device, held: &str, id: Option<&str>) -> Result<()> {
    match id {
        Some(id) if id != held => Err(Error::Approval(format!(
            "{} no longer holds approval {id}; do not take it as approved",
            device.id
        ))),
        _ => Ok(()),
    }
}

fn outcome(device: &Device, approval: &Approval, now: u64) -> Outcome {
    let (state, at) = approval.state(now);
    Outcome {
        device_id: device.id.clone(),
        id: approval.id().to_owned(),
        question: approval.question().to_owned(),
        state,
        at: clock::utc(at),
        expires_at: (state == ApprovalState::Pending).then(|| clock::utc(approval.expires_at())),
    }
}

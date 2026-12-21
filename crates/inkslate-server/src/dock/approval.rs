use inkslate_core::{Approval, ApprovalState, Device, DeviceId, NewApproval};
use inkslate_render::{ACTION_APPROVE, ACTION_REJECT, Description, PageMark};
use serde::{Deserialize, Serialize};

use super::{Dock, Slot, is_damage};
use crate::sign::{self, TAG_DIGITS};
use crate::{Error, Result, clock};

const APPROVAL_FILE: &str = "approval.json";
const WAITING_FILE: &str = "waiting.bmp";

/// The first line of a press: the format's name and version.
const PRESS_VERSION: &str = "press 1";

/// What the host keeps for a reader's approval. `count` is the highest
/// press counter accepted for the reader, and outlives the approval.
#[derive(Serialize, Deserialize)]
struct Held {
    approval: Approval,
    count: u64,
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

/// What the action route answers a press.
#[derive(Debug)]
pub(crate) enum Pressed {
    /// An unknown reader, a wrong token, or a reader with actions off.
    Denied,
    /// A body that cannot be read, a wrong signature, or an action the page
    /// does not have.
    Refused,
    /// A press for a page that is no longer the reader's, with the page as
    /// it now is.
    Stale(Option<String>),
    /// The press was taken. The page that says so.
    Accepted(String),
}

/// A press as the reader sent it.
struct Press<'a> {
    page: &'a str,
    action: &'a str,
    count: u64,
    signed: &'a [u8],
    mac: &'a str,
}

impl<'a> Press<'a> {
    /// Reads the five lines of a press. `None` for anything else.
    fn read(body: &'a [u8]) -> Option<Self> {
        let text = std::str::from_utf8(body).ok()?;
        let mac_at = text.len().checked_sub("mac \n".len() + TAG_DIGITS)?;
        let (signed, last) = text.split_at_checked(mac_at)?;
        let mac = last.strip_prefix("mac ")?.strip_suffix('\n')?;
        let mut lines = signed.strip_suffix('\n')?.split('\n');
        if lines.next()? != PRESS_VERSION {
            return None;
        }
        let page = lines.next()?.strip_prefix("page ")?;
        let action = lines.next()?.strip_prefix("action ")?;
        let count = lines.next()?.strip_prefix("count ")?;
        let plain = count.bytes().all(|digit| digit.is_ascii_digit());
        if lines.next().is_some() || !plain {
            return None;
        }
        Some(Self {
            page,
            action,
            count: count.parse().ok()?,
            signed: signed.as_bytes(),
            mac,
        })
    }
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
        let count = match self.stored(&device.id) {
            Ok(None) => 0,
            Ok(Some(held)) if held.approval.is_pending(now) => {
                return Err(Error::Approval(format!(
                    "{} already has a pending approval; wait for its answer or withdraw it",
                    device.id
                )));
            }
            Ok(Some(held)) => held.count,
            // Counters go up by one a press, so the clock is above every one
            // the lost record could have held.
            Err(e) if is_damage(&e) => now,
            Err(e) => return Err(e),
        };
        let approval = Approval::ask(new, now)?;
        let frame =
            self.renderer
                .waiting(&approval, &clock::hour_minute(now), &self.target(device)?)?;
        self.data
            .write_slot_file(&device.id, WAITING_FILE, &frame.bmp)?;
        let held = Held { approval, count };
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

    /// Takes a press from the reader named `device_id`, if `token` is its
    /// pull token and the press is signed with its action secret.
    pub(crate) fn press(&self, device_id: &str, token: &str, body: &[u8]) -> Result<Pressed> {
        let devices = self.devices()?;
        let Some(device) = devices.authenticate(device_id, token) else {
            return Ok(Pressed::Denied);
        };
        let lock = self.data.lock_slot(&device.id)?;
        // The token and the secret may have been replaced during the wait.
        let devices = self.devices()?;
        let Some(device) = devices.authenticate(device_id, token) else {
            return Ok(Pressed::Denied);
        };
        let slot = Slot {
            device: device.clone(),
            _lock: lock,
        };
        let Some(secret) = &device.action_secret else {
            return Ok(Pressed::Denied);
        };
        let Some(press) = Press::read(body) else {
            return Ok(Pressed::Refused);
        };
        if !sign::verifies(secret, press.signed, press.mac) {
            return Ok(Pressed::Refused);
        }
        let now = clock::unix_now();
        let Some(mut held) = self.held(&device.id)?.filter(|held| {
            held.approval.id() == press.page
                && press.count > held.count
                && held.approval.is_pending(now)
        }) else {
            return Ok(Pressed::Stale(self.screen_now(device)?));
        };
        let state = match press.action {
            ACTION_APPROVE => ApprovalState::Approved,
            ACTION_REJECT => ApprovalState::Rejected,
            _ => return Ok(Pressed::Refused),
        };
        held.approval.settle(state, now)?;
        held.count = press.count;
        self.keep(&slot, &held)?;
        let decided =
            Description::approval(&held.approval, state, &clock::hour_minute(now), None).to_text();
        Ok(Pressed::Accepted(served(device, &decided)))
    }

    /// The page of a reader's pending approval, as it is stored: without the
    /// answer time and the tag.
    pub(super) fn waiting_page(&self, device: &Device) -> Result<Option<String>> {
        let now = clock::unix_now();
        let Some(held) = self
            .held(&device.id)?
            .filter(|held| held.approval.is_pending(now))
        else {
            return Ok(None);
        };
        let mark = device.action_secret.as_ref().map(|_| PageMark {
            id: held.approval.id().to_owned(),
            count: held.count,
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
        let now = clock::unix_now();
        let pending = self
            .held(&device.id)?
            .is_some_and(|held| held.approval.is_pending(now));
        if !pending {
            return Ok(None);
        }
        Ok(self.data.read_slot_file(&device.id, WAITING_FILE)?)
    }

    /// A reader's approval, or `None` without one that can be read. A damaged
    /// record is logged and set aside, so the reader keeps its screen.
    fn held(&self, id: &DeviceId) -> Result<Option<Held>> {
        match self.stored(id) {
            Err(e) if is_damage(&e) => {
                eprintln!("error: {e}");
                Ok(None)
            }
            stored => stored,
        }
    }

    fn stored(&self, id: &DeviceId) -> Result<Option<Held>> {
        Ok(self.data.read_slot_json(id, APPROVAL_FILE)?)
    }

    fn keep(&self, slot: &Slot, held: &Held) -> Result<()> {
        let text = serde_json::to_vec_pretty(held)
            .map_err(|e| Error::Approval(format!("the approval cannot be stored: {e}")))?;
        Ok(self
            .data
            .write_slot_file(&slot.device.id, APPROVAL_FILE, &text)?)
    }
}

/// A stored description as a reader gets it: with the time of the answer,
/// and with a tag when the reader has an action secret.
pub(super) fn served(device: &Device, stored: &str) -> String {
    let mut text = format!("{stored}now {}\n", clock::answer_time());
    let tag = device
        .action_secret
        .as_ref()
        .and_then(|secret| sign::tag(secret, text.as_bytes()));
    if let Some(tag) = tag {
        text.push_str("tag ");
        text.push_str(&tag);
        text.push('\n');
    }
    text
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

#[cfg(test)]
mod tests {
    use super::*;

    const MAC: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    fn body(lines: &str) -> String {
        format!("{lines}mac {MAC}\n")
    }

    #[test]
    fn press_read() {
        let text = body("press 1\npage 9f2c41d07a3be518\naction approve\ncount 42\n");
        let press = Press::read(text.as_bytes()).unwrap();
        assert_eq!(press.page, "9f2c41d07a3be518");
        assert_eq!(press.action, "approve");
        assert_eq!(press.count, 42);
        assert_eq!(press.mac, MAC);
        assert_eq!(
            press.signed,
            b"press 1\npage 9f2c41d07a3be518\naction approve\ncount 42\n"
        );
    }

    #[test]
    fn other_bodies_refused() {
        for lines in [
            "press 2\npage a\naction approve\ncount 1\n",
            "page a\naction approve\ncount 1\n",
            "press 1\npage a\naction approve\n",
            "press 1\npage a\naction approve\ncount +1\n",
            "press 1\npage a\naction approve\ncount 1\nextra 1\n",
            "press 1\naction approve\npage a\ncount 1\n",
            "press 1\r\npage a\r\naction approve\r\ncount 1\r\n",
        ] {
            assert!(Press::read(body(lines).as_bytes()).is_none(), "{lines:?}");
        }
        let whole = body("press 1\npage a\naction approve\ncount 1\n");
        assert!(Press::read(whole.trim_end().as_bytes()).is_none());
        assert!(Press::read(&whole.as_bytes()[..whole.len() - 3]).is_none());
        assert!(Press::read(b"").is_none());
        assert!(Press::read(&[0xff; 80]).is_none());
    }
}

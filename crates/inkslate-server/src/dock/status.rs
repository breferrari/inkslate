use inkslate_core::{ApprovalState, DeviceId, FrameMeta, Orientation, PullRecord};
use serde::Serialize;

use super::{Dock, Outcome, Playlist, playlist, readable};
use crate::Result;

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
    /// The stored frame. `None` when the reader would get the placeholder, or
    /// when `problems` says why the frame is not known.
    pub frame: Option<FrameMeta>,
    /// Its most recent authenticated pull of a frame.
    pub last_pull: Option<PullRecord>,
    /// Its most recent authenticated pull of the screen's description.
    pub last_screen_pull: Option<PullRecord>,
    /// Its playlist, when one is set.
    pub playlist: Option<Playlist>,
    /// How many pages of its deck follow its own screen, when one is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deck_pages: Option<usize>,
    /// The last approval asked on it, when one was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approval: Option<Outcome>,
    /// The stored records that are damaged or do not match, each with the
    /// reason. What they held is left out above.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub problems: Vec<String>,
}

impl Status {
    /// Whether an approval waits for its answer on this reader.
    #[must_use]
    pub fn approval_pending(&self) -> bool {
        self.approval
            .as_ref()
            .is_some_and(|approval| approval.state == ApprovalState::Pending)
    }
}

impl Dock {
    /// What a reader, or the primary when none is named, will show next and
    /// when it last pulled.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Core`] for an unknown device or unreadable records.
    pub fn status(&self, device: Option<&DeviceId>) -> Result<Status> {
        let devices = self.devices()?;
        let slot = self.hold(&devices.resolve(device)?.id)?;
        let device = &slot.device;
        let mut problems = Vec::new();
        let frame = self.frame_meta(&slot, &mut problems)?;
        let last_pull = readable(self.data.read_pull(&device.id), &mut problems)?;
        let last_screen_pull = readable(self.data.read_screen_pull(&device.id), &mut problems)?;
        let playlist = readable(self.load(device), &mut problems)?
            .map(|state| playlist::view(device, &state, frame.clone()));
        let deck_pages =
            readable(self.stored_deck(device), &mut problems)?.map(|deck| deck.pages.len());
        let approval = readable(self.last_outcome(device), &mut problems)?;
        Ok(Status {
            device_id: device.id.clone(),
            profile_id: device.profile_id.clone(),
            panel_variant: device.panel_variant.clone(),
            orientation: device.orientation,
            is_primary: device.is_primary,
            frame,
            last_pull,
            last_screen_pull,
            playlist,
            deck_pages,
            approval,
            problems,
        })
    }
}

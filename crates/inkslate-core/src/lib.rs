//! The shared model behind inkslate: hardware profiles, registered devices,
//! gray-level tables, and the host data directory.
//!
//! Sizes and panel details always come from a [`DeviceProfile`] and the
//! [`Device`] registered against it. Nothing here assumes one reader model.

mod action;
mod approval;
mod atomic;
mod device;
mod error;
mod folder;
mod frame;
mod gray;
mod hex;
mod id;
mod lock;
mod orientation;
mod profile;
mod random;
mod secret;
mod store;
mod token;

pub use action::{
    Action, ActionCommand, ActionLabel, ActionName, ActionRecord, ActionRegistry, ActionStates,
    Ended, KeyState, RunId, Taps,
};
pub use approval::{Approval, ApprovalState, DEFAULT_LIMIT_SECS, MAX_LIMIT_SECS, NewApproval};
pub use device::{Device, DeviceRegistry, NewDevice, UNKNOWN_PANEL};
pub use error::{Error, Result};
pub use frame::{FrameMeta, PullOutcome, PullRecord};
pub use gray::{EVEN_LEVELS, GrayLevels, reference_levels};
pub use hex::hex;
pub use id::DeviceId;
pub use lock::DataLock;
pub use orientation::Orientation;
pub use profile::{
    DeviceProfile, Inputs, Mcu, Orientations, PowerDetect, ProfileRegistry, Size,
    VerificationStatus,
};
pub use random::random_id;
pub use secret::ActionSecret;
pub use store::DataDir;
pub use token::PullToken;

//! The shared model behind inkslate: hardware profiles, registered devices,
//! gray-level tables, and the host data directory.
//!
//! Sizes and panel details always come from a [`DeviceProfile`] and the
//! [`Device`] registered against it. Nothing here assumes one reader model.

mod atomic;
mod device;
mod error;
mod frame;
mod gray;
mod id;
mod orientation;
mod profile;
mod store;
mod token;

pub use device::{Device, DeviceRegistry, NewDevice, UNKNOWN_PANEL};
pub use error::{Error, Result};
pub use frame::{FrameMeta, PullOutcome, PullRecord};
pub use gray::{EVEN_LEVELS, GrayLevels, reference_levels};
pub use id::DeviceId;
pub use orientation::Orientation;
pub use profile::{
    DeviceProfile, Inputs, Mcu, Orientations, PowerDetect, ProfileRegistry, Size,
    VerificationStatus,
};
pub use store::DataDir;
pub use token::PullToken;

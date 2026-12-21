use inkslate_core::{DataDir, DeviceRegistry, ProfileRegistry};

use crate::Result;

/// The state every command works on: the data directory and the known profiles.
pub(crate) struct Host {
    pub(crate) data: DataDir,
    pub(crate) profiles: ProfileRegistry,
}

impl Host {
    pub(crate) fn from_env() -> Result<Self> {
        Ok(Self {
            data: DataDir::from_env()?,
            profiles: ProfileRegistry::builtin()?,
        })
    }

    pub(crate) fn devices(&self) -> Result<DeviceRegistry> {
        Ok(DeviceRegistry::load(
            &self.data.devices_file(),
            &self.profiles,
        )?)
    }

    pub(crate) fn save(&self, devices: &DeviceRegistry) -> Result<()> {
        Ok(devices.save(&self.data.devices_file())?)
    }
}

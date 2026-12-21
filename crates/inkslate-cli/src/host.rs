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

    /// Changes the devices file, held against every other change until the
    /// result is saved. Nothing is saved when `change` fails.
    pub(crate) fn change_devices<T>(
        &self,
        change: impl FnOnce(&mut DeviceRegistry) -> Result<T>,
    ) -> Result<T> {
        let _lock = self.data.lock_devices()?;
        let mut devices = self.devices()?;
        let changed = change(&mut devices)?;
        devices.save(&self.data.devices_file())?;
        Ok(changed)
    }
}

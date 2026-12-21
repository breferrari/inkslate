use inkslate_core::{DataDir, Device, DeviceId, DeviceRegistry, FrameMeta, ProfileRegistry};
use inkslate_render::{Content, Dither, Layout, Renderer, Target};
use sha2::{Digest, Sha256};

use crate::{Result, clock};

const GRAY4: &str = "gray4";

/// The dock's operations, shared by the CLI and the listeners.
///
/// It keeps no device state in memory. Every call reads the devices file, so
/// a token rotated from the CLI takes effect on a running server at once.
#[derive(Debug)]
pub struct Dock {
    data: DataDir,
    profiles: ProfileRegistry,
    renderer: Renderer,
}

/// A frame as the pull listener serves it.
#[derive(Debug)]
pub(crate) struct ServedFrame {
    pub(crate) bmp: Vec<u8>,
    pub(crate) hash: String,
    pub(crate) device: Device,
    /// `None` for the placeholder served before any content is set.
    pub(crate) rendered_at: Option<String>,
}

impl Dock {
    /// Opens the dock on a data directory.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Core`] for broken built-in profiles, and
    /// [`crate::Error::Render`] if the bundled fonts cannot be loaded.
    pub fn open(data: DataDir) -> Result<Self> {
        Ok(Self {
            data,
            profiles: ProfileRegistry::builtin()?,
            renderer: Renderer::new()?,
        })
    }

    /// The registered readers, read from the devices file.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Core`] when the file cannot be read or is invalid.
    pub fn devices(&self) -> Result<DeviceRegistry> {
        Ok(DeviceRegistry::load(
            &self.data.devices_file(),
            &self.profiles,
        )?)
    }

    /// Renders a layout for a reader, or for the primary when none is named,
    /// and stores the frame for its next pull.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Core`] for an unknown device or a storage failure, and
    /// [`crate::Error::Render`] for content the layout rejects.
    pub fn set_layout(&self, device: Option<&DeviceId>, layout: Layout) -> Result<FrameMeta> {
        let devices = self.devices()?;
        let device = devices.resolve(device)?;
        let now = clock::now();
        let content = Content {
            layout,
            stamp: Some(now.stamp),
        };
        let frame = self
            .renderer
            .render(&content, &self.target(device)?, Dither::Ordered)?;

        let meta = FrameMeta {
            device_id: device.id.clone(),
            profile_id: device.profile_id.clone(),
            layout: content.layout.name().to_owned(),
            orientation: device.orientation,
            mode: GRAY4.to_owned(),
            panel_variant: device.panel_variant.clone(),
            width: frame.size.width,
            height: frame.size.height,
            hash: sha256_hex(&frame.bmp),
            rendered_at: now.utc.clone(),
            data_updated_at: now.utc,
            show_stamp: true,
        };
        self.data.write_frame(&device.id, &frame.bmp)?;
        self.data.write_frame_meta(&meta)?;
        Ok(meta)
    }

    /// The frame for the reader named `device_id`, if `token` is its pull
    /// token. `None` covers both an unknown reader and a wrong token.
    pub(crate) fn pull(&self, device_id: &str, token: &str) -> Result<Option<ServedFrame>> {
        let devices = self.devices()?;
        let Some(device) = devices.authenticate(device_id, token) else {
            return Ok(None);
        };
        let (bmp, rendered_at) = match self.data.read_frame(&device.id)? {
            Some(bmp) => {
                let meta = self.data.read_frame_meta(&device.id)?;
                (bmp, meta.map(|meta| meta.rendered_at))
            }
            None => (self.renderer.placeholder(&self.target(device)?)?.bmp, None),
        };
        Ok(Some(ServedFrame {
            hash: sha256_hex(&bmp),
            bmp,
            device: device.clone(),
            rendered_at,
        }))
    }

    fn target(&self, device: &Device) -> Result<Target> {
        let profile = self.profiles.get(&device.profile_id)?;
        Ok(Target::for_device(device, profile))
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}

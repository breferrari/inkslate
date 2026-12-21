use inkslate_core::{Device, DeviceProfile, GrayLevels, Orientation, Size};

use crate::quantize::quantize;
use crate::{Canvas, Error, Mode, Output, Result, encode_1bit, encode_2bit};

/// The quarter turn applied to a composed image before it is served.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rotation {
    /// Served as composed.
    None,
    /// Turned 90° clockwise.
    Clockwise,
    /// Turned 90° counter-clockwise.
    CounterClockwise,
}

/// Everything about one reader that shapes its frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    /// The size layouts are composed at.
    pub layout_size: Size,
    /// How the composed image is turned to reach the served size.
    pub rotation: Rotation,
    /// The grays the panel shows, for dithering images.
    pub levels: GrayLevels,
}

impl Target {
    /// The target for a registered reader.
    ///
    /// The image is turned only when the layout size differs from the
    /// sleep-screen size. A reader turned clockwise needs its image turned
    /// counter-clockwise to read upright, and the reverse.
    #[must_use]
    pub fn for_device(device: &Device, profile: &DeviceProfile) -> Self {
        let layout_size = device.layout_size(profile);
        let rotation = if layout_size == profile.sleep_screen_size {
            Rotation::None
        } else if device.orientation == Orientation::LandscapeCw {
            Rotation::CounterClockwise
        } else {
            Rotation::Clockwise
        };
        Self {
            layout_size,
            rotation,
            levels: device.dither_levels(),
        }
    }

    /// The size of the served BMP, which is the reader's sleep-screen size.
    #[must_use]
    pub fn served_size(&self) -> Size {
        match self.rotation {
            Rotation::None => self.layout_size,
            Rotation::Clockwise | Rotation::CounterClockwise => self.layout_size.rotated(),
        }
    }
}

/// A finished frame, ready to store and serve.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// The size of the BMP.
    pub size: Size,
    /// The gray depth it was encoded at.
    pub mode: Mode,
    /// The BMP file: 2-bit, or 1-bit in [`Mode::Mono1`].
    pub bmp: Vec<u8>,
}

impl Frame {
    /// Reduces a composed canvas to the frame's levels, turns it, and encodes it.
    ///
    /// # Errors
    ///
    /// [`Error::CanvasSize`] when the canvas was not composed at the target's
    /// layout size, and [`Error::Encode`] when the BMP cannot be written.
    pub fn from_canvas(canvas: &Canvas, target: &Target, output: Output) -> Result<Self> {
        if canvas.size() != target.layout_size {
            return Err(Error::CanvasSize {
                expected: target.layout_size,
                actual: canvas.size(),
            });
        }
        let indexes = quantize(canvas, target.levels, output);
        let (size, indexes) = turn(indexes, canvas.size(), target.rotation);
        let bmp = match output.mode {
            Mode::Gray4 => encode_2bit(size.width, size.height, &indexes)?,
            Mode::Mono1 => encode_1bit(size.width, size.height, &indexes)?,
        };
        Ok(Self {
            size,
            mode: output.mode,
            bmp,
        })
    }
}

fn turn(indexes: Vec<u8>, size: Size, rotation: Rotation) -> (Size, Vec<u8>) {
    if rotation == Rotation::None {
        return (size, indexes);
    }
    let (width, height) = (size.width as usize, size.height as usize);
    let mut turned = vec![0; indexes.len()];
    for (position, index) in indexes.into_iter().enumerate() {
        let (x, y) = (position % width, position / width);
        let (to_x, to_y) = match rotation {
            Rotation::Clockwise => (height - 1 - y, x),
            _ => (y, width - 1 - x),
        };
        turned[to_y * height + to_x] = index;
    }
    (size.rotated(), turned)
}

#[cfg(test)]
mod tests {
    use inkslate_core::{DeviceId, DeviceRegistry, NewDevice, ProfileRegistry};

    use super::*;
    use crate::{MAX_FRAME_BYTES, Rect, Tone, encoded_len, encoded_len_1bit};

    fn target(profile_id: &str, orientation: Orientation, panel: Option<&str>) -> Target {
        let profiles = ProfileRegistry::builtin().unwrap();
        let mut new = NewDevice::new(DeviceId::new("desk").unwrap(), profile_id);
        new.orientation = orientation;
        new.panel_variant = panel.map(str::to_owned);
        let mut devices = DeviceRegistry::default();
        let device = devices.add(new, &profiles).unwrap();
        Target::for_device(device, profiles.get(profile_id).unwrap())
    }

    #[test]
    fn portrait_target() {
        let target = target("xteink-x4-pro", Orientation::Portrait, Some("uc8279"));
        assert_eq!(target.layout_size, Size::new(480, 800));
        assert_eq!(target.served_size(), Size::new(480, 800));
        assert_eq!(target.rotation, Rotation::None);
        assert_eq!(target.levels, [0, 43, 125, 255]);
    }

    #[test]
    fn landscape_targets() {
        let cw = target("eego-a4", Orientation::LandscapeCw, None);
        assert_eq!(cw.layout_size, Size::new(768, 552));
        assert_eq!(cw.served_size(), Size::new(552, 768));
        assert_eq!(cw.rotation, Rotation::CounterClockwise);

        let ccw = target("eego-a4", Orientation::LandscapeCcw, None);
        assert_eq!(ccw.rotation, Rotation::Clockwise);
    }

    #[test]
    fn turn_directions() {
        let size = Size::new(3, 2);
        let indexes = vec![0, 1, 2, 3, 0, 1];

        let (turned_size, clockwise) = turn(indexes.clone(), size, Rotation::Clockwise);
        assert_eq!(turned_size, Size::new(2, 3));
        assert_eq!(clockwise, [3, 0, 0, 1, 1, 2]);

        let (_, counter) = turn(indexes.clone(), size, Rotation::CounterClockwise);
        assert_eq!(counter, [2, 1, 1, 0, 0, 3]);

        assert_eq!(turn(indexes.clone(), size, Rotation::None), (size, indexes));
    }

    #[test]
    fn served_size_per_profile() {
        for (profile_id, served) in [
            ("xteink-x4-pro", Size::new(480, 800)),
            ("xteink-x3", Size::new(528, 792)),
            ("eego-a4", Size::new(552, 768)),
        ] {
            for orientation in [Orientation::Portrait, Orientation::LandscapeCw] {
                let target = target(profile_id, orientation, None);
                let canvas = Canvas::new(target.layout_size);
                let frame = Frame::from_canvas(&canvas, &target, Output::default()).unwrap();
                assert_eq!(frame.size, served);
                assert_eq!(frame.bmp.len(), encoded_len(served.width, served.height));
                assert!(frame.bmp.len() <= MAX_FRAME_BYTES);
            }
        }
    }

    #[test]
    fn rotation_moves_corner() {
        let target = target("xteink-x4-pro", Orientation::LandscapeCw, None);
        let mut canvas = Canvas::new(target.layout_size);
        canvas.fill(Rect::new(0, 0, 4, 4), Tone::Ink);
        let frame = Frame::from_canvas(&canvas, &target, Output::default()).unwrap();

        // BMP rows run bottom-up, so the first stored row is the bottom of the
        // portrait frame, where the landscape top-left corner lands.
        let first_row = &frame.bmp[70..70 + 120];
        assert_eq!(first_row[0], 0x00);
        assert_eq!(first_row[1], 0xFF);
    }

    #[test]
    fn mono_frame() {
        let target = target("xteink-x4-pro", Orientation::LandscapeCw, None);
        let mut canvas = Canvas::new(target.layout_size);
        canvas.fill(Rect::new(0, 0, 8, 8), Tone::Dark);
        let output = Output {
            mode: Mode::Mono1,
            ..Output::default()
        };
        let frame = Frame::from_canvas(&canvas, &target, output).unwrap();
        assert_eq!(frame.size, Size::new(480, 800));
        assert_eq!(frame.bmp.len(), encoded_len_1bit(480, 800));
        assert_eq!(frame.bmp[28], 1, "bits per pixel");
        assert_eq!(frame.bmp[62], 0x00, "the landscape corner is ink");
        assert_eq!(frame.bmp[63], 0xFF);
    }

    #[test]
    fn wrong_canvas_size() {
        let target = target("xteink-x4-pro", Orientation::Portrait, None);
        let canvas = Canvas::new(Size::new(800, 480));
        let result = Frame::from_canvas(&canvas, &target, Output::default());
        assert!(matches!(result, Err(Error::CanvasSize { .. })));
    }
}

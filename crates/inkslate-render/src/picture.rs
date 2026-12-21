use std::io::Cursor;

use image::imageops::{self, FilterType};
use image::{DynamicImage, GrayImage, ImageDecoder, ImageReader, Limits};
use inkslate_core::Size;
use serde::{Deserialize, Serialize};

use crate::canvas::mix;
use crate::{Error, Rect, Result, Tone};

/// The widest or tallest image the host will decode.
pub const MAX_PICTURE_SIDE: u32 = 8192;

/// Memory one decode may use.
const MAX_DECODE_BYTES: u64 = 256 * 1024 * 1024;

/// How a picture fills an area of a different shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fit {
    /// Fill the area and crop what overflows, keeping the centre.
    #[default]
    Cover,
    /// Show the whole picture and leave paper around it.
    Contain,
}

/// A decoded grayscale image, ready to be scaled into a frame.
#[derive(Clone, PartialEq, Eq)]
pub struct Picture {
    pixels: GrayImage,
}

impl std::fmt::Debug for Picture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Picture({})", self.size())
    }
}

impl Picture {
    /// Decodes a PNG, JPEG, BMP, or WebP file, turned the way its camera
    /// says. Colour becomes gray, and transparent areas become paper.
    ///
    /// # Errors
    ///
    /// [`Error::Decode`] when the bytes are not one of those formats, are
    /// damaged, or hold an image larger than [`MAX_PICTURE_SIDE`] on a side.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let failed = |e: &dyn std::fmt::Display| Error::Decode(e.to_string());

        let mut limits = Limits::default();
        limits.max_image_width = Some(MAX_PICTURE_SIDE);
        limits.max_image_height = Some(MAX_PICTURE_SIDE);
        limits.max_alloc = Some(MAX_DECODE_BYTES);

        let mut reader = ImageReader::new(Cursor::new(bytes))
            .with_guessed_format()
            .map_err(|e| failed(&e))?;
        reader.limits(limits);
        let mut decoder = reader.into_decoder().map_err(|e| failed(&e))?;
        if decoder.total_bytes() > MAX_DECODE_BYTES {
            return Err(Error::Decode("the image takes too much memory".into()));
        }
        let orientation = decoder.orientation().map_err(|e| failed(&e))?;
        let mut decoded = DynamicImage::from_decoder(decoder).map_err(|e| failed(&e))?;
        decoded.apply_orientation(orientation);

        let size = Size::new(decoded.width(), decoded.height());
        let gray = if decoded.color().has_alpha() {
            let source = decoded.into_luma_alpha8();
            source.pixels().map(|pixel| over_paper(pixel.0)).collect()
        } else {
            decoded.into_luma8().into_raw()
        };
        Self::from_gray(size, gray)
    }

    /// A picture from one gray value per pixel, row by row from the top.
    ///
    /// # Errors
    ///
    /// [`Error::Decode`] when the picture is empty or `gray` does not hold
    /// one value per pixel.
    pub fn from_gray(size: Size, gray: Vec<u8>) -> Result<Self> {
        if size.width == 0 || size.height == 0 {
            return Err(Error::Decode("the image is empty".into()));
        }
        GrayImage::from_raw(size.width, size.height, gray)
            .map(|pixels| Self { pixels })
            .ok_or_else(|| Error::Decode(format!("pixel data does not match {size}")))
    }

    /// The picture's size in pixels.
    #[must_use]
    pub fn size(&self) -> Size {
        Size::new(self.pixels.width(), self.pixels.height())
    }

    /// Scales the picture for `area`. Returns the part of `area` it covers
    /// and one gray value per pixel of that part.
    pub(crate) fn placed(&self, area: Rect, fit: Fit) -> (Rect, Vec<u8>) {
        let (Ok(width), Ok(height)) = (u32::try_from(area.width), u32::try_from(area.height))
        else {
            return (Rect::new(area.x, area.y, 0, 0), Vec::new());
        };
        if width == 0 || height == 0 {
            return (Rect::new(area.x, area.y, 0, 0), Vec::new());
        }
        match fit {
            Fit::Cover => (area, self.covering(width, height).into_raw()),
            Fit::Contain => {
                let (w, h) = self.contained(width, height);
                let scaled = imageops::resize(&self.pixels, w, h, FilterType::CatmullRom);
                let x = area.x + (area.width - w as i32) / 2;
                let y = area.y + (area.height - h as i32) / 2;
                (Rect::new(x, y, w as i32, h as i32), scaled.into_raw())
            }
        }
    }

    fn covering(&self, width: u32, height: u32) -> GrayImage {
        let (own_w, own_h) = self.pixels.dimensions();
        let wide = u64::from(own_w) * u64::from(height) > u64::from(own_h) * u64::from(width);
        let (crop_w, crop_h) = if wide {
            (scale(own_h, width, height).min(own_w), own_h)
        } else {
            (own_w, scale(own_w, height, width).min(own_h))
        };
        let crop = imageops::crop_imm(
            &self.pixels,
            (own_w - crop_w) / 2,
            (own_h - crop_h) / 2,
            crop_w,
            crop_h,
        );
        imageops::resize(&*crop, width, height, FilterType::CatmullRom)
    }

    fn contained(&self, width: u32, height: u32) -> (u32, u32) {
        let (own_w, own_h) = self.pixels.dimensions();
        let wide = u64::from(own_w) * u64::from(height) > u64::from(own_h) * u64::from(width);
        if wide {
            (width, scale(width, own_h, own_w).min(height))
        } else {
            (scale(height, own_w, own_h).min(width), height)
        }
    }
}

/// `value * numerator / denominator`, rounded, and at least 1.
fn scale(value: u32, numerator: u32, denominator: u32) -> u32 {
    let scaled = (u64::from(value) * u64::from(numerator) + u64::from(denominator) / 2)
        / u64::from(denominator.max(1));
    u32::try_from(scaled).unwrap_or(u32::MAX).max(1)
}

fn over_paper([gray, alpha]: [u8; 2]) -> u8 {
    mix(Tone::Paper.gray(), gray, alpha)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn left_dark_right_light(size: Size) -> Picture {
        let gray = (0..size.height)
            .flat_map(|_| (0..size.width).map(move |x| if x < size.width / 2 { 0 } else { 200 }))
            .collect();
        Picture::from_gray(size, gray).unwrap()
    }

    #[test]
    fn cover_fills_and_crops() {
        let picture = left_dark_right_light(Size::new(400, 100));
        let area = Rect::new(10, 20, 100, 100);
        let (placed, gray) = picture.placed(area, Fit::Cover);
        assert_eq!(placed, area);
        assert_eq!(gray.len(), 100 * 100);
        assert!(gray[50 * 100 + 5] < 10, "left of centre stays dark");
        assert!(gray[50 * 100 + 95] > 190, "right of centre stays light");
    }

    #[test]
    fn contain_keeps_shape() {
        let picture = left_dark_right_light(Size::new(400, 100));
        let (placed, gray) = picture.placed(Rect::new(0, 0, 200, 200), Fit::Contain);
        assert_eq!(placed, Rect::new(0, 75, 200, 50));
        assert_eq!(gray.len(), 200 * 50);

        let tall = left_dark_right_light(Size::new(100, 400));
        let (placed, _) = tall.placed(Rect::new(0, 0, 200, 200), Fit::Contain);
        assert_eq!(placed, Rect::new(75, 0, 50, 200));
    }

    #[test]
    fn empty_area_places_nothing() {
        let picture = left_dark_right_light(Size::new(40, 40));
        for area in [Rect::new(0, 0, 0, 50), Rect::new(0, 0, 50, -3)] {
            let (placed, gray) = picture.placed(area, Fit::Cover);
            assert_eq!((placed.width, placed.height), (0, 0));
            assert!(gray.is_empty());
        }
    }

    #[test]
    fn transparency_becomes_paper() {
        assert_eq!(over_paper([0, 0]), 255);
        assert_eq!(over_paper([0, 255]), 0);
        assert_eq!(over_paper([100, 255]), 100);
        assert_eq!(over_paper([0, 128]), 127);
    }

    #[test]
    fn opaque_matches_alpha() {
        for bytes in [
            &include_bytes!("../../../testdata/gradient-96x64.jpg")[..],
            include_bytes!("../../../testdata/bands-480x800.bmp"),
        ] {
            let decoded = image::load_from_memory(bytes).unwrap();
            assert!(!decoded.color().has_alpha());
            let gray: Vec<u8> = decoded
                .to_luma_alpha8()
                .pixels()
                .map(|pixel| over_paper(pixel.0))
                .collect();
            assert_eq!(Picture::decode(bytes).unwrap().pixels.into_raw(), gray);
        }
    }

    #[test]
    fn bad_input_rejected() {
        for bytes in [&b""[..], b"not an image", &[0x89, b'P', b'N', b'G']] {
            assert!(matches!(Picture::decode(bytes), Err(Error::Decode(_))));
        }
        assert!(Picture::from_gray(Size::new(0, 4), Vec::new()).is_err());
        assert!(Picture::from_gray(Size::new(2, 2), vec![0; 3]).is_err());
    }
}

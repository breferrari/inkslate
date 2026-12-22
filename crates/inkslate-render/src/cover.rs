use crate::bmp::encode_1bit;
use inkslate_core::{EVEN_LEVELS, Size};

use crate::canvas::{Canvas, Rect};
use crate::quantize::{Dither, Mode, Output, quantize};
use crate::{Fit, Picture, Result};

/// Where a BMP has 4 reserved bytes, which hold the cover's identity.
const ID_AT: usize = 6;
/// The characters of an identity: 64, so each holds 6 bits.
const ID_DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// The most and the fewest pixels of a cover's side.
const LARGEST: i32 = 480;
const SMALLEST: i32 = 80;
/// The heights around a cover, in the app's pixels: the band with the page's
/// margins, the text with a title of two lines, and a row of keys.
const FRAME: i32 = 54 + 32;
const WORDS: i32 = 258;
const KEYS: i32 = 192;

/// The cover of a Now Playing page, as the reader's app draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cover {
    /// Its identity: 4 characters that change with the picture. The file
    /// carries it too.
    pub id: String,
    /// Its side in pixels.
    pub side: u32,
    /// The file: a 1-bit BMP.
    pub bmp: Vec<u8>,
}

impl Cover {
    /// Makes the cover for a page of `size`, with room for its text and, if
    /// it has them, its `keys`. `None` when there is no room for one.
    ///
    /// # Errors
    ///
    /// [`crate::Error::Encode`] when the file cannot be written.
    pub fn new(picture: &Picture, size: Size, keys: bool, dither: Dither) -> Result<Option<Self>> {
        let Some(side) = side_on(size, keys) else {
            return Ok(None);
        };
        let mut canvas = Canvas::new(Size::new(side, side));
        let (area, gray) = picture.placed(Rect::new(0, 0, side as i32, side as i32), Fit::Cover);
        canvas.image(area, &gray)?;
        let output = Output {
            mode: Mode::Mono1,
            dither,
        };
        let mut bmp = encode_1bit(side, side, &quantize(&canvas, EVEN_LEVELS, output))?;
        let id = identity(&bmp);
        bmp[ID_AT..ID_AT + id.len()].copy_from_slice(&id);
        Ok(Some(Self {
            id: id.iter().copied().map(char::from).collect(),
            side,
            bmp,
        }))
    }
}

fn side_on(size: Size, keys: bool) -> Option<u32> {
    let (width, height) = (size.width as i32, size.height as i32);
    let room = height - FRAME - if keys { KEYS } else { 0 };
    let side = if width > height {
        room.min(width / 2)
    } else {
        (room - WORDS).min(width - 32)
    };
    let side = side.min(LARGEST) / 8 * 8;
    u32::try_from(side).ok().filter(|_| side >= SMALLEST)
}

/// 24 bits of the file's FNV-1a hash.
fn identity(bmp: &[u8]) -> [u8; 4] {
    let hash = bmp.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)
    });
    [58, 52, 46, 40].map(|shift| ID_DIGITS[(hash >> shift) as usize & 63])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(gray: u8) -> Picture {
        let size = Size::new(40, 30);
        Picture::from_gray(size, vec![gray; 1200]).unwrap()
    }

    fn cover(gray: u8) -> Cover {
        Cover::new(&picture(gray), Size::new(480, 800), true, Dither::Ordered)
            .unwrap()
            .unwrap()
    }

    #[test]
    fn file_carries_its_identity() {
        let cover = cover(120);
        assert_eq!(&cover.bmp[6..10], cover.id.as_bytes());
        assert_eq!(&cover.bmp[..2], b"BM");
        assert_eq!(cover.bmp[28], 1);
        assert_eq!(cover.bmp[18..22], cover.side.to_le_bytes());
        assert_eq!(cover, self::cover(120));
        assert_ne!(cover.id, self::cover(200).id);
    }

    #[test]
    fn side_leaves_room() {
        for (width, height, keys, side) in [
            (480, 800, true, Some(264)),
            (480, 800, false, Some(448)),
            (800, 480, true, Some(200)),
            (1072, 1448, true, Some(480)),
            (400, 480, true, None),
        ] {
            assert_eq!(side_on(Size::new(width, height), keys), side);
        }
    }
}

use std::fmt;

/// Gray value of each palette index.
///
/// CrossPoint draws a sleep image directly only when its palette is exactly
/// this, in this order.
pub const NATIVE_PALETTE: [u8; 4] = [0, 85, 170, 255];

/// Gray value of each palette index in a 1-bit frame.
pub const MONO_PALETTE: [u8; 2] = [0, 255];

/// CrossPoint refuses plugin downloads larger than this.
pub const MAX_FRAME_BYTES: usize = 1024 * 1024;

const FILE_HEADER_LEN: usize = 14;
const INFO_HEADER_LEN: usize = 40;
const PIXELS_PER_METRE: i32 = 2835;

/// Why a frame could not be encoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BmpError {
    /// Width or height is zero, or too large for a BMP header.
    BadDimensions {
        /// The requested width.
        width: u32,
        /// The requested height.
        height: u32,
    },
    /// The pixel buffer does not hold exactly `width * height` indexes.
    WrongPixelCount {
        /// `width * height`.
        expected: usize,
        /// The buffer length given.
        actual: usize,
    },
    /// A pixel is not one of the four palette indexes.
    IndexOutOfRange {
        /// Offset of the pixel in the buffer.
        position: usize,
        /// The value found there.
        index: u8,
    },
    /// The encoded file would exceed [`MAX_FRAME_BYTES`].
    TooLarge {
        /// The size the file would have.
        bytes: usize,
    },
}

impl fmt::Display for BmpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadDimensions { width, height } => {
                write!(f, "frame size {width}x{height} is not encodable")
            }
            Self::WrongPixelCount { expected, actual } => {
                write!(f, "expected {expected} pixels, got {actual}")
            }
            Self::IndexOutOfRange { position, index } => {
                write!(f, "pixel {position} has palette index {index}, above 3")
            }
            Self::TooLarge { bytes } => {
                write!(
                    f,
                    "frame is {bytes} bytes, above the {MAX_FRAME_BYTES} byte limit"
                )
            }
        }
    }
}

impl std::error::Error for BmpError {}

/// Bytes in one stored row, padded to a multiple of four as BMP requires.
fn stride(width: u32, bits: usize) -> usize {
    (width as usize * bits).div_ceil(32) * 4
}

fn pixel_offset(colors: usize) -> usize {
    FILE_HEADER_LEN + INFO_HEADER_LEN + 4 * colors
}

/// Size in bytes of the 2-bit file for a frame of this size.
#[must_use]
pub fn encoded_len(width: u32, height: u32) -> usize {
    pixel_offset(NATIVE_PALETTE.len()) + stride(width, 2) * height as usize
}

/// Size in bytes of the 1-bit file for a frame of this size.
#[must_use]
pub fn encoded_len_1bit(width: u32, height: u32) -> usize {
    pixel_offset(MONO_PALETTE.len()) + stride(width, 1) * height as usize
}

/// Encodes palette indexes (`0..=3`, row-major, top row first) as a 2-bit BMP.
///
/// # Errors
///
/// A [`BmpError`] when the size is not encodable, the buffer does not match
/// it, a pixel is above 3, or the file would pass [`MAX_FRAME_BYTES`].
pub fn encode_2bit(width: u32, height: u32, indexes: &[u8]) -> Result<Vec<u8>, BmpError> {
    encode(width, height, indexes, 2, &NATIVE_PALETTE)
}

/// Encodes palette indexes (0 for ink, 1 for paper, row-major, top row
/// first) as a 1-bit BMP.
///
/// # Errors
///
/// A [`BmpError`] when the size is not encodable, the buffer does not match
/// it, a pixel is above 1, or the file would pass [`MAX_FRAME_BYTES`].
pub fn encode_1bit(width: u32, height: u32, indexes: &[u8]) -> Result<Vec<u8>, BmpError> {
    encode(width, height, indexes, 1, &MONO_PALETTE)
}

fn encode(
    width: u32,
    height: u32,
    indexes: &[u8],
    bits: usize,
    palette: &[u8],
) -> Result<Vec<u8>, BmpError> {
    if width == 0 || height == 0 || width > i32::MAX as u32 || height > i32::MAX as u32 {
        return Err(BmpError::BadDimensions { width, height });
    }
    let expected = (width as usize)
        .checked_mul(height as usize)
        .ok_or(BmpError::BadDimensions { width, height })?;
    if indexes.len() != expected {
        return Err(BmpError::WrongPixelCount {
            expected,
            actual: indexes.len(),
        });
    }
    let stride = stride(width, bits);
    let body_len = stride * height as usize;
    let offset = pixel_offset(palette.len());
    let total = offset + body_len;
    if total > MAX_FRAME_BYTES {
        return Err(BmpError::TooLarge { bytes: total });
    }
    if let Some(position) = indexes
        .iter()
        .position(|&i| usize::from(i) >= palette.len())
    {
        return Err(BmpError::IndexOutOfRange {
            position,
            index: indexes[position],
        });
    }

    let mut out = Vec::with_capacity(total);

    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&(offset as u32).to_le_bytes());

    out.extend_from_slice(&(INFO_HEADER_LEN as u32).to_le_bytes());
    out.extend_from_slice(&(width as i32).to_le_bytes());
    out.extend_from_slice(&(height as i32).to_le_bytes()); // positive: bottom row first
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&(bits as u16).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(body_len as u32).to_le_bytes());
    out.extend_from_slice(&PIXELS_PER_METRE.to_le_bytes());
    out.extend_from_slice(&PIXELS_PER_METRE.to_le_bytes());
    out.extend_from_slice(&(palette.len() as u32).to_le_bytes());
    out.extend_from_slice(&(palette.len() as u32).to_le_bytes());

    for &gray in palette {
        out.extend_from_slice(&[gray, gray, gray, 0]);
    }

    let per_byte = 8 / bits;
    for row in indexes.chunks_exact(width as usize).rev() {
        let start = out.len();
        out.resize(start + stride, 0);
        for (x, &index) in row.iter().enumerate() {
            out[start + x / per_byte] |= index << (8 - bits - bits * (x % per_byte));
        }
    }

    debug_assert_eq!(out.len(), total);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u32_at(bytes: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
    }

    fn u16_at(bytes: &[u8], at: usize) -> u16 {
        u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap())
    }

    #[test]
    fn reference_size() {
        let bmp = encode_2bit(480, 800, &vec![3; 480 * 800]).unwrap();
        assert_eq!(bmp.len(), 96_070);
        assert_eq!(encoded_len(480, 800), 96_070);
    }

    #[test]
    fn header_fields() {
        let bmp = encode_2bit(480, 800, &vec![0; 480 * 800]).unwrap();
        assert_eq!(&bmp[0..2], b"BM");
        assert_eq!(u32_at(&bmp, 2) as usize, bmp.len());
        assert_eq!(u32_at(&bmp, 10), 70);
        assert_eq!(u32_at(&bmp, 14), 40);
        assert_eq!(u32_at(&bmp, 18), 480);
        assert_eq!(u32_at(&bmp, 22), 800);
        assert_eq!(u16_at(&bmp, 26), 1);
        assert_eq!(u16_at(&bmp, 28), 2);
        assert_eq!(u32_at(&bmp, 30), 0);
        assert_eq!(u32_at(&bmp, 34), 96_000);
        assert_eq!(u32_at(&bmp, 46), 4);
    }

    #[test]
    fn palette_order() {
        let bmp = encode_2bit(4, 1, &[0, 1, 2, 3]).unwrap();
        assert_eq!(
            &bmp[54..70],
            &[
                0, 0, 0, 0, 85, 85, 85, 0, 170, 170, 170, 0, 255, 255, 255, 0
            ]
        );
    }

    #[test]
    fn pixel_packing() {
        let bmp = encode_2bit(4, 1, &[0, 1, 2, 3]).unwrap();
        assert_eq!(&bmp[70..], &[0b00_01_10_11, 0, 0, 0]);
    }

    #[test]
    fn bottom_up_rows() {
        let bmp = encode_2bit(4, 2, &[3, 3, 3, 3, 0, 0, 0, 0]).unwrap();
        assert_eq!(&bmp[70..74], &[0x00, 0, 0, 0]);
        assert_eq!(&bmp[74..78], &[0xFF, 0, 0, 0]);
    }

    #[test]
    fn row_padding() {
        let bmp = encode_2bit(552, 768, &vec![3; 552 * 768]).unwrap();
        assert_eq!(bmp.len(), 70 + 140 * 768);
        let bmp = encode_2bit(5, 1, &[3, 3, 3, 3, 3]).unwrap();
        assert_eq!(&bmp[70..], &[0xFF, 0b11_00_00_00, 0, 0]);
    }

    #[test]
    fn wrong_length() {
        assert_eq!(
            encode_2bit(4, 2, &[0; 7]),
            Err(BmpError::WrongPixelCount {
                expected: 8,
                actual: 7
            })
        );
    }

    #[test]
    fn one_bit() {
        let bmp = encode_1bit(10, 2, &[[0u8; 10], [1u8; 10]].concat()).unwrap();
        assert_eq!(bmp.len(), encoded_len_1bit(10, 2));
        assert_eq!(u32_at(&bmp, 10), 62);
        assert_eq!(u16_at(&bmp, 28), 1);
        assert_eq!(u32_at(&bmp, 46), 2);
        assert_eq!(&bmp[54..62], &[0, 0, 0, 0, 255, 255, 255, 0]);
        assert_eq!(
            &bmp[62..66],
            &[0xFF, 0b1100_0000, 0, 0],
            "bottom row is paper"
        );
        assert_eq!(&bmp[66..70], &[0, 0, 0, 0]);
        assert!(matches!(
            encode_1bit(1, 1, &[2]),
            Err(BmpError::IndexOutOfRange { .. })
        ));
    }

    #[test]
    fn index_range() {
        assert_eq!(
            encode_2bit(2, 1, &[0, 4]),
            Err(BmpError::IndexOutOfRange {
                position: 1,
                index: 4
            })
        );
    }

    #[test]
    fn empty_dimensions() {
        assert!(matches!(
            encode_2bit(0, 10, &[]),
            Err(BmpError::BadDimensions { .. })
        ));
    }

    #[test]
    fn download_cap() {
        let result = encode_2bit(2400, 1800, &vec![0; 2400 * 1800]);
        assert_eq!(result, Err(BmpError::TooLarge { bytes: 1_080_070 }));
    }

    #[test]
    fn hardware_golden() {
        // The golden file is in the exact format a reader drew directly on hardware.
        let golden = include_bytes!("../../../testdata/bands-480x800.bmp");
        let (width, height) = (480usize, 800usize);
        let mut indexes = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                indexes.push(if y < 10 { 0 } else { (x * 4 / width) as u8 });
            }
        }
        let bmp = encode_2bit(width as u32, height as u32, &indexes).unwrap();
        assert!(
            bmp == golden,
            "encoder output differs from the hardware-proven file"
        );
    }
}

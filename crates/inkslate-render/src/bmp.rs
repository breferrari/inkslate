//! The frame wire format: an uncompressed 2-bit BMP with the native palette.
//!
//! CrossPoint draws `/sleep.bmp` directly only when the file matches the sleep
//! screen size and has a native palette. Index `n` must map to gray `n * 85`,
//! in that order. Step 0 confirmed this exact format on an X4 Pro.

use std::fmt;

/// Gray value of each palette index. The order is part of the contract.
pub const NATIVE_PALETTE: [u8; 4] = [0, 85, 170, 255];

/// CrossPoint refuses plugin downloads larger than this.
pub const MAX_FRAME_BYTES: usize = 1024 * 1024;

const FILE_HEADER_LEN: usize = 14;
const INFO_HEADER_LEN: usize = 40;
const PALETTE_LEN: usize = 4 * NATIVE_PALETTE.len();
const PIXEL_OFFSET: usize = FILE_HEADER_LEN + INFO_HEADER_LEN + PALETTE_LEN;
/// 72 DPI, the conventional value. Readers ignore it.
const PIXELS_PER_METRE: i32 = 2835;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BmpError {
    /// Width or height is zero, or too large for a BMP header.
    BadDimensions { width: u32, height: u32 },
    /// The pixel buffer does not hold exactly `width * height` indexes.
    WrongPixelCount { expected: usize, actual: usize },
    /// A pixel is not one of the four palette indexes.
    IndexOutOfRange { position: usize, index: u8 },
    /// The encoded file would exceed [`MAX_FRAME_BYTES`].
    TooLarge { bytes: usize },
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

/// Bytes in one stored row. BMP rows are padded to a multiple of four bytes.
fn stride(width: u32) -> usize {
    (width as usize * 2).div_ceil(32) * 4
}

/// Size in bytes of the encoded file for a frame of this size.
pub fn encoded_len(width: u32, height: u32) -> usize {
    PIXEL_OFFSET + stride(width) * height as usize
}

/// Encode palette indexes (`0..=3`, row-major, top row first) as a 2-bit BMP.
pub fn encode_2bit(width: u32, height: u32, indexes: &[u8]) -> Result<Vec<u8>, BmpError> {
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
    let total = encoded_len(width, height);
    if total > MAX_FRAME_BYTES {
        return Err(BmpError::TooLarge { bytes: total });
    }
    if let Some(position) = indexes.iter().position(|&i| i > 3) {
        return Err(BmpError::IndexOutOfRange {
            position,
            index: indexes[position],
        });
    }

    let stride = stride(width);
    let body_len = stride * height as usize;
    let mut out = Vec::with_capacity(total);

    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&(PIXEL_OFFSET as u32).to_le_bytes());

    out.extend_from_slice(&(INFO_HEADER_LEN as u32).to_le_bytes());
    out.extend_from_slice(&(width as i32).to_le_bytes());
    out.extend_from_slice(&(height as i32).to_le_bytes()); // positive: bottom row first
    out.extend_from_slice(&1u16.to_le_bytes()); // planes
    out.extend_from_slice(&2u16.to_le_bytes()); // bits per pixel
    out.extend_from_slice(&0u32.to_le_bytes()); // no compression
    out.extend_from_slice(&(body_len as u32).to_le_bytes());
    out.extend_from_slice(&PIXELS_PER_METRE.to_le_bytes());
    out.extend_from_slice(&PIXELS_PER_METRE.to_le_bytes());
    out.extend_from_slice(&(NATIVE_PALETTE.len() as u32).to_le_bytes());
    out.extend_from_slice(&(NATIVE_PALETTE.len() as u32).to_le_bytes());

    for gray in NATIVE_PALETTE {
        out.extend_from_slice(&[gray, gray, gray, 0]); // blue, green, red, reserved
    }

    let width = width as usize;
    for row in indexes.chunks_exact(width).rev() {
        let start = out.len();
        out.resize(start + stride, 0);
        for (x, &index) in row.iter().enumerate() {
            // Four pixels per byte, leftmost pixel in the high bits.
            out[start + x / 4] |= index << (6 - 2 * (x % 4));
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
    fn reference_frame_matches_the_size_proven_on_hardware() {
        // Step 0 served a 96,070 byte file for 480x800 and the reader drew it directly.
        let bmp = encode_2bit(480, 800, &vec![3; 480 * 800]).unwrap();
        assert_eq!(bmp.len(), 96_070);
        assert_eq!(encoded_len(480, 800), 96_070);
    }

    #[test]
    fn header_describes_an_uncompressed_two_bit_image() {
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
    fn palette_is_native_and_in_index_order() {
        let bmp = encode_2bit(4, 1, &[0, 1, 2, 3]).unwrap();
        assert_eq!(
            &bmp[54..70],
            &[0, 0, 0, 0, 85, 85, 85, 0, 170, 170, 170, 0, 255, 255, 255, 0]
        );
    }

    #[test]
    fn pixels_pack_four_per_byte_from_the_high_bits() {
        let bmp = encode_2bit(4, 1, &[0, 1, 2, 3]).unwrap();
        assert_eq!(&bmp[70..], &[0b00_01_10_11, 0, 0, 0]);
    }

    #[test]
    fn rows_are_stored_bottom_first() {
        // Top row all white, bottom row all black.
        let bmp = encode_2bit(4, 2, &[3, 3, 3, 3, 0, 0, 0, 0]).unwrap();
        assert_eq!(&bmp[70..74], &[0x00, 0, 0, 0]);
        assert_eq!(&bmp[74..78], &[0xFF, 0, 0, 0]);
    }

    #[test]
    fn rows_pad_to_four_bytes() {
        // 552 pixels need 138 bytes, stored as 140.
        let bmp = encode_2bit(552, 768, &vec![3; 552 * 768]).unwrap();
        assert_eq!(bmp.len(), 70 + 140 * 768);
        // 5 pixels need 2 bytes, stored as 4, with the unused bits zero.
        let bmp = encode_2bit(5, 1, &[3, 3, 3, 3, 3]).unwrap();
        assert_eq!(&bmp[70..], &[0xFF, 0b11_00_00_00, 0, 0]);
    }

    #[test]
    fn rejects_a_buffer_of_the_wrong_length() {
        assert_eq!(
            encode_2bit(4, 2, &[0; 7]),
            Err(BmpError::WrongPixelCount {
                expected: 8,
                actual: 7
            })
        );
    }

    #[test]
    fn rejects_an_index_above_three() {
        assert_eq!(
            encode_2bit(2, 1, &[0, 4]),
            Err(BmpError::IndexOutOfRange {
                position: 1,
                index: 4
            })
        );
    }

    #[test]
    fn rejects_empty_dimensions() {
        assert!(matches!(
            encode_2bit(0, 10, &[]),
            Err(BmpError::BadDimensions { .. })
        ));
    }

    #[test]
    fn rejects_a_frame_over_the_download_cap() {
        // 2400x1800 is 1,080,070 bytes.
        let result = encode_2bit(2400, 1800, &vec![0; 2400 * 1800]);
        assert_eq!(result, Err(BmpError::TooLarge { bytes: 1_080_070 }));
    }

    #[test]
    fn matches_the_encoder_the_reader_accepted() {
        // testdata/bands-480x800.bmp was written by tools/step0/step0.py, whose output an
        // X4 Pro drew directly in Step 0. Byte equality ties this encoder to that result.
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

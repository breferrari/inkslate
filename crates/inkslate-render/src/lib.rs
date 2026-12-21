//! Rendering for inkslate: layouts, raster, dithering, and frame encoding.

mod bmp;

pub use bmp::{BmpError, MAX_FRAME_BYTES, NATIVE_PALETTE, encode_2bit, encoded_len};

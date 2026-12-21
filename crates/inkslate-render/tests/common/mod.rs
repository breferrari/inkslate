//! What the render tests share. Each test file uses a part of it.
#![allow(dead_code)]

use std::ops::Range;
use std::sync::LazyLock;

use inkslate_core::{EVEN_LEVELS, Size};
use inkslate_render::{Canvas, Renderer, Rotation, Target};

/// Where the pixels of a 2-bit frame start.
const PIXEL_OFFSET: usize = 70;

/// One renderer for the whole file: parsing the fonts is most of a test's time.
pub static RENDERER: LazyLock<Renderer> = LazyLock::new(|| Renderer::new().unwrap());

/// An upright reader of this size with evenly spaced grays.
pub fn plain_target(size: Size) -> Target {
    Target {
        layout_size: size,
        rotation: Rotation::None,
        levels: EVEN_LEVELS,
    }
}

/// Counts of palette indexes 0 to 3 in an encoded frame.
pub fn histogram(bmp: &[u8]) -> [usize; 4] {
    let mut counts = [0; 4];
    for byte in &bmp[PIXEL_OFFSET..] {
        for shift in [6, 4, 2, 0] {
            counts[usize::from(byte >> shift & 3)] += 1;
        }
    }
    counts
}

/// How many pixels of an area have a gray that `matches`.
pub fn count(canvas: &Canvas, x: Range<u32>, y: Range<u32>, matches: impl Fn(u8) -> bool) -> usize {
    y.flat_map(|y| x.clone().map(move |x| (x, y)))
        .filter(|&(x, y)| canvas.gray_at(x, y).is_some_and(&matches))
        .count()
}

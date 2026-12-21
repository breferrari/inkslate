use inkslate_core::GrayLevels;

use crate::Canvas;

/// How continuous-tone image areas are reduced to four levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Dither {
    /// A fixed 8×8 threshold pattern. Stable from frame to frame.
    #[default]
    Ordered,
    /// Floyd–Steinberg error diffusion. Smoother, with a pattern that depends
    /// on the image.
    FloydSteinberg,
}

const BAYER: [[u32; 8]; 8] = [
    [0, 32, 8, 40, 2, 34, 10, 42],
    [48, 16, 56, 24, 50, 18, 58, 26],
    [12, 44, 4, 36, 14, 46, 6, 38],
    [60, 28, 52, 20, 62, 30, 54, 22],
    [3, 35, 11, 43, 1, 33, 9, 41],
    [51, 19, 59, 27, 49, 17, 57, 25],
    [15, 47, 7, 39, 13, 45, 5, 37],
    [63, 31, 55, 23, 61, 29, 53, 21],
];

/// Reduces a canvas to palette indexes, row-major from the top.
///
/// Interface pixels snap to the nearest native level. Image pixels are
/// dithered against `levels`, the grays the panel really shows, so the
/// average over an area matches the source.
pub(crate) fn quantize(canvas: &Canvas, levels: GrayLevels, dither: Dither) -> Vec<u8> {
    let width = canvas.size().width as usize;
    let mask = canvas.image_mask();
    let mut indexes: Vec<u8> = canvas
        .pixels()
        .iter()
        .map(|&gray| nearest_native(gray))
        .collect();

    match dither {
        Dither::Ordered => {
            for (position, &gray) in canvas.pixels().iter().enumerate() {
                if mask[position] {
                    indexes[position] = ordered(gray, levels, position % width, position / width);
                }
            }
        }
        Dither::FloydSteinberg => diffuse(canvas, levels, &mut indexes),
    }
    indexes
}

fn nearest_native(gray: u8) -> u8 {
    ((u16::from(gray) + 42) / 85) as u8
}

fn ordered(gray: u8, levels: GrayLevels, x: usize, y: usize) -> u8 {
    let upper = levels.iter().position(|&level| level >= gray).unwrap_or(3);
    if upper == 0 || gray >= levels[upper] {
        return upper as u8;
    }
    let lower = levels[upper - 1];
    let span = u32::from(levels[upper] - lower);
    let above = u32::from(gray - lower);
    let threshold = 2 * BAYER[y % 8][x % 8] + 1;
    if above * 128 > threshold * span {
        upper as u8
    } else {
        (upper - 1) as u8
    }
}

fn diffuse(canvas: &Canvas, levels: GrayLevels, indexes: &mut [u8]) {
    const SCALE: i32 = 16;
    let width = canvas.size().width as usize;
    let mask = canvas.image_mask();
    let mut current = vec![0i32; width + 2];
    let mut next = vec![0i32; width + 2];

    for (y, row) in canvas.pixels().chunks_exact(width).enumerate() {
        for (x, &gray) in row.iter().enumerate() {
            let position = y * width + x;
            if !mask[position] {
                continue;
            }
            let wanted = i32::from(gray) * SCALE + current[x + 1];
            let index = nearest_level(wanted, levels, SCALE);
            indexes[position] = index as u8;

            let error = wanted - i32::from(levels[index]) * SCALE;
            current[x + 2] += error * 7 / 16;
            next[x] += error * 3 / 16;
            next[x + 1] += error * 5 / 16;
            next[x + 2] += error / 16;
        }
        std::mem::swap(&mut current, &mut next);
        next.fill(0);
    }
}

fn nearest_level(wanted: i32, levels: GrayLevels, scale: i32) -> usize {
    (0..levels.len())
        .min_by_key(|&index| (wanted - i32::from(levels[index]) * scale).abs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use inkslate_core::{EVEN_LEVELS, Size};

    use super::*;
    use crate::{Rect, Tone};

    const UC8279: GrayLevels = [0, 43, 125, 255];

    fn flat_image(gray: u8, size: Size) -> Canvas {
        let mut canvas = Canvas::new(size);
        let area = Rect::new(0, 0, size.width as i32, size.height as i32);
        let pixels = vec![gray; (size.width * size.height) as usize];
        canvas.image(area, &pixels).unwrap();
        canvas
    }

    fn mean_shown(indexes: &[u8], levels: GrayLevels) -> f64 {
        let total: f64 = indexes.iter().map(|&i| f64::from(levels[i as usize])).sum();
        total / indexes.len() as f64
    }

    #[test]
    fn native_levels_snap() {
        assert_eq!(nearest_native(0), 0);
        assert_eq!(nearest_native(42), 0);
        assert_eq!(nearest_native(43), 1);
        assert_eq!(nearest_native(85), 1);
        assert_eq!(nearest_native(170), 2);
        assert_eq!(nearest_native(213), 3);
        assert_eq!(nearest_native(255), 3);
    }

    #[test]
    fn interface_ignores_panel_levels() {
        let mut canvas = Canvas::new(Size::new(4, 1));
        for (x, tone) in [Tone::Ink, Tone::Dark, Tone::Light, Tone::Paper]
            .into_iter()
            .enumerate()
        {
            canvas.fill(Rect::new(x as i32, 0, 1, 1), tone);
        }
        for dither in [Dither::Ordered, Dither::FloydSteinberg] {
            assert_eq!(quantize(&canvas, UC8279, dither), [0, 1, 2, 3]);
        }
    }

    #[test]
    fn dither_keeps_average() {
        let size = Size::new(64, 64);
        for levels in [EVEN_LEVELS, UC8279, [0, 89, 204, 255]] {
            for gray in [20u8, 64, 100, 150, 200, 240] {
                for dither in [Dither::Ordered, Dither::FloydSteinberg] {
                    let indexes = quantize(&flat_image(gray, size), levels, dither);
                    let shown = mean_shown(&indexes, levels);
                    assert!(
                        (shown - f64::from(gray)).abs() < 3.0,
                        "{dither:?} {levels:?}: wanted {gray}, shows {shown:.1}"
                    );
                }
            }
        }
    }

    #[test]
    fn panel_levels_change_mix() {
        let canvas = flat_image(85, Size::new(64, 64));
        let even = quantize(&canvas, EVEN_LEVELS, Dither::Ordered);
        let dark_panel = quantize(&canvas, UC8279, Dither::Ordered);
        assert!(even.iter().all(|&index| index == 1));
        assert!(dark_panel.contains(&2));
    }

    #[test]
    fn exact_levels_stay_flat() {
        for (index, &level) in UC8279.iter().enumerate() {
            for dither in [Dither::Ordered, Dither::FloydSteinberg] {
                let indexes = quantize(&flat_image(level, Size::new(16, 16)), UC8279, dither);
                assert!(indexes.iter().all(|&i| usize::from(i) == index), "{level}");
            }
        }
    }

    #[test]
    fn ordered_is_stable() {
        let canvas = flat_image(100, Size::new(32, 32));
        let first = quantize(&canvas, UC8279, Dither::Ordered);
        assert_eq!(first, quantize(&canvas, UC8279, Dither::Ordered));
    }

    #[test]
    fn diffusion_stays_in_image() {
        let mut canvas = Canvas::new(Size::new(8, 2));
        canvas.image(Rect::new(0, 0, 4, 2), &[100; 8]).unwrap();
        let indexes = quantize(&canvas, UC8279, Dither::FloydSteinberg);
        for row in indexes.as_chunks::<8>().0 {
            assert_eq!(row[4..], [3, 3, 3, 3]);
        }
    }
}

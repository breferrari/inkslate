use inkslate_core::GrayLevels;
use serde::{Deserialize, Serialize};

use crate::{Canvas, Tone};

/// The gray depth of a served frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// Four gray levels in a 2-bit BMP.
    #[default]
    Gray4,
    /// Ink and paper only, in a 1-bit BMP. Meant for text-heavy layouts.
    Mono1,
}

impl Mode {
    /// The mode's name, as it appears in requests and frame metadata.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Gray4 => "gray4",
            Self::Mono1 => "mono1",
        }
    }
}

/// How continuous-tone image areas are reduced to the frame's levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dither {
    /// A fixed 8×8 threshold pattern. Stable from frame to frame.
    #[default]
    Ordered,
    /// Floyd–Steinberg error diffusion. Smoother, with a pattern that depends
    /// on the image.
    FloydSteinberg,
}

/// How a composed canvas becomes a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Output {
    /// The gray depth.
    pub mode: Mode,
    /// The dithering of image areas.
    pub dither: Dither,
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

/// What a 1-bit panel shows for each index.
const MONO_LEVELS: [u8; 2] = [0, 255];

/// How far from paper a light fill stays ink in a 1-bit frame.
const MONO_OUTLINE: usize = 2;

/// Reduces a canvas to palette indexes, row-major from the top.
///
/// In [`Mode::Gray4`] interface pixels snap to the nearest native level, and
/// image pixels are dithered against `levels`, the grays the panel really
/// shows, so the average over an area matches the source.
///
/// In [`Mode::Mono1`] index 0 is ink and 1 is paper. Dark gray becomes ink, a
/// light gray rule becomes ink, and a light gray fill becomes an outline.
pub(crate) fn quantize(canvas: &Canvas, levels: GrayLevels, output: Output) -> Vec<u8> {
    let (mut indexes, levels): (Vec<u8>, &[u8]) = match output.mode {
        Mode::Gray4 => (
            canvas.pixels().iter().map(|&g| nearest_native(g)).collect(),
            &levels,
        ),
        Mode::Mono1 => (mono_interface(canvas), &MONO_LEVELS),
    };
    match output.dither {
        Dither::Ordered => {
            let width = canvas.size().width as usize;
            let mask = canvas.image_mask();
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

fn mono_interface(canvas: &Canvas) -> Vec<u8> {
    let width = canvas.size().width as usize;
    let height = canvas.size().height as usize;
    let pixels = canvas.pixels();
    let light = Tone::Light.gray();
    let is_paper = |x: usize, y: usize| pixels[y * width + x] > light;

    let near_paper = |x: usize, y: usize| {
        (1..=MONO_OUTLINE).any(|reach| {
            x < reach
                || y < reach
                || x + reach >= width
                || y + reach >= height
                || is_paper(x - reach, y)
                || is_paper(x + reach, y)
                || is_paper(x, y - reach)
                || is_paper(x, y + reach)
        })
    };
    pixels
        .iter()
        .enumerate()
        .map(|(position, &gray)| {
            let ink = if gray == light {
                near_paper(position % width, position / width)
            } else {
                gray < 128
            };
            u8::from(!ink)
        })
        .collect()
}

fn ordered(gray: u8, levels: &[u8], x: usize, y: usize) -> u8 {
    let top = levels.len() - 1;
    let upper = levels
        .iter()
        .position(|&level| level >= gray)
        .unwrap_or(top);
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

fn diffuse(canvas: &Canvas, levels: &[u8], indexes: &mut [u8]) {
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

fn nearest_level(wanted: i32, levels: &[u8], scale: i32) -> usize {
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

    fn four(dither: Dither) -> Output {
        Output {
            mode: Mode::Gray4,
            dither,
        }
    }

    fn mono(dither: Dither) -> Output {
        Output {
            mode: Mode::Mono1,
            dither,
        }
    }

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
            assert_eq!(quantize(&canvas, UC8279, four(dither)), [0, 1, 2, 3]);
        }
    }

    #[test]
    fn dither_keeps_average() {
        let size = Size::new(64, 64);
        for levels in [EVEN_LEVELS, UC8279, [0, 89, 204, 255]] {
            for gray in [20u8, 64, 100, 150, 200, 240] {
                for dither in [Dither::Ordered, Dither::FloydSteinberg] {
                    let indexes = quantize(&flat_image(gray, size), levels, four(dither));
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
        let even = quantize(&canvas, EVEN_LEVELS, four(Dither::Ordered));
        let dark_panel = quantize(&canvas, UC8279, four(Dither::Ordered));
        assert!(even.iter().all(|&index| index == 1));
        assert!(dark_panel.contains(&2));
    }

    #[test]
    fn exact_levels_stay_flat() {
        for (index, &level) in UC8279.iter().enumerate() {
            for dither in [Dither::Ordered, Dither::FloydSteinberg] {
                let indexes = quantize(&flat_image(level, Size::new(16, 16)), UC8279, four(dither));
                assert!(indexes.iter().all(|&i| usize::from(i) == index), "{level}");
            }
        }
    }

    #[test]
    fn ordered_is_stable() {
        let canvas = flat_image(100, Size::new(32, 32));
        let first = quantize(&canvas, UC8279, four(Dither::Ordered));
        assert_eq!(first, quantize(&canvas, UC8279, four(Dither::Ordered)));
    }

    #[test]
    fn diffusion_stays_in_image() {
        let mut canvas = Canvas::new(Size::new(8, 2));
        canvas.image(Rect::new(0, 0, 4, 2), &[100; 8]).unwrap();
        let indexes = quantize(&canvas, UC8279, four(Dither::FloydSteinberg));
        for row in indexes.as_chunks::<8>().0 {
            assert_eq!(row[4..], [3, 3, 3, 3]);
        }
    }

    #[test]
    fn mono_tones() {
        let mut canvas = Canvas::new(Size::new(4, 1));
        for (x, tone) in [Tone::Ink, Tone::Dark, Tone::Light, Tone::Paper]
            .into_iter()
            .enumerate()
        {
            canvas.fill(Rect::new(x as i32, 0, 1, 1), tone);
        }
        assert_eq!(
            quantize(&canvas, UC8279, mono(Dither::Ordered)),
            [0, 0, 0, 1]
        );
    }

    #[test]
    fn mono_fill_becomes_outline() {
        let mut canvas = Canvas::new(Size::new(20, 20));
        canvas.fill(Rect::new(4, 4, 12, 12), Tone::Light);
        canvas.fill(Rect::new(9, 9, 2, 2), Tone::Ink);
        let indexes = quantize(&canvas, UC8279, mono(Dither::Ordered));
        let at = |x: usize, y: usize| indexes[y * 20 + x];

        assert_eq!(at(3, 10), 1, "paper outside");
        assert_eq!((at(4, 10), at(5, 10)), (0, 0), "outline");
        assert_eq!(at(6, 10), 1, "fill opens to paper");
        assert_eq!(at(9, 9), 0, "ink on the fill stays");
        assert_eq!(at(8, 9), 1, "no halo around it");
    }

    #[test]
    fn mono_rule_becomes_ink() {
        let mut canvas = Canvas::new(Size::new(16, 8));
        canvas.fill(Rect::new(0, 3, 16, 2), Tone::Light);
        let indexes = quantize(&canvas, UC8279, mono(Dither::Ordered));
        assert!(indexes[3 * 16..5 * 16].iter().all(|&index| index == 0));
        assert!(indexes[..3 * 16].iter().all(|&index| index == 1));
    }

    #[test]
    fn mono_image_keeps_average() {
        for gray in [40u8, 128, 210] {
            for dither in [Dither::Ordered, Dither::FloydSteinberg] {
                let canvas = flat_image(gray, Size::new(64, 64));
                let indexes = quantize(&canvas, UC8279, mono(dither));
                let shown = mean_shown(&indexes, [0, 255, 255, 255]);
                assert!(
                    (shown - f64::from(gray)).abs() < 3.0,
                    "{dither:?} {gray}: {shown:.1}"
                );
            }
        }
    }
}

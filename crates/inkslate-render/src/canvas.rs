use std::ops::Range;

use inkslate_core::Size;

use crate::{Error, Result};

/// One of the four native gray levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// Black. Primary text and rules.
    Ink,
    /// Dark gray. Secondary text.
    Dark,
    /// Light gray. Dividers and highlight fills.
    Light,
    /// White. The background.
    Paper,
}

impl Tone {
    /// The 8-bit gray this tone is drawn with.
    #[must_use]
    pub const fn gray(self) -> u8 {
        match self {
            Self::Ink => 0,
            Self::Dark => 85,
            Self::Light => 170,
            Self::Paper => 255,
        }
    }
}

/// An axis-aligned area in canvas pixels. It may extend past the canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Pixels across.
    pub width: i32,
    /// Pixels down.
    pub height: i32,
}

impl Rect {
    /// An area with its top-left corner at `x`, `y`.
    #[must_use]
    pub const fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    fn pixels(self) -> usize {
        usize::try_from(self.width).unwrap_or(0) * usize::try_from(self.height).unwrap_or(0)
    }
}

/// An 8-bit grayscale surface that layouts draw on.
///
/// It starts as blank paper. Areas drawn with [`Canvas::image`] are remembered,
/// because only those are dithered when the canvas becomes a frame.
#[derive(Debug, Clone)]
pub struct Canvas {
    size: Size,
    pixels: Vec<u8>,
    image_mask: Vec<bool>,
}

impl Canvas {
    /// A blank canvas.
    #[must_use]
    pub fn new(size: Size) -> Self {
        let count = size.width as usize * size.height as usize;
        Self {
            size,
            pixels: vec![Tone::Paper.gray(); count],
            image_mask: vec![false; count],
        }
    }

    /// The canvas size.
    #[must_use]
    pub fn size(&self) -> Size {
        self.size
    }

    /// The gray at a pixel, or `None` outside the canvas.
    #[must_use]
    pub fn gray_at(&self, x: u32, y: u32) -> Option<u8> {
        (x < self.size.width && y < self.size.height).then(|| self.pixels[self.index(x, y)])
    }

    /// Fills an area with a flat tone.
    pub fn fill(&mut self, area: Rect, tone: Tone) {
        let (columns, rows) = self.clip(area);
        for y in rows {
            let start = y * self.size.width as usize;
            self.pixels[start + columns.start..start + columns.end].fill(tone.gray());
        }
    }

    /// Draws the border of an area, `thickness` pixels wide, inside its edges.
    pub fn outline(&mut self, area: Rect, thickness: i32, tone: Tone) {
        let Rect {
            x,
            y,
            width,
            height,
        } = area;
        self.fill(Rect::new(x, y, width, thickness), tone);
        self.fill(Rect::new(x, y + height - thickness, width, thickness), tone);
        self.fill(Rect::new(x, y, thickness, height), tone);
        self.fill(Rect::new(x + width - thickness, y, thickness, height), tone);
    }

    /// Places continuous-tone pixels, row by row, and marks the area for dithering.
    ///
    /// # Errors
    ///
    /// [`Error::ImageSize`] when `gray` does not hold one value per pixel of `area`.
    pub fn image(&mut self, area: Rect, gray: &[u8]) -> Result<()> {
        if gray.len() != area.pixels() {
            return Err(Error::ImageSize {
                expected: area.pixels(),
                actual: gray.len(),
            });
        }
        let (columns, rows) = self.clip(area);
        let stride = area.width as usize;
        for y in rows {
            let source_row = (y as i32 - area.y) as usize * stride;
            for x in columns.clone() {
                let index = y * self.size.width as usize + x;
                self.pixels[index] = gray[source_row + (x as i32 - area.x) as usize];
                self.image_mask[index] = true;
            }
        }
        Ok(())
    }

    /// Mixes a tone into one pixel by `coverage`, where 255 replaces it.
    pub(crate) fn blend(&mut self, x: i32, y: i32, coverage: u8, tone: Tone) {
        let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
            return;
        };
        if x >= self.size.width || y >= self.size.height {
            return;
        }
        let index = self.index(x, y);
        self.pixels[index] = mix(self.pixels[index], tone.gray(), coverage);
    }

    pub(crate) fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub(crate) fn image_mask(&self) -> &[bool] {
        &self.image_mask
    }

    fn index(&self, x: u32, y: u32) -> usize {
        y as usize * self.size.width as usize + x as usize
    }

    fn clip(&self, area: Rect) -> (Range<usize>, Range<usize>) {
        let span = |start: i32, length: i32, limit: u32| {
            let limit = i64::from(limit);
            let from = i64::from(start).clamp(0, limit);
            let to = (i64::from(start) + i64::from(length)).clamp(from, limit);
            from as usize..to as usize
        };
        (
            span(area.x, area.width, self.size.width),
            span(area.y, area.height, self.size.height),
        )
    }
}

/// `over` laid on `under` by `coverage`, where 255 hides `under`.
pub(crate) fn mix(under: u8, over: u8, coverage: u8) -> u8 {
    let (under, over, coverage) = (u32::from(under), u32::from(over), u32::from(coverage));
    ((under * (255 - coverage) + over * coverage + 127) / 255) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    fn canvas() -> Canvas {
        Canvas::new(Size::new(8, 6))
    }

    #[test]
    fn starts_as_paper() {
        let canvas = canvas();
        assert!(canvas.pixels().iter().all(|&gray| gray == 255));
        assert!(canvas.image_mask().iter().all(|&image| !image));
    }

    #[test]
    fn fill_covers_area() {
        let mut canvas = canvas();
        canvas.fill(Rect::new(2, 1, 3, 2), Tone::Dark);
        assert_eq!(canvas.gray_at(2, 1), Some(85));
        assert_eq!(canvas.gray_at(4, 2), Some(85));
        assert_eq!(canvas.gray_at(5, 2), Some(255));
        assert_eq!(canvas.gray_at(2, 3), Some(255));
        assert_eq!(canvas.pixels().iter().filter(|&&g| g == 85).count(), 6);
    }

    #[test]
    fn fill_clips() {
        let mut canvas = canvas();
        canvas.fill(Rect::new(-4, -4, 6, 6), Tone::Ink);
        canvas.fill(Rect::new(6, 4, 100, 100), Tone::Ink);
        canvas.fill(Rect::new(20, 20, 5, 5), Tone::Ink);
        canvas.fill(Rect::new(3, 3, -2, 2), Tone::Ink);
        assert_eq!(canvas.pixels().iter().filter(|&&g| g == 0).count(), 4 + 4);
    }

    #[test]
    fn outline_leaves_centre() {
        let mut canvas = canvas();
        canvas.outline(Rect::new(0, 0, 8, 6), 1, Tone::Ink);
        assert_eq!(canvas.gray_at(0, 3), Some(0));
        assert_eq!(canvas.gray_at(7, 5), Some(0));
        assert_eq!(canvas.gray_at(3, 3), Some(255));
        assert_eq!(canvas.pixels().iter().filter(|&&g| g == 0).count(), 24);
    }

    #[test]
    fn blend_mixes() {
        let mut canvas = canvas();
        canvas.blend(1, 1, 255, Tone::Ink);
        canvas.blend(2, 1, 128, Tone::Ink);
        canvas.blend(3, 1, 0, Tone::Ink);
        canvas.blend(-1, 1, 255, Tone::Ink);
        canvas.blend(8, 1, 255, Tone::Ink);
        assert_eq!(canvas.gray_at(1, 1), Some(0));
        assert_eq!(canvas.gray_at(2, 1), Some(127));
        assert_eq!(canvas.gray_at(3, 1), Some(255));
    }

    #[test]
    fn image_marks_area() {
        let mut canvas = canvas();
        canvas
            .image(Rect::new(6, 4, 3, 2), &[10, 20, 30, 40, 50, 60])
            .unwrap();
        assert_eq!(canvas.gray_at(6, 4), Some(10));
        assert_eq!(canvas.gray_at(7, 5), Some(50));
        assert_eq!(canvas.image_mask().iter().filter(|&&m| m).count(), 4);
    }

    #[test]
    fn image_length_checked() {
        let result = canvas().image(Rect::new(0, 0, 2, 2), &[0; 3]);
        assert!(matches!(
            result,
            Err(Error::ImageSize {
                expected: 4,
                actual: 3
            })
        ));
    }

    #[test]
    fn outside_is_none() {
        assert_eq!(canvas().gray_at(8, 0), None);
        assert_eq!(canvas().gray_at(0, 6), None);
    }
}

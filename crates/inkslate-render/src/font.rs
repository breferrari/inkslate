use fontdue::{Font, FontSettings};

use crate::{Canvas, Error, Result, Tone};

const ELLIPSIS: char = '…';

/// The weights of the bundled interface typeface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weight {
    /// Weight 500.
    Medium,
    /// Weight 600.
    SemiBold,
    /// Weight 700.
    Bold,
}

/// Which point of a line of text sits at the given x position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    /// The left edge.
    Left,
    /// The middle.
    Center,
    /// The right edge.
    Right,
}

/// How a run of text is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextStyle {
    /// The typeface weight.
    pub weight: Weight,
    /// The font size in pixels.
    pub px: f32,
    /// The gray level.
    pub tone: Tone,
}

/// The bundled typeface, Noto Sans, so every host draws the same frame.
#[derive(Debug)]
pub struct Fonts {
    medium: Font,
    semibold: Font,
    bold: Font,
}

impl Fonts {
    /// Parses the bundled fonts. Do this once and share the result.
    ///
    /// # Errors
    ///
    /// [`Error::Font`] if a bundled file is not a usable font.
    pub fn load() -> Result<Self> {
        let parse =
            |bytes: &[u8]| Font::from_bytes(bytes, FontSettings::default()).map_err(Error::Font);
        Ok(Self {
            medium: parse(include_bytes!("../fonts/NotoSans-Medium.ttf"))?,
            semibold: parse(include_bytes!("../fonts/NotoSans-SemiBold.ttf"))?,
            bold: parse(include_bytes!("../fonts/NotoSans-Bold.ttf"))?,
        })
    }

    /// The width of a line of text in pixels.
    #[must_use]
    pub fn width(&self, text: &str, weight: Weight, px: f32) -> f32 {
        let font = self.font(weight);
        text.chars()
            .map(|character| font.metrics(character, px).advance_width)
            .sum()
    }

    /// Draws one line of text with its baseline at `baseline`.
    pub fn draw(
        &self,
        canvas: &mut Canvas,
        text: &str,
        (x, baseline): (i32, i32),
        style: TextStyle,
        align: Align,
    ) {
        let TextStyle { weight, px, tone } = style;
        let width = self.width(text, weight, px);
        let mut pen = match align {
            Align::Left => x as f32,
            Align::Center => x as f32 - width / 2.0,
            Align::Right => x as f32 - width,
        };
        let font = self.font(weight);
        for character in text.chars() {
            let (metrics, coverage) = font.rasterize(character, px);
            let left = pen.round() as i32 + metrics.xmin;
            let top = baseline - metrics.ymin - metrics.height as i32;
            for (row, line) in coverage.chunks_exact(metrics.width.max(1)).enumerate() {
                for (column, &amount) in line.iter().enumerate() {
                    canvas.blend(left + column as i32, top + row as i32, amount, tone);
                }
            }
            pen += metrics.advance_width;
        }
    }

    /// The largest size at or below `px` at which `text` fits `max_width`,
    /// stepping down by `step` and stopping at `floor`.
    #[must_use]
    pub fn fitted_px(
        &self,
        text: &str,
        weight: Weight,
        px: f32,
        max_width: f32,
        floor: f32,
        step: f32,
    ) -> f32 {
        let mut size = px;
        while size > floor && self.width(text, weight, size) > max_width {
            size = (size - step).max(floor);
        }
        size
    }

    /// `text` broken into lines no wider than `max_width`, at spaces only.
    ///
    /// A single word wider than `max_width` keeps a line to itself.
    #[must_use]
    pub fn wrapped(&self, text: &str, weight: Weight, px: f32, max_width: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut line = String::new();
        for word in text.split_whitespace() {
            if line.is_empty() {
                line.push_str(word);
                continue;
            }
            let candidate = format!("{line} {word}");
            if self.width(&candidate, weight, px) > max_width {
                lines.push(std::mem::replace(&mut line, word.to_owned()));
            } else {
                line = candidate;
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
        lines
    }

    /// `text`, cut short with an ellipsis if it is wider than `max_width`.
    #[must_use]
    pub fn clipped(&self, text: &str, weight: Weight, px: f32, max_width: f32) -> String {
        if self.width(text, weight, px) <= max_width {
            return text.to_owned();
        }
        let font = self.font(weight);
        let mut budget = max_width - font.metrics(ELLIPSIS, px).advance_width;
        let mut kept = String::new();
        for character in text.chars() {
            budget -= font.metrics(character, px).advance_width;
            if budget < 0.0 {
                break;
            }
            kept.push(character);
        }
        let mut clipped = kept.trim_end().to_owned();
        clipped.push(ELLIPSIS);
        clipped
    }

    fn font(&self, weight: Weight) -> &Font {
        match weight {
            Weight::Medium => &self.medium,
            Weight::SemiBold => &self.semibold,
            Weight::Bold => &self.bold,
        }
    }
}

#[cfg(test)]
mod tests {
    use inkslate_core::Size;

    use super::*;

    fn ink_bounds(canvas: &Canvas) -> Option<(u32, u32, u32, u32)> {
        let Size { width, height } = canvas.size();
        let dark = |x, y| canvas.gray_at(x, y).is_some_and(|gray| gray < 128);
        let columns: Vec<u32> = (0..width)
            .filter(|&x| (0..height).any(|y| dark(x, y)))
            .collect();
        let rows: Vec<u32> = (0..height)
            .filter(|&y| (0..width).any(|x| dark(x, y)))
            .collect();
        Some((
            *columns.first()?,
            *rows.first()?,
            *columns.last()?,
            *rows.last()?,
        ))
    }

    fn bold(px: f32) -> TextStyle {
        TextStyle {
            weight: Weight::Bold,
            px,
            tone: Tone::Ink,
        }
    }

    #[test]
    fn width_scales_with_size() {
        let fonts = Fonts::load().unwrap();
        let small = fonts.width("Release review", Weight::Bold, 20.0);
        let large = fonts.width("Release review", Weight::Bold, 40.0);
        assert!(small > 100.0);
        assert!((large / small - 2.0).abs() < 0.05);
        assert_eq!(fonts.width("", Weight::Bold, 20.0), 0.0);
    }

    #[test]
    fn heavier_is_wider() {
        let fonts = Fonts::load().unwrap();
        let medium = fonts.width("inkslate", Weight::Medium, 30.0);
        let semibold = fonts.width("inkslate", Weight::SemiBold, 30.0);
        let bold = fonts.width("inkslate", Weight::Bold, 30.0);
        assert!(medium < semibold && semibold < bold);
    }

    #[test]
    fn text_sits_on_baseline() {
        let fonts = Fonts::load().unwrap();
        let mut canvas = Canvas::new(Size::new(200, 100));
        fonts.draw(&mut canvas, "HELLO", (10, 60), bold(40.0), Align::Left);
        let (left, top, right, bottom) = ink_bounds(&canvas).unwrap();
        assert!((10..16).contains(&left));
        assert!((58..=60).contains(&bottom));
        assert!((28..36).contains(&top));
        assert!(right > 100 && right < 160);
    }

    #[test]
    fn alignment_anchors() {
        let fonts = Fonts::load().unwrap();
        let bounds = |align| {
            let mut canvas = Canvas::new(Size::new(300, 60));
            fonts.draw(&mut canvas, "HELLO", (150, 45), bold(30.0), align);
            ink_bounds(&canvas).unwrap()
        };
        let (left, ..) = bounds(Align::Left);
        let (_, _, right, _) = bounds(Align::Right);
        let (centre_left, _, centre_right, _) = bounds(Align::Center);
        assert!(left >= 150);
        assert!(right <= 150);
        assert!((i64::from(centre_left + centre_right) / 2 - 150).abs() <= 2);
    }

    #[test]
    fn drawing_off_canvas_is_safe() {
        let fonts = Fonts::load().unwrap();
        let mut canvas = Canvas::new(Size::new(40, 20));
        fonts.draw(
            &mut canvas,
            "clipped text",
            (-30, 5),
            bold(40.0),
            Align::Left,
        );
        fonts.draw(
            &mut canvas,
            "clipped text",
            (30, 60),
            bold(40.0),
            Align::Left,
        );
    }

    #[test]
    fn fitting_shrinks() {
        let fonts = Fonts::load().unwrap();
        let text = "A much longer headline than fits";
        let fitted = fonts.fitted_px(text, Weight::Bold, 54.0, 440.0, 20.0, 2.0);
        assert!(fitted < 54.0);
        assert!(fonts.width(text, Weight::Bold, fitted) <= 440.0);
        assert_eq!(
            fonts.fitted_px("Short", Weight::Bold, 54.0, 440.0, 20.0, 2.0),
            54.0
        );
        assert_eq!(
            fonts.fitted_px(text, Weight::Bold, 54.0, 10.0, 20.0, 2.0),
            20.0
        );
    }

    #[test]
    fn clipping_adds_ellipsis() {
        let fonts = Fonts::load().unwrap();
        let text = "Job 1842 packing artifacts for release";
        let clipped = fonts.clipped(text, Weight::Medium, 20.0, 200.0);
        assert!(clipped.ends_with('…'));
        assert!(clipped.len() < text.len());
        assert!(fonts.width(&clipped, Weight::Medium, 20.0) <= 200.0);
        assert_eq!(fonts.clipped("Short", Weight::Medium, 20.0, 200.0), "Short");
    }

    #[test]
    fn wrapping_breaks_at_spaces() {
        let fonts = Fonts::load().unwrap();
        let text = "Tag v0.1.0 published and the changelog is out";
        let lines = fonts.wrapped(text, Weight::Medium, 26.0, 300.0);
        assert!(lines.len() > 1);
        assert_eq!(lines.join(" "), text);
        for line in &lines {
            assert!(fonts.width(line, Weight::Medium, 26.0) <= 300.0, "{line}");
        }
        assert_eq!(
            fonts.wrapped("  ", Weight::Medium, 26.0, 300.0),
            Vec::<String>::new()
        );
        assert_eq!(
            fonts.wrapped("unbreakable", Weight::Medium, 26.0, 10.0),
            ["unbreakable"]
        );
    }

    #[test]
    fn layout_characters_exist() {
        let fonts = Fonts::load().unwrap();
        for character in ['·', '…', '°', 'é', 'ß', '—'] {
            assert_ne!(fonts.medium.lookup_glyph_index(character), 0, "{character}");
        }
    }
}

use crate::{Align, Canvas, Fit, Fonts, Picture, Rect, TextStyle, Tone, Weight};

/// The short side, in pixels, that the type scale is specified against.
const REFERENCE_SHORT_SIDE: f32 = 480.0;

/// Draws layout elements on a canvas, scaling reference measurements to its size.
pub(crate) struct Painter<'a> {
    canvas: &'a mut Canvas,
    fonts: &'a Fonts,
    scale: f32,
}

impl<'a> Painter<'a> {
    pub(crate) fn new(canvas: &'a mut Canvas, fonts: &'a Fonts) -> Self {
        let size = canvas.size();
        let scale = size.width.min(size.height) as f32 / REFERENCE_SHORT_SIDE;
        Self {
            canvas,
            fonts,
            scale,
        }
    }

    pub(crate) fn width(&self) -> i32 {
        self.canvas.size().width as i32
    }

    pub(crate) fn height(&self) -> i32 {
        self.canvas.size().height as i32
    }

    pub(crate) fn is_landscape(&self) -> bool {
        self.width() > self.height()
    }

    /// A reference measurement scaled to this canvas.
    pub(crate) fn px(&self, reference: f32) -> i32 {
        (reference * self.scale).round() as i32
    }

    pub(crate) fn style(&self, weight: Weight, reference_px: f32, tone: Tone) -> TextStyle {
        TextStyle {
            weight,
            px: (reference_px * self.scale).round(),
            tone,
        }
    }

    pub(crate) fn outline(&mut self, area: Rect, thickness: i32, tone: Tone) {
        self.canvas.outline(area, thickness, tone);
    }

    /// Draws a picture scaled into `area`, to be dithered.
    pub(crate) fn picture(&mut self, picture: &Picture, area: Rect, fit: Fit) {
        let (placed, gray) = picture.placed(area, fit);
        let _ = self.canvas.image(placed, &gray);
    }

    pub(crate) fn fill(&mut self, area: Rect, tone: Tone) {
        self.canvas.fill(area, tone);
    }

    pub(crate) fn text(&mut self, text: &str, x: i32, baseline: i32, style: TextStyle) {
        self.text_aligned(text, x, baseline, style, Align::Left);
    }

    pub(crate) fn text_aligned(
        &mut self,
        text: &str,
        x: i32,
        baseline: i32,
        style: TextStyle,
        align: Align,
    ) {
        self.fonts
            .draw(self.canvas, text, (x, baseline), style, align);
    }

    pub(crate) fn text_width(&self, text: &str, style: TextStyle) -> i32 {
        self.fonts.width(text, style.weight, style.px).ceil() as i32
    }

    /// `style`, shrunk until `text` fits `max_width` or reaches the smallest
    /// headline size.
    pub(crate) fn fit(&self, text: &str, style: TextStyle, max_width: i32) -> TextStyle {
        let floor = self.px(20.0) as f32;
        let step = self.px(2.0).max(1) as f32;
        let px = self
            .fonts
            .fitted_px(text, style.weight, style.px, max_width as f32, floor, step);
        TextStyle { px, ..style }
    }

    /// `text` as at most `max_lines` lines that fit `max_width`. Text that
    /// does not fit ends in an ellipsis.
    pub(crate) fn wrap(
        &self,
        text: &str,
        style: TextStyle,
        max_width: i32,
        max_lines: usize,
    ) -> Vec<String> {
        let mut lines = self
            .fonts
            .wrapped(text, style.weight, style.px, max_width as f32);
        if lines.len() > max_lines {
            let rest = lines.split_off(max_lines.saturating_sub(1)).join(" ");
            lines.push(rest);
        }
        lines
            .iter()
            .map(|line| self.clip(line, style, max_width))
            .collect()
    }

    pub(crate) fn clip(&self, text: &str, style: TextStyle, max_width: i32) -> String {
        self.fonts
            .clipped(text, style.weight, style.px, max_width as f32)
    }
}

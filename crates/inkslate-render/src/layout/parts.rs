use super::focus::Sessions;
use super::painter::Painter;
use crate::{Align, Rect, TextStyle, Tone, Weight};

const BAND: f32 = 54.0;
const MARGIN: f32 = 16.0;
const GAP: f32 = 16.0;
const TIGHT: f32 = 4.0;
const DIGIT: f32 = 72.0;
/// Four digits, their three gaps, and the colon with its two, in the
/// reference measure of one digit's width.
const CLOCK: f32 = 4.0 * DIGIT + 5.0 * 10.0 + 12.0;

/// Which segments of a seven-segment digit are lit, from the top clockwise
/// and then the middle: a, b, c, d, e, f, g.
const SEGMENTS: [[bool; 7]; 10] = [
    [true, true, true, true, true, true, false],
    [false, true, true, false, false, false, false],
    [true, true, false, true, true, false, true],
    [true, true, true, true, false, false, true],
    [false, true, true, false, false, true, true],
    [true, false, true, true, false, true, true],
    [true, false, true, true, true, true, true],
    [true, true, true, false, false, false, false],
    [true, true, true, true, true, true, true],
    [true, true, true, true, false, true, true],
];

/// How a text is set.
#[derive(Clone, Copy)]
pub(crate) enum Face {
    Small,
    Body,
    Bold,
}

impl Face {
    fn px(self) -> f32 {
        match self {
            Face::Small => 16.0,
            Face::Body | Face::Bold => 24.0,
        }
    }

    fn weight(self) -> Weight {
        match self {
            Face::Small | Face::Body => Weight::Medium,
            Face::Bold => Weight::Bold,
        }
    }
}

/// What sits at the right edge of a heading.
pub(crate) enum Trailing<'a> {
    Pill(&'a str),
    Time(&'a str),
}

/// A strip of the frame that parts are stacked in, top to bottom.
pub(crate) struct Column {
    x: i32,
    y: i32,
    room: i32,
    bottom: i32,
    gap: i32,
    started: bool,
}

impl Column {
    /// Keeps `height` pixels at the end of the column free, until
    /// [`Column::release`] is called with the same height.
    pub(crate) fn reserve(&mut self, height: i32) {
        self.bottom -= height;
    }

    pub(crate) fn release(&mut self, height: i32) {
        self.bottom += height;
    }

    /// Moves to where the next part starts. `false` when fewer than `needed`
    /// pixels are left for it.
    fn open(&mut self, needed: i32) -> bool {
        let y = if self.started {
            self.y + self.gap
        } else {
            self.y
        };
        if y + needed > self.bottom {
            return false;
        }
        self.y = y;
        self.started = true;
        true
    }
}

/// The columns of a page: one, or two side by side.
pub(crate) struct Columns {
    pub(crate) main: Column,
    side: Option<Column>,
}

impl Columns {
    pub(crate) fn are_two(&self) -> bool {
        self.side.is_some()
    }

    /// Where what follows the main part goes: beside it, or else under it.
    pub(crate) fn rest(&mut self) -> &mut Column {
        self.side.as_mut().unwrap_or(&mut self.main)
    }
}

impl Painter<'_> {
    /// Draws the band with the screen's name and, in its corner, when the
    /// payload was set. Returns the y under it.
    pub(crate) fn band(&mut self, name: &str, stamp: Option<&str>) -> i32 {
        let height = self.px(BAND);
        let margin = self.px(MARGIN);
        self.fill(Rect::new(0, 0, self.width(), height), Tone::Ink);

        let mut room = self.width() - margin * 2;
        if let Some(stamp) = stamp {
            let style = self.style(Weight::Medium, 16.0, Tone::Paper);
            let corner = self.clip(&format!("as of {stamp}"), style, room / 2);
            room -= self.text_width(&corner, style) + margin;
            let right = self.width() - margin;
            self.text_aligned(&corner, right, self.px(33.0), style, Align::Right);
        }
        let style = self.style(Weight::Bold, 24.0, Tone::Paper);
        let name = self.clip(name, style, room);
        self.text(&name, margin, self.px(36.0), style);
        height
    }

    /// The whole frame under `top` as one column.
    pub(crate) fn page(&self, top: i32) -> Column {
        let margin = self.px(MARGIN);
        Column {
            x: margin,
            y: top + margin,
            room: self.width() - margin * 2,
            bottom: self.height() - margin,
            gap: self.px(GAP),
            started: false,
        }
    }

    /// The frame under `top`, in two columns when it is wide and there is
    /// something to put in the second.
    pub(crate) fn columns(&self, top: i32, two: bool) -> Columns {
        if two && self.is_landscape() {
            let (main, side) = self.halves(top);
            Columns {
                main,
                side: Some(side),
            }
        } else {
            Columns {
                main: self.page(top),
                side: None,
            }
        }
    }

    /// The frame under `top` as a left and a right column.
    pub(crate) fn halves(&self, top: i32) -> (Column, Column) {
        let margin = self.px(MARGIN);
        let room = (self.width() - margin * 3) / 2;
        let left = Column {
            room,
            ..self.page(top)
        };
        let right = Column {
            x: margin * 2 + room,
            room,
            ..self.page(top)
        };
        (left, right)
    }

    /// Draws `text` wrapped to the column, cut at `max_lines` and at the
    /// column's end.
    pub(crate) fn says(&mut self, column: &mut Column, text: &str, face: Face, max_lines: usize) {
        self.says_after(column, self.px(GAP), text, face, max_lines);
    }

    /// As [`Painter::says`], close under the part before it.
    pub(crate) fn says_close(
        &mut self,
        column: &mut Column,
        text: &str,
        face: Face,
        max_lines: usize,
    ) {
        self.says_after(column, self.px(TIGHT), text, face, max_lines);
    }

    fn says_after(
        &mut self,
        column: &mut Column,
        gap: i32,
        text: &str,
        face: Face,
        max_lines: usize,
    ) {
        if text.trim().is_empty() {
            return;
        }
        let line_height = self.px(face.px() * 1.3);
        let gap = std::mem::replace(&mut column.gap, gap);
        let opened = column.open(line_height);
        column.gap = gap;
        if !opened {
            return;
        }
        let fits = ((column.bottom - column.y) / line_height) as usize;
        let style = self.style(face.weight(), face.px(), Tone::Ink);
        let lines = self.wrap(text, style, column.room, max_lines.min(fits));
        for line in &lines {
            self.text(line, column.x, column.y + self.px(face.px()), style);
            column.y += line_height;
        }
    }

    /// The height of a rule and one bold line under it, with their gaps.
    pub(crate) fn closing_height(&self) -> i32 {
        self.px(GAP) * 2 + self.px(2.0).max(1) + self.px(Face::Bold.px() * 1.3)
    }

    /// Draws a bold name at the left and something at the right, on one line.
    pub(crate) fn heading(&mut self, column: &mut Column, name: &str, trailing: &Trailing<'_>) {
        let line_height = self.px(Face::Bold.px() * 1.3);
        if !column.open(line_height) {
            return;
        }
        let right = column.x + column.room;
        let taken = match trailing {
            Trailing::Pill(label) => self.pill(label, right, column.y + self.px(3.0)),
            Trailing::Time(time) => {
                let style = self.style(Weight::Medium, 16.0, Tone::Ink);
                let time = self.clip(time, style, column.room / 2);
                let baseline = column.y + self.px(Face::Bold.px());
                self.text_aligned(&time, right, baseline, style, Align::Right);
                self.text_width(&time, style)
            }
        };
        let style = self.style(Weight::Bold, Face::Bold.px(), Tone::Ink);
        let name = self.clip(name, style, column.room - taken - self.px(12.0));
        self.text(&name, column.x, column.y + self.px(Face::Bold.px()), style);
        column.y += line_height;
    }

    /// Draws an outlined label with its right edge at `right`. Returns its
    /// width.
    fn pill(&mut self, label: &str, right: i32, top: i32) -> i32 {
        if label.trim().is_empty() {
            return 0;
        }
        let style = self.style(Weight::Bold, 14.0, Tone::Ink);
        let inset = self.px(10.0);
        let label = self.clip(label, style, self.width() / 3);
        let width = self.text_width(&label, style) + inset * 2;
        let area = Rect::new(right - width, top, width, self.px(26.0));
        self.outline(area, self.px(2.0).max(1), Tone::Ink);
        let centre = right - width / 2;
        self.text_aligned(&label, centre, top + self.px(18.0), style, Align::Center);
        width
    }

    /// Draws a line across the column.
    pub(crate) fn rule(&mut self, column: &mut Column) {
        let thickness = self.px(2.0).max(1);
        if column.open(thickness) {
            let area = Rect::new(column.x, column.y, column.room, thickness);
            self.fill(area, Tone::Ink);
            column.y += thickness;
        }
    }

    /// Draws one square per planned session, filled when done.
    pub(crate) fn squares(&mut self, column: &mut Column, sessions: Sessions) {
        let side = self.px(22.0);
        if !column.open(side) {
            return;
        }
        let pitch = side + self.px(10.0);
        for (slot, index) in (0..).zip(0..sessions.total) {
            let area = Rect::new(column.x + slot * pitch, column.y, side, side);
            if index < sessions.done {
                self.fill(area, Tone::Ink);
            } else {
                self.outline(area, self.px(2.0).max(1), Tone::Ink);
            }
        }
        column.y += side;
    }

    /// Draws a time in seven-segment digits, as wide as the column allows.
    pub(crate) fn digits(&mut self, column: &mut Column, hours: u32, minutes: u32) {
        let width = self
            .px(DIGIT)
            .min((column.room as f32 * DIGIT / CLOCK) as i32);
        let (height, stroke, gap) = (width * 2, width / 6, width * 10 / 72);
        if width < 6 || !column.open(height) {
            return;
        }
        let mut x = column.x;
        let tens = (hours >= 10).then_some(hours / 10);
        for value in tens.into_iter().chain([hours % 10]) {
            self.digit(value, Rect::new(x, column.y, width, height), stroke);
            x += width + gap;
        }
        for dot in [height / 3, height * 2 / 3] {
            let area = Rect::new(x, column.y + dot - stroke / 2, stroke, stroke);
            self.fill(area, Tone::Ink);
        }
        x += stroke + gap;
        for value in [minutes / 10 % 10, minutes % 10] {
            self.digit(value, Rect::new(x, column.y, width, height), stroke);
            x += width + gap;
        }
        column.y += height;
    }

    fn digit(&mut self, value: u32, area: Rect, stroke: i32) {
        let Rect {
            x,
            y,
            width,
            height,
        } = area;
        let half = height / 2;
        let tall = half + stroke / 2;
        let middle = y + half - stroke / 2;
        let right = x + width - stroke;
        let segments = [
            Rect::new(x, y, width, stroke),
            Rect::new(right, y, stroke, tall),
            Rect::new(right, middle, stroke, height - half + stroke / 2),
            Rect::new(x, y + height - stroke, width, stroke),
            Rect::new(x, middle, stroke, height - half + stroke / 2),
            Rect::new(x, y, stroke, tall),
            Rect::new(x, middle, width, stroke),
        ];
        let lit = SEGMENTS[value as usize % 10];
        for (segment, lit) in segments.into_iter().zip(lit) {
            if lit {
                self.fill(segment, Tone::Ink);
            }
        }
    }

    /// Draws what `inside` draws in a heavy outline, with `label` on ink in
    /// its top left corner.
    pub(crate) fn card(
        &mut self,
        column: &mut Column,
        label: &str,
        inside: impl FnOnce(&mut Self, &mut Column),
    ) {
        let inset = self.px(12.0);
        let plate = self.px(24.0);
        let head = plate + self.px(8.0);
        if !column.open(head + self.px(Face::Body.px() * 1.3) + inset) {
            return;
        }
        let top = column.y;
        let mut inner = Column {
            x: column.x + inset,
            y: top + head,
            room: column.room - inset * 2,
            bottom: column.bottom - inset,
            gap: self.px(8.0),
            started: false,
        };
        inside(self, &mut inner);
        let bottom = inner.y + inset;
        let area = Rect::new(column.x, top, column.room, bottom - top);
        self.outline(area, self.px(3.0).max(1), Tone::Ink);

        let style: TextStyle = self.style(Weight::Bold, 14.0, Tone::Paper);
        let label = self.clip(label, style, inner.room);
        let width = self.text_width(&label, style) + self.px(16.0);
        self.fill(Rect::new(column.x, top, width, plate), Tone::Ink);
        self.text(&label, column.x + self.px(8.0), top + self.px(17.0), style);
        column.y = bottom;
    }

    /// Draws a picture in a square at the top of the column, leaving `keep`
    /// pixels under it.
    pub(crate) fn square_picture(
        &mut self,
        column: &mut Column,
        picture: &crate::Picture,
        keep: i32,
    ) {
        let side = column.room.min(column.bottom - column.y - keep);
        if side < self.px(80.0) || !column.open(side) {
            return;
        }
        let area = Rect::new(column.x, column.y, side, side);
        self.picture(picture, area, crate::Fit::Cover);
        column.y += side;
    }

    /// Draws the payload-age stamp at the bottom, starting at `x`.
    pub(crate) fn stamp(&mut self, stamp: &str, x: i32) {
        let style = self.style(Weight::SemiBold, 20.0, Tone::Dark);
        self.text(stamp, x, self.height() - self.px(20.0), style);
    }
}

//! A screen as the host describes it, read straight into views: one
//! component a line, a child one space deeper than its parent. The host's
//! answer time and tag, its last lines, are taken off before a description is
//! read.
//!
//! ```text
//! inkslate 3
//! band FOCUS
//! text bold Live dock on dessen
//! squares 3 4
//! digits 14 35
//! card NEXT
//!  text body Record the demo
//! ```
//!
//! A page with keys is version 4, and one with a picture version 5: `key`
//! lines, and no `button`.
//!
//! Stacks take their children as a `Vec` here and on the screen: every other
//! iterator, each length of array included, is one more copy of `extend`.

use alloc::vec;
use alloc::vec::Vec;

use xpui::prelude::*;
use xpui::{
    Alignment, AnyView, Canvas, Description, Divider, Edges, Font, HStack, INFINITY, Ink, NATURAL,
    Paint, Pen, Rect, Renderer, Shape, Size, Spacer, TextAlignment, VStack,
};

use crate::host;
use crate::screen::Msg;

/// The first line of a description is this and its version: 3, 4 with keys, or
/// 5 with a picture, which may have keys too.
const FORMAT: &str = "inkslate ";

/// The most squares one row holds.
const MAX_SQUARES: u32 = 8;
/// The side of one session square, and the room between two.
const SQUARE: i32 = 22;
const SQUARE_GAP: i32 = 10;
/// The width of one digit of a time. It is twice as tall.
const DIGIT: i32 = 72;
/// The side of one dot between hours and minutes.
const DOT: i32 = 12;
/// The height of a button.
const BUTTON: i32 = 88;
/// The height of a macropad's key: two rows fit on a panel 480 px high.
const KEY: i32 = 160;

/// How a page's buttons, or a macropad's keys, are drawn.
#[derive(Clone, Copy, Default)]
pub struct Buttons {
    /// The page's tag verified, so its buttons may be pressed.
    pub live: bool,
    /// The button that waits for its second tap.
    pub armed: Option<u8>,
    /// The button whose press is on its way to the host.
    pub sending: Option<u8>,
    /// The focus goes to the first button, when it is on none.
    pub opening: bool,
}

/// Why a description was not read.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refused {
    /// Not a description, or one of a version this app does not read.
    Version,
    /// A line this app does not understand.
    Line,
}

/// The lines of a description, found a byte at a time: the standard line
/// and pattern searches cost more memory than the app has to give.
struct Lines<'a> {
    text: &'a str,
    at: usize,
    /// How many cards and buttons have been read so far.
    cards: u8,
    buttons: u8,
    /// Its version has keys and no button.
    keys: bool,
}

impl<'a> Lines<'a> {
    fn new(text: &'a str) -> Self {
        Lines {
            text,
            at: 0,
            cards: 0,
            buttons: 0,
            keys: keys(text),
        }
    }

    #[inline(never)]
    fn end(&self) -> usize {
        let rest = self.text.as_bytes().get(self.at..).unwrap_or_default();
        let length = rest.iter().position(|&byte| byte == b'\n');
        self.at + length.unwrap_or(rest.len())
    }

    fn peek(&self) -> Option<&'a str> {
        (self.at < self.text.len())
            .then(|| self.text.get(self.at..self.end()))
            .flatten()
    }

    fn step(&mut self) {
        self.at = self.end() + 1;
    }
}

/// Whether `text` is of a version that has keys and no buttons.
#[inline(never)]
pub fn keys(text: &str) -> bool {
    matches!(text.as_bytes().get(FORMAT.len()), Some(b'4' | b'5'))
}

/// The first word of `said`, and what follows it.
#[inline(never)]
pub fn word(said: &str) -> (&str, &str) {
    let at = said.bytes().position(|byte| byte == b' ');
    at.and_then(|at| Some((said.get(..at)?, said.get(at + 1..)?)))
        .unwrap_or((said, ""))
}

/// A whole number of at most four digits.
fn number(said: &str) -> Option<u32> {
    if said.is_empty() || said.len() > 4 {
        return None;
    }
    said.bytes().try_fold(0, |sum, byte| {
        byte.is_ascii_digit()
            .then(|| sum * 10 + u32::from(byte - b'0'))
    })
}

/// Two whole numbers with a space between.
fn pair(said: &str) -> Option<(u32, u32)> {
    let (first, second) = word(said);
    Some((number(first)?, number(second)?))
}

/// `view` as the one type this app outlines and fills. The toolkit's code for an outline
/// or a fill is copied for every type of view it goes on.
fn same_type<'a>(view: impl View<Msg> + 'a) -> impl View<Msg> + 'a {
    view.padding(0)
}

/// Small bold words in paper on an ink plate of this shape.
pub fn plate(words: &str, pad: (i32, i32), shape: Shape) -> AnyView<'_, Msg> {
    Text::new(words)
        .font(Font::ui_small())
        .bold()
        .foreground(Ink::White)
        .padding_edges(Edges::HORIZONTAL, pad.0)
        .padding_edges(Edges::VERTICAL, pad.1)
        .background(shape, Ink::Black)
        .boxed()
}

/// What the app draws by itself. It is one type, for the toolkit's code for a canvas is
/// copied for each.
#[derive(Clone, Copy)]
enum Drawing {
    /// A time in large digits, with two dots between hours and minutes.
    Time { hours: u32, minutes: u32 },
    /// Squares, the first `done` of `total` filled.
    Squares { done: i32, total: i32 },
    /// The host's picture of the whole panel.
    Whole,
    /// The page's picture with this identity. Nothing while the card has another.
    Cover([u8; 4]),
}

/// Segments lit for 0 to 9: bit 0 the top, then clockwise, bit 6 the middle.
const SEGMENTS: [u8; 10] = [0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f];
/// The thickness of a digit's strokes, and the room between two digits.
const THICK: i32 = DIGIT / 5;
const DIGIT_GAP: i32 = 10;
/// Where each segment starts in a digit, and whether it lies across.
const STROKES: [(i32, i32, bool); 7] = [
    (0, 0, true),
    (DIGIT - THICK, 0, false),
    (DIGIT - THICK, DIGIT, false),
    (0, DIGIT * 2 - THICK, true),
    (0, DIGIT, false),
    (0, 0, false),
    (0, DIGIT - THICK / 2, true),
];

impl Drawing {
    #[inline(never)]
    fn draw(self, pen: &Pen, bounds: Rect) {
        let (x, y) = (bounds.x(), bounds.y());
        let paint = |right, below, width, height, ink| {
            let rect = Rect::new(x + right, y + below, width, height);
            pen.fill(rect, Shape::Rect, ink);
        };
        let fill = |right, below, width, height| paint(right, below, width, height, Ink::Black);
        match self {
            Drawing::Time { hours, minutes } => {
                let mut left = 0;
                for (at, value) in [hours / 10, hours, minutes / 10, minutes]
                    .into_iter()
                    .enumerate()
                {
                    // An hour under 10 has one digit.
                    if at == 0 && value == 0 {
                        continue;
                    }
                    if at == 2 {
                        for down in 1..3 {
                            fill(left, down * (DIGIT * 2 / 3 - DOT / 2), DOT, DOT);
                        }
                        left += DOT + DIGIT_GAP;
                    }
                    let lit = SEGMENTS[(value % 10) as usize];
                    for (bit, (right, below, across)) in STROKES.into_iter().enumerate() {
                        if lit & (1 << bit) != 0 {
                            let (width, height) = if across {
                                (DIGIT, THICK)
                            } else {
                                (THICK, DIGIT)
                            };
                            fill(left + right, below, width, height);
                        }
                    }
                    left += DIGIT + DIGIT_GAP;
                }
            }
            Drawing::Squares { done, total } => {
                for at in 0..total {
                    let right = at * (SQUARE + SQUARE_GAP);
                    fill(right, 0, SQUARE, SQUARE);
                    if at >= done {
                        paint(right + 2, 2, SQUARE - 4, SQUARE - 4, Ink::White);
                    }
                }
            }
            Drawing::Whole => host::draw(pen, true, bounds),
            Drawing::Cover(id) => {
                if host::has_cover(&id) {
                    host::draw(pen, false, bounds);
                }
            }
        }
    }

    fn sized(self, width: i32, height: i32) -> AnyView<'static, Msg> {
        Canvas::new(move |pen: &Pen, bounds: Rect| self.draw(pen, bounds))
            .sized(move |_| Size::new(width, height))
            .boxed()
    }
}

/// The host's picture, as large as the panel.
pub fn whole_picture() -> AnyView<'static, Msg> {
    let panel = Renderer::screen_size();
    Drawing::Whole.sized(panel.width, panel.height)
}

/// The button at `place`, from its line after the word `button`, or the key from its line
/// after `key`: live when the page's tag verified, and else the same shape in a grey
/// outline that takes no tap. The buttons of a row share its width.
#[inline(never)]
fn button<'a>(said: &'a str, place: u8, buttons: &Buttons, key: bool) -> AnyView<'a, Msg> {
    let (style, said) = word(said);
    let mut words = word(said).1;
    let (mut taps, mut state) = ("2", "-");
    if key {
        (taps, words) = word(words);
        (state, words) = word(words);
    }
    let label = if buttons.sending == Some(place) {
        "Sending..."
    } else if buttons.armed == Some(place) {
        "Tap again"
    } else {
        words
    };
    let filled = buttons.live && style == "fill";
    let (ink, paint) = if filled {
        (Ink::White, Paint::Fill(Ink::Black))
    } else if buttons.live {
        (Ink::Black, Paint::Stroke(2, Ink::Black))
    } else {
        (Ink::Black, Paint::Stroke(2, Ink::Grey))
    };
    let text = Text::new(label).foreground(ink);
    let text = if buttons.live { text.bold() } else { text };
    let (shape, height, face) = if key {
        let text = text.wrap().multiline_alignment(TextAlignment::Center);
        let mut face = vec![text.boxed()];
        if state != "-" {
            let state = Text::new(state).font(Font::ui_small()).foreground(ink);
            face.push(state.boxed());
        }
        let face = VStack::new(8).align(Alignment::Center).extend(face);
        (Shape::Rounded(12), KEY, face.padding(12).boxed())
    } else {
        (Shape::Capsule, BUTTON, text.boxed())
    };
    let face =
        same_type(face.frame(NATURAL.height(height).max_width(INFINITY))).background(shape, paint);
    if !buttons.live {
        return face.boxed();
    }
    let press = if taps == "1" {
        Msg::Send(place)
    } else {
        Msg::Act(place)
    };
    let button = face
        .on_tap(press)
        .focus_ring()
        .shape(shape)
        .reported(false)
        .describe(Description::new("button", label).focus());
    if buttons.opening && place == 0 {
        button.default_focus().boxed()
    } else {
        button.boxed()
    }
}

/// The components at `depth`, each with the deeper lines under it.
fn children<'a>(
    lines: &mut Lines<'a>,
    depth: usize,
    buttons: &Buttons,
) -> Result<Vec<AnyView<'a, Msg>>, Refused> {
    let mut made = Vec::new();
    while let Some(line) = lines.peek() {
        let indent = line.bytes().take_while(|&byte| byte == b' ').count();
        let rest = line.get(indent..).unwrap_or_default();
        if rest.is_empty() {
            lines.step();
            continue;
        }
        if indent != depth {
            break;
        }
        let refused = Refused::Line;
        lines.step();
        let (kind, said) = word(rest);
        made.push(match kind {
            "v" | "h" => {
                let gap = number(said).ok_or(refused)? as i32;
                let inside = children(lines, depth + 1, buttons)?;
                if kind == "v" {
                    VStack::new(gap).extend(inside).boxed()
                } else {
                    HStack::new(gap)
                        .align(Alignment::Center)
                        .extend(inside)
                        .boxed()
                }
            }
            "card" => {
                lines.cards += 1;
                if lines.cards > 1 {
                    return Err(refused);
                }
                let label = HStack::new(0)
                    .extend(vec![
                        plate(said, (8, 4), Shape::Rect),
                        Spacer::new().boxed(),
                    ])
                    .boxed();
                let inside = VStack::new(8)
                    .extend(children(lines, depth + 1, buttons)?)
                    .padding(12)
                    .boxed();
                same_type(VStack::new(0).extend(vec![label, inside]))
                    .border(3)
                    .boxed()
            }
            "text" => {
                let (style, words) = word(said);
                let text = Text::new(words).wrap();
                match style {
                    "body" => text,
                    "bold" => text.bold(),
                    "small" => text.font(Font::ui_small()),
                    _ => return Err(refused),
                }
                .boxed()
            }
            "digits" => {
                let (hours, minutes) = pair(said).ok_or(refused)?;
                let digits = if hours >= 10 { 4 } else { 3 };
                let width = digits * (DIGIT + DIGIT_GAP) + DOT;
                Drawing::Time { hours, minutes }.sized(width, DIGIT * 2)
            }
            "squares" => match pair(said) {
                Some((done, total)) if total <= MAX_SQUARES => {
                    let (done, total) = (done as i32, total as i32);
                    Drawing::Squares { done, total }.sized(total * (SQUARE + SQUARE_GAP), SQUARE)
                }
                _ => return Err(refused),
            },
            "pill" => match word(said) {
                ("fill", label) => plate(label, (10, 4), Shape::Capsule),
                ("line", label) => Text::new(label)
                    .font(Font::ui_small())
                    .bold()
                    .padding_edges(Edges::HORIZONTAL, 10)
                    .padding_edges(Edges::VERTICAL, 4)
                    .border(2)
                    .boxed(),
                _ => return Err(refused),
            },
            "button" | "key" => {
                let key = kind == "key";
                if key != lines.keys {
                    return Err(refused);
                }
                let place = lines.buttons;
                lines.buttons += 1;
                button(said, place, buttons, key)
            }
            "picture" => {
                let (side, id) = word(said);
                let side = number(side).ok_or(refused)? as i32;
                let id = id.as_bytes().try_into().map_err(|_| refused)?;
                Drawing::Cover(id).sized(side, side)
            }
            "rule" => Divider::new().boxed(),
            "spacer" => Spacer::new().boxed(),
            _ => return Err(refused),
        });
    }
    Ok(made)
}

/// Steps over a page's identity and counter, the two lines after the band,
/// and gives them.
#[inline(never)]
fn mark<'a>(lines: &mut Lines<'a>) -> Option<(&'a str, &'a str)> {
    let page = lines.peek()?.strip_prefix("page ")?;
    lines.step();
    let count = lines.peek()?.strip_prefix("count ")?;
    lines.step();
    Some((page, count))
}

/// The lines of `text` after the band.
fn after_band(text: &str) -> Lines<'_> {
    let mut lines = Lines::new(text);
    lines.step();
    lines.step();
    lines
}

/// The identity and counter of the page `text` describes, if it has buttons.
pub fn identity(text: &str) -> Option<(&str, &str)> {
    mark(&mut after_band(text))
}

/// The button or key of `text` at `place`: its line from the action on.
pub fn button_at(text: &str, place: u8) -> Option<&str> {
    found(text, false, place)
}

/// The identity of the picture `text` names.
pub fn cover(text: &str) -> Option<&str> {
    found(text, true, 0)
}

/// The picture of `text`, or its button or key at `place`: its line from the
/// third word on.
#[inline(never)]
fn found(text: &str, picture: bool, place: u8) -> Option<&str> {
    let mut lines = after_band(text);
    let mut left = place;
    while let Some(line) = lines.peek() {
        lines.step();
        let (kind, said) = word(line.trim_ascii_start());
        if (kind == "picture") == picture && matches!(kind, "button" | "key" | "picture") {
            if left == 0 {
                return Some(word(said).1);
            }
            left -= 1;
        }
    }
    None
}

/// Whether the macropad `new` has a key at every place where `old` has one.
pub fn keeps_places(old: &str, new: &str) -> bool {
    (0..6).all(|at| button_at(new, at).is_some() || button_at(old, at).is_none())
}

/// Where the macropad `new` has the key that `old` has at `place`: one with the
/// same action, taps, and label.
pub fn same_key(old: &str, place: u8, new: &str) -> Option<u8> {
    let key = button_at(old, place)?;
    (0..6).find(|&at| button_at(new, at).is_some_and(|other| face(key).eq(face(other))))
}

/// A key's line from the action on, without the state, its third word.
fn face(key: &str) -> impl Iterator<Item = u8> {
    let mut spaces = 0;
    key.bytes().filter(move |&byte| {
        spaces += u32::from(byte == b' ');
        spaces != 2
    })
}

/// The band's name and the views of a description.
///
/// # Errors
///
/// [`Refused::Version`] unless the first line is a version this app
/// reads, and [`Refused::Line`] for a missing band, a component it does not
/// know in that version, or a second card.
pub fn read(text: &str, mut buttons: Buttons) -> Result<(&str, Vec<AnyView<'_, Msg>>), Refused> {
    let mut lines = Lines::new(text);
    let version = lines.peek().and_then(|line| line.strip_prefix(FORMAT));
    if !matches!(version.map(str::as_bytes), Some([b'3'..=b'5'])) {
        return Err(Refused::Version);
    }
    lines.step();
    let band = lines
        .peek()
        .and_then(|line| line.strip_prefix("band "))
        .ok_or(Refused::Line)?;
    lines.step();
    let marked = mark(&mut lines).is_some();
    buttons.live &= marked;
    let views = children(&mut lines, 0, &buttons)?;
    match lines.peek() {
        Some(_) => Err(Refused::Line),
        None => Ok((band, views)),
    }
}

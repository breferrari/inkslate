//! The app's one screen: what the host set for this reader.

use alloc::string::String;

use xpui::prelude::*;
use xpui::{
    Alignment, AnyView, ButtonStyle, Canvas, ContentUnavailable, Divider, Edges, Font, HStack, Ink,
    Key, NavigationScreen, Pen, Point, Rect, SegmentDigits, Shape, Size, Spacer, VStack,
};
use xpui_dessen::{Error, files, library};

use crate::describe::{Described, Node, Refused, Style};
use crate::host::{self, Answer, Settings};

#[derive(Clone, Copy)]
pub enum Msg {
    /// Say that the host is being asked. The asking follows.
    Refresh,
    /// Ask the host.
    Fetch,
}

/// The side of one session square, and the room between two.
const SQUARE: i32 = 22;
const SQUARE_GAP: i32 = 10;
/// The width of one digit of a time. It is twice as tall.
const DIGIT: i32 = 72;

/// Why nothing from the host is shown.
#[derive(Clone, Copy)]
enum Problem {
    NoSettings,
    Host(Error),
    /// The host has a picture in grays, which this app cannot draw.
    GrayPicture,
    Refused(Refused),
}

enum Shown {
    /// Nothing kept, and the host not asked yet.
    Connecting,
    Screen(Described),
    /// The host's picture, saved on the card.
    Frame,
    Problem(Problem),
}

pub struct Dock {
    settings: Option<Settings>,
    /// The description on the panel, without the host's answer time.
    text: String,
    shown: Shown,
    /// When the host last answered, as it wrote it.
    time: String,
    /// A request is about to go out.
    asking: bool,
    /// The last request failed.
    away: bool,
}

impl Default for Dock {
    fn default() -> Self {
        let text = host::kept().unwrap_or_default();
        let shown = match Described::read(&text) {
            Ok(described) => Shown::Screen(described),
            Err(_) => Shown::Connecting,
        };
        Dock {
            settings: Settings::load(),
            text,
            shown,
            time: String::new(),
            asking: true,
            away: false,
        }
    }
}

impl Dock {
    fn ask(&mut self) {
        let Some(settings) = &self.settings else {
            self.shown = Shown::Problem(Problem::NoSettings);
            return;
        };
        let answer = settings.screen();
        self.away = answer.is_err();
        match answer {
            Ok(Answer::Screen(mut text)) => {
                self.time = answered(&mut text);
                if text == self.text && matches!(self.shown, Shown::Screen(_)) {
                    return;
                }
                match Described::read(&text) {
                    Ok(described) => {
                        host::keep(&text);
                        self.text = text;
                        self.shown = Shown::Screen(described);
                    }
                    Err(refused) => self.shown = Shown::Problem(Problem::Refused(refused)),
                }
            }
            Ok(Answer::NoScreen) => {
                let saved = frame_path().and_then(|path| settings.frame(&path).map(|()| path));
                self.shown = match saved {
                    Ok(path) if host::one_bit(&path) => Shown::Frame,
                    Ok(_) => Shown::Problem(Problem::GrayPicture),
                    Err(error) => Shown::Problem(Problem::Host(error)),
                };
            }
            // A screen already on the panel stays when the host is away.
            Err(Error::Unavailable | Error::Io) if matches!(self.shown, Shown::Screen(_)) => {}
            Err(error) => self.shown = Shown::Problem(Problem::Host(error)),
        }
    }

    /// What the band's corner says, and whether it stands out as a warning.
    fn corner(&self) -> (String, bool) {
        let (lead, timed) = match (self.asking, self.away, self.time.is_empty()) {
            (true, ..) => ("Asking...", false),
            (_, true, true) => ("Kept screen", false),
            (_, true, false) => ("No host, as of ", true),
            (_, false, true) => ("", false),
            (_, false, false) => ("as of ", true),
        };
        let mut words = String::from(lead);
        if timed {
            words.push_str(&self.time);
        }
        (words, self.away && !self.asking)
    }
}

/// Takes the host's answer time, its last line, off a description.
fn answered(text: &mut String) -> String {
    let end = text.trim_end_matches('\n').len();
    let start = text.as_bytes()[..end]
        .iter()
        .rposition(|&byte| byte == b'\n')
        .map_or(0, |at| at + 1);
    let Some(time) = text[start..end].strip_prefix("now ") else {
        return String::new();
    };
    let time = time.into();
    text.truncate(start);
    time
}

/// Words in paper on an ink plate of this shape.
fn plate(words: &str, font: Font, pad: (i32, i32), shape: Shape) -> AnyView<'_, Msg> {
    Text::new(words)
        .font(font)
        .bold()
        .foreground(Ink::White)
        .padding_edges(Edges::HORIZONTAL, pad.0)
        .padding_edges(Edges::VERTICAL, pad.1)
        .background(shape, Ink::Black)
        .boxed()
}

/// The bar across the top: the screen's name, and when the host answered.
fn band(name: &str, (corner, warning): (String, bool)) -> AnyView<'_, Msg> {
    let corner = Text::new(corner).font(Font::ui_small());
    let corner = if warning {
        corner
            .bold()
            .padding_edges(Edges::HORIZONTAL, 6)
            .background(Shape::Rect, Ink::White)
            .boxed()
    } else {
        corner.foreground(Ink::White).boxed()
    };
    HStack::new(8)
        .align(Alignment::Center)
        .extend([
            Text::new(name).bold().foreground(Ink::White).boxed(),
            Spacer::new().boxed(),
            corner,
        ])
        .padding(10)
        .background(Shape::Rect, Ink::Black)
        .boxed()
}

/// One digit of a time.
fn digit(value: u32) -> AnyView<'static, Msg> {
    SegmentDigits::new(value).digit_width(DIGIT).boxed()
}

/// The two dots between hours and minutes.
fn colon() -> AnyView<'static, Msg> {
    Canvas::new(|pen: &Pen, bounds: Rect| {
        for third in [1, 2] {
            let dot = Rect::new(bounds.x(), bounds.y() + third * DIGIT * 2 / 3 - 6, 12, 12);
            pen.fill(dot, Shape::Rect, Ink::Black);
        }
    })
    .sized(|_| Size::new(12, DIGIT * 2))
    .boxed()
}

fn squares(done: u32, total: u32) -> AnyView<'static, Msg> {
    let (done, total) = (done as i32, total as i32);
    Canvas::new(move |pen: &Pen, bounds: Rect| {
        for at in 0..total {
            let left = bounds.x() + at * (SQUARE + SQUARE_GAP);
            let square = Rect::new(left, bounds.y(), SQUARE, SQUARE);
            if at < done {
                pen.fill(square, Shape::Rect, Ink::Black);
            } else {
                pen.stroke(square, Shape::Rect, 2, Ink::Black);
            }
        }
    })
    .sized(move |_| Size::new(total * (SQUARE + SQUARE_GAP), SQUARE))
    .boxed()
}

/// The view of one described component.
fn view(node: &Node) -> AnyView<'_, Msg> {
    match node {
        Node::Stack {
            across: false,
            gap,
            children,
        } => VStack::new(*gap).extend(children.iter().map(view)).boxed(),
        Node::Stack { gap, children, .. } => HStack::new(*gap)
            .align(Alignment::Center)
            .extend(children.iter().map(view))
            .boxed(),
        Node::Card(label, children) => VStack::new(0)
            .extend([
                HStack::new(0)
                    .extend([
                        plate(label, Font::ui_small(), (8, 4), Shape::Rect),
                        Spacer::new().boxed(),
                    ])
                    .boxed(),
                VStack::new(8)
                    .extend(children.iter().map(view))
                    .padding(12)
                    .boxed(),
            ])
            .border(3)
            .boxed(),
        Node::Text(style, words) => {
            let text = Text::new(words.as_str()).wrap();
            match style {
                Style::Body => text,
                Style::Bold => text.bold(),
                Style::Small => text.font(Font::ui_small()),
            }
            .boxed()
        }
        Node::Digits(hours, minutes) => {
            let tens = (*hours >= 10).then(|| digit(hours / 10));
            HStack::new(10)
                .extend(tens.into_iter().chain([
                    digit(hours % 10),
                    colon(),
                    digit(minutes / 10 % 10),
                    digit(minutes % 10),
                ]))
                .boxed()
        }
        Node::Squares(done, total) => squares(*done, *total),
        Node::Pill {
            filled: true,
            label,
        } => plate(label, Font::ui_small(), (10, 4), Shape::Capsule),
        Node::Pill { label, .. } => Text::new(label.as_str())
            .font(Font::ui_small())
            .bold()
            .padding_edges(Edges::HORIZONTAL, 10)
            .padding_edges(Edges::VERTICAL, 4)
            .border(2)
            .boxed(),
        Node::Rule => Divider::new().boxed(),
        Node::Spacer => Spacer::new().boxed(),
    }
}

fn problem(problem: Problem) -> AnyView<'static, Msg> {
    let (title, reason) = match problem {
        Problem::NoSettings => ("No Host Set", "Put the dock file in the app's folder."),
        Problem::GrayPicture => (
            "Gray Picture",
            "This app shows 1-bit pictures only. The sleep screen still shows this one.",
        ),
        Problem::Host(Error::Denied) => ("Token Refused", "The host refused this reader's token."),
        Problem::Host(_) => ("Host Not Reached", "The host did not answer."),
        Problem::Refused(Refused::Version) => (
            "Update Needed",
            "The host describes screens this app cannot read.",
        ),
        Problem::Refused(Refused::Line(_)) => (
            "Screen Not Read",
            "The host sent a component this app does not know.",
        ),
    };
    ContentUnavailable::new(title, reason)
        .action(Button::new("Retry", Msg::Refresh).style(ButtonStyle::Prominent))
        .boxed()
}

/// Where the host's picture is kept on the card.
fn frame_path() -> Result<files::Path, Error> {
    files::cache("frame.bmp")
}

/// The host's picture, drawn from the card.
fn frame() -> AnyView<'static, Msg> {
    Canvas::new(|pen: &Pen, bounds: Rect| {
        if let Ok(path) = frame_path() {
            library::draw_image(pen, &path, bounds);
        }
    })
    .boxed()
}

impl Screen for Dock {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        let content = match &self.shown {
            Shown::Connecting => {
                ContentUnavailable::new("Connecting", "Asking the inkslate host.").boxed()
            }
            Shown::Screen(described) => VStack::new(16)
                .extend(
                    core::iter::once(band(&described.band, self.corner()))
                        .chain(described.root.iter().map(view)),
                )
                .boxed(),
            Shown::Frame => frame(),
            Shown::Problem(error) => problem(*error),
        };
        NavigationScreen::new(content)
            .bar_title(false)
            .bar_rule(false)
    }

    fn tick(&self) -> Option<Msg> {
        self.asking.then_some(Msg::Fetch)
    }

    fn on_key(&self, key: Key) -> Option<Msg> {
        (key == Key::Confirm).then_some(Msg::Refresh)
    }

    fn on_background_tap(&self, _point: Point) -> Option<Msg> {
        Some(Msg::Refresh)
    }

    fn update(&mut self, message: Msg) {
        self.asking = matches!(message, Msg::Refresh);
        if !self.asking {
            self.ask();
        }
    }
}

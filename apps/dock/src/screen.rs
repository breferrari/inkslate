//! The app's one screen: what the host set for this reader.

use alloc::string::String;
use alloc::vec;

use xpui::prelude::*;
use xpui::{
    Alignment, AnyView, Canvas, Edges, Font, HStack, Ink, Key, Pen, Point, Rect, Shape, Spacer,
    VStack,
};
use xpui_dessen::{Error, files, library};

use crate::describe::{self, Refused, plate};
use crate::host::{self, Answer, Settings};

#[derive(Clone, Copy)]
pub enum Msg {
    /// Say that the host is being asked. The asking follows.
    Refresh,
    /// Ask the host.
    Fetch,
}

/// Why nothing from the host is shown: a title and a reason.
type Problem = (&'static str, &'static str);

const NO_SETTINGS: Problem = ("No Host Set", "Put the dock file in the app's folder.");
const GRAY_PICTURE: Problem = (
    "Gray Picture",
    "This app shows 1-bit pictures only. The sleep screen still shows this one.",
);
const TOKEN_REFUSED: Problem = ("Token Refused", "The host refused this reader's token.");
const NOT_REACHED: Problem = ("Host Not Reached", "The host did not answer.");
const UPDATE_NEEDED: Problem = (
    "Update Needed",
    "The host describes screens this app cannot read.",
);
const NOT_READ: Problem = (
    "Screen Not Read",
    "The host sent a component this app does not know.",
);

/// The band's name when the host gave none.
const APP: &str = "INKSLATE";

pub struct Dock {
    settings: Option<Settings>,
    /// The description to show, without the host's answer time. Empty when
    /// there is none.
    text: String,
    problem: Option<Problem>,
    /// The host's picture is on the card, and is what to show.
    picture: bool,
    /// When the host last answered, as it wrote it.
    time: String,
    /// A request is about to go out.
    asking: bool,
    /// The last request failed.
    away: bool,
}

impl Default for Dock {
    fn default() -> Self {
        let text = host::kept()
            .filter(|text| describe::read(text).is_ok())
            .unwrap_or_default();
        Dock {
            settings: Settings::load(),
            text,
            problem: None,
            picture: false,
            time: String::new(),
            asking: true,
            away: false,
        }
    }
}

impl Dock {
    fn ask(&mut self) {
        let Some(settings) = &self.settings else {
            self.problem = Some(NO_SETTINGS);
            return;
        };
        let answer = settings.screen();
        self.away = answer.is_err();
        let on_panel = !self.text.is_empty() && self.problem.is_none() && !self.picture;
        self.problem = match answer {
            Ok(Answer::Screen(mut text)) => {
                self.time = answered(&mut text);
                self.picture = false;
                match describe::read(&text).map(|_| ()) {
                    Ok(()) => {
                        if text != self.text {
                            host::keep(&text);
                            self.text = text;
                        }
                        None
                    }
                    Err(Refused::Version) => Some(UPDATE_NEEDED),
                    Err(Refused::Line(_)) => Some(NOT_READ),
                }
            }
            Ok(Answer::NoScreen) => {
                let saved = frame_path().and_then(|path| settings.frame(&path).map(|()| path));
                match saved {
                    Ok(path) if host::one_bit(&path) => {
                        self.picture = true;
                        None
                    }
                    Ok(_) => Some(GRAY_PICTURE),
                    Err(_) => Some(NOT_REACHED),
                }
            }
            // A screen already on the panel stays when the host is away.
            Err(Error::Unavailable | Error::Io) if on_panel => None,
            Err(Error::Denied) => Some(TOKEN_REFUSED),
            Err(_) => Some(NOT_REACHED),
        };
    }

    /// What the band's corner says, and whether it stands out as a warning.
    fn corner(&self) -> (String, bool) {
        let shown = self.problem.is_none();
        let (lead, timed) = match (self.asking, shown, self.away, self.time.is_empty()) {
            (true, ..) => ("Asking...", false),
            (_, false, ..) | (_, _, false, true) => ("", false),
            (_, _, true, true) => ("Kept screen", false),
            (_, _, true, false) => ("No host, as of ", true),
            (_, _, false, false) => ("as of ", true),
        };
        let mut words = String::from(lead);
        if timed {
            words.push_str(&self.time);
        }
        (words, shown && self.away && !self.asking)
    }

    /// The bar across the top: a name, and how fresh the screen is.
    fn band<'a>(&self, name: &'a str) -> AnyView<'a, Msg> {
        let (words, warning) = self.corner();
        let corner = Text::new(words).font(Font::ui_small());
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
            .padding_edges(Edges::HORIZONTAL, 16)
            .padding_edges(Edges::VERTICAL, 10)
            .background(Shape::Rect, Ink::Black)
            .boxed()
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

/// Where the host's picture is kept on the card.
fn frame_path() -> Result<files::Path, Error> {
    files::cache("frame.bmp")
}

impl Screen for Dock {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        if self.picture {
            return Canvas::new(|pen: &Pen, bounds: Rect| {
                if let Ok(path) = frame_path() {
                    library::draw_image(pen, &path, bounds);
                }
            })
            .boxed();
        }
        let (name, views) = match (self.problem, describe::read(&self.text)) {
            (Some((title, reason)), _) => (
                APP,
                vec![
                    plate(title, (10, 4), Shape::Rect),
                    Text::new(reason).wrap().boxed(),
                    Text::new("Tap or press Confirm to try again.")
                        .font(Font::ui_small())
                        .wrap()
                        .boxed(),
                ],
            ),
            (None, Ok(read)) => read,
            (None, Err(_)) => (APP, vec![]),
        };
        VStack::new(0)
            .extend([
                self.band(name),
                VStack::new(16).extend(views).padding(16).boxed(),
            ])
            .boxed()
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

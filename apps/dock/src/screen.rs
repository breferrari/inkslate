//! The app's one screen: what the host set for this reader.

mod ask;
mod band;
mod problem;

use alloc::vec;

use xpui::prelude::*;
use xpui::{Canvas, Key, Pen, Point, Rect, SwipeDir, VStack};
use xpui_dessen::{Error, files, library};

use crate::describe::{self, Buttons};
use crate::host::Settings;
use crate::page::{Page, Trust};
use problem::Problem;

#[derive(Clone, Copy)]
pub enum Msg {
    /// Say that the host is being asked. The asking follows.
    Refresh,
    /// Ask the host, or send it the press that waits.
    Fetch,
    /// A tap on the button at this place.
    Act(u8),
    /// Let go of the button that waits for its second tap.
    Disarm,
}

/// The band's name when the host gave none.
const APP: &str = "INKSLATE";

/// What the panel shows.
enum Shown {
    /// The page last read.
    Page,
    /// The host's picture, which is on the card.
    Picture,
    /// Why there is nothing from the host.
    Problem(Problem),
}

/// What is about to go out to the host.
#[derive(Clone, Copy)]
enum Request {
    /// A request for the screen.
    Screen,
    /// The press of the button at this place.
    Press(u8),
}

pub struct Dock {
    settings: Option<Settings>,
    /// The page last read. It is kept while something else is shown.
    page: Page,
    shown: Shown,
    request: Option<Request>,
    /// The button that waits for its second tap.
    armed: Option<u8>,
    /// The last request failed.
    away: bool,
    /// The last press got no answer.
    unsent: bool,
}

impl Default for Dock {
    fn default() -> Self {
        Dock {
            settings: Settings::load(),
            page: Page::kept(),
            shown: Shown::Page,
            request: Some(Request::Screen),
            armed: None,
            away: false,
            unsent: false,
        }
    }
}

impl Dock {
    /// Whether the page on the panel has a button that takes a tap.
    fn pressable(&self) -> bool {
        matches!(self.shown, Shown::Page)
            && self.page.trust == Trust::Verified
            && describe::press(&self.page.text, 0).is_some()
    }
}

/// Where the host's picture is kept on the card.
fn frame_path() -> Result<files::Path, Error> {
    files::cache("frame.bmp")
}

impl Screen for Dock {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        let (name, views) = match self.shown {
            Shown::Picture => {
                return Canvas::new(|pen: &Pen, bounds: Rect| {
                    if let Ok(path) = frame_path() {
                        library::draw_image(pen, &path, bounds);
                    }
                })
                .boxed();
            }
            Shown::Problem(problem) => (APP, problem::views(problem)),
            Shown::Page => {
                let sending = match self.request {
                    Some(Request::Press(place)) => Some(place),
                    _ => None,
                };
                let buttons = Buttons {
                    live: self.page.trust == Trust::Verified && sending.is_none(),
                    armed: self.armed,
                    sending,
                };
                describe::read(&self.page.text, buttons).unwrap_or((APP, vec![]))
            }
        };
        VStack::new(0)
            .extend([
                self.band(name),
                VStack::new(16).extend(views).padding(16).flexible().boxed(),
            ])
            .boxed()
    }

    fn tick(&self) -> Option<Msg> {
        self.request.map(|_| Msg::Fetch)
    }

    fn on_key(&self, key: Key) -> Option<Msg> {
        match key {
            Key::Confirm => (!self.pressable()).then_some(Msg::Refresh),
            Key::Back => None,
            _ => self.armed.map(|_| Msg::Disarm),
        }
    }

    fn on_swipe(&self, _direction: SwipeDir) -> Option<Msg> {
        self.armed.map(|_| Msg::Disarm)
    }

    fn on_background_tap(&self, _point: Point) -> Option<Msg> {
        Some(Msg::Refresh)
    }

    fn update(&mut self, message: Msg) {
        let armed = self.armed.take();
        self.unsent = false;
        match message {
            // A press that is about to go out is not dropped for a refresh.
            Msg::Refresh => self.request = self.request.or(Some(Request::Screen)),
            Msg::Act(place) if armed == Some(place) => self.request = Some(Request::Press(place)),
            Msg::Act(place) => self.armed = Some(place),
            Msg::Disarm => {}
            Msg::Fetch => self.fetch(),
        }
    }
}

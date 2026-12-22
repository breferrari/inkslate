//! The app's one screen: what the host set for this reader.

mod ask;
mod band;
mod problem;

use alloc::vec;

use xpui::prelude::*;
use xpui::{Canvas, Key, Pen, Point, Rect, Renderer, SwipeDir, VStack};
use xpui_dessen::{Error, files, library, system};

use crate::describe::{self, Buttons};
use crate::host::{self, Settings};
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
    /// A tap on the key at this place, which takes one.
    Send(u8),
    /// Let the buttons of a question that replaced another take taps.
    Settle,
    /// Let go of the button that waits for its second tap.
    Disarm,
    /// Show the page this many places on.
    Turn(u8),
}

/// A step to the next page, and one to the page before. The host's screen and
/// the deck's pages are a ring.
const NEXT: u8 = 1;
const BEFORE: u8 = host::DECK;

/// For this many seconds after a press is answered, the key that was pressed
/// takes two taps, even if it is one that takes one: the firmware keeps the
/// second half of a double tap while the press is out, and gives it to the page
/// that is drawn next.
const LATE: u32 = 3;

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

/// Where the focus goes when the page is drawn. Left to the toolkit, a new
/// question opens on the button the last one was answered with.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Focus {
    /// It stays where it is.
    Kept,
    /// Off the last question's buttons: the new ones are drawn disabled once.
    Leaving,
    /// To the first button, from a page with no live buttons.
    Opening,
}

pub struct Dock {
    settings: Option<Settings>,
    /// The page last read. It is kept while something else is shown.
    page: Page,
    shown: Shown,
    /// The page of the deck on the panel over what is shown, and its place,
    /// counted from 1.
    turned: Option<(u8, Page)>,
    request: Option<Request>,
    /// The button that waits for its second tap.
    armed: Option<u8>,
    /// The last request failed.
    away: bool,
    /// The last press got no answer.
    unsent: bool,
    /// The places of the key last pressed, a bit for each, and when its press
    /// ended, by the reader's clock in seconds. It has two when the press was sent
    /// again for a page that has the key elsewhere: where it is, and where the tap
    /// was.
    pressed: (u32, u32),
    focus: Focus,
}

impl Default for Dock {
    fn default() -> Self {
        Dock {
            settings: Settings::load(),
            page: Page::kept(),
            shown: Shown::Page,
            turned: None,
            request: Some(Request::Screen),
            armed: None,
            away: false,
            unsent: false,
            pressed: (0, 0),
            focus: Focus::Kept,
        }
    }
}

impl Dock {
    /// Whether the page on the panel has a button that takes a tap.
    fn pressable(&self) -> bool {
        matches!(self.shown, Shown::Page)
            && self.turned.is_none()
            && self.page.trust == Trust::Verified
            && describe::identity(&self.page.text).is_some()
            && describe::button_at(&self.page.text, 0).is_some()
    }

    /// Whether the host's screen is a macropad, live or not.
    fn macropad(&self) -> bool {
        matches!(self.shown, Shown::Page) && describe::keys(&self.page.text)
    }

    /// Whether a tap on the key at `place` may have been made while its last
    /// press was out.
    fn late(&self, place: u8) -> bool {
        let (places, at) = self.pressed;
        places & bit(place) != 0 && system::dsn_time().wrapping_sub(at) < LATE
    }

    /// What a key or a swipe asks for that turns the page `by` places, or
    /// that turns none. A question's live buttons keep the page.
    fn turn_or_disarm(&self, by: Option<u8>) -> Option<Msg> {
        if self.armed.is_some() {
            return Some(Msg::Disarm);
        }
        if self.pressable() && !self.macropad() {
            return None;
        }
        by.filter(|_| host::has_deck()).map(Msg::Turn)
    }

    /// Shows the next page that reads, in steps of `by` places round the ring.
    #[inline(never)]
    fn turn(&mut self, by: u8) {
        let mut place = self.turned.take().map_or(0, |(place, _)| place);
        loop {
            place = (place + by) % (host::DECK + 1);
            if place == 0 {
                return;
            }
            let page = host::deck_page(place)
                .map(|text| Page::open(text, self.settings.as_ref()))
                .filter(Page::reads);
            if let Some(page) = page {
                self.turned = Some((place, page));
                return;
            }
        }
    }
}

/// The bit of a key's place. A macropad has six.
fn bit(place: u8) -> u32 {
    1u32.wrapping_shl(u32::from(place))
}

/// Where the host's picture is kept on the card.
fn frame_path() -> Result<files::Path, Error> {
    files::cache("frame.bmp")
}

impl Screen for Dock {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        let (name, views) = match self.shown {
            _ if let Some((_, page)) = &self.turned => {
                describe::read(&page.text, Buttons::default()).unwrap_or((APP, vec![]))
            }
            Shown::Picture => {
                // In the middle of the panel, so the band covers the top of
                // the picture and does not move it.
                let picture = Canvas::new(|pen: &Pen, _: Rect| {
                    if let Ok(path) = frame_path() {
                        library::draw_image(pen, &path, Renderer::screen_bounds());
                    }
                })
                .flexible()
                .boxed();
                if !self.away {
                    return picture;
                }
                return VStack::new(0).extend(vec![self.band(APP), picture]).boxed();
            }
            Shown::Problem(problem) => (APP, problem::views(problem)),
            Shown::Page => {
                let sending = match self.request {
                    Some(Request::Press(place)) => Some(place),
                    _ => None,
                };
                let buttons = Buttons {
                    live: self.page.trust == Trust::Verified
                        && sending.is_none()
                        && self.focus != Focus::Leaving,
                    armed: self.armed,
                    sending,
                    opening: self.focus == Focus::Opening,
                };
                describe::read(&self.page.text, buttons).unwrap_or((APP, vec![]))
            }
        };
        VStack::new(0)
            .extend(vec![
                self.band(name),
                VStack::new(16).extend(views).padding(16).flexible().boxed(),
            ])
            .boxed()
    }

    fn tick(&self) -> Option<Msg> {
        if self.focus == Focus::Leaving {
            return Some(Msg::Settle);
        }
        self.request.map(|_| Msg::Fetch)
    }

    fn on_key(&self, key: Key) -> Option<Msg> {
        let by = match key {
            Key::Confirm => return (!self.pressable()).then_some(Msg::Refresh),
            Key::Back => return None,
            // They move between live buttons.
            Key::Right | Key::Left if self.pressable() => None,
            Key::Down | Key::Right => Some(NEXT),
            Key::Up | Key::Left => Some(BEFORE),
            _ => None,
        };
        let asks = by.is_some() && self.macropad();
        self.turn_or_disarm(by).or(asks.then_some(Msg::Refresh))
    }

    fn on_swipe(&self, direction: SwipeDir) -> Option<Msg> {
        self.turn_or_disarm(match direction {
            SwipeDir::Up | SwipeDir::Left => Some(NEXT),
            SwipeDir::Down => Some(BEFORE),
            // The firmware takes a swipe right as Back.
            _ => None,
        })
    }

    fn on_background_tap(&self, _point: Point) -> Option<Msg> {
        Some(Msg::Refresh)
    }

    fn update(&mut self, message: Msg) {
        let armed = self.armed.take();
        self.unsent = false;
        self.focus = match message {
            Msg::Settle => Focus::Opening,
            _ => Focus::Kept,
        };
        match message {
            // A press that is about to go out is not dropped for a refresh.
            Msg::Refresh => {
                self.turned = None;
                self.request = self.request.or(Some(Request::Screen));
            }
            Msg::Act(place) if armed == Some(place) => self.request = Some(Request::Press(place)),
            Msg::Act(place) => self.armed = Some(place),
            Msg::Send(place) if armed != Some(place) && self.late(place) => {
                self.armed = Some(place)
            }
            // Nothing is sent while another request waits.
            Msg::Send(place) => self.request = self.request.or(Some(Request::Press(place))),
            Msg::Disarm | Msg::Settle => {}
            Msg::Turn(by) => self.turn(by),
            Msg::Fetch => self.fetch(),
        }
    }
}

//! Asking the host, and what its answer puts on the panel.

use alloc::string::String;

use xpui_dessen::{Error, system};

use super::problem::{
    GRAY_PICTURE, NO_SETTINGS, NOT_REACHED, NOT_READ, TOKEN_REFUSED, UPDATE_NEEDED,
};
use super::{Dock, Focus, Request, Shown, frame_path};
use crate::describe::{self, Buttons, Refused};
use crate::host::{self, Answer};
use crate::page::{Page, Trust};

impl Dock {
    /// Makes the request that is due, and shows what the host answers, over
    /// any page of the deck. The deck is asked for after an answer to a
    /// request for the screen, and not beside a question's live buttons.
    pub(super) fn fetch(&mut self) {
        self.turned = None;
        let pressed = match self.request.take() {
            Some(Request::Press(place)) => self.send(place),
            _ => None,
        };
        let asks = !self.unsent && pressed.as_ref().is_none_or(String::is_empty);
        let served = if asks { self.ask() } else { pressed };
        if let Some(text) = served {
            self.take(text);
        }
        if let Some(settings) = &self.settings
            && asks
            && !self.away
            && (!self.pressable() || self.macropad())
        {
            settings.deck();
        }
    }

    /// Asks the host for the screen. Gives the page it served, or shows what
    /// it has in place of one.
    #[inline(never)]
    fn ask(&mut self) -> Option<String> {
        let Some(settings) = &self.settings else {
            self.shown = Shown::Problem(NO_SETTINGS);
            return None;
        };
        let answer = settings.screen();
        self.away = answer.is_err();
        let on_panel = match self.shown {
            Shown::Page => !self.page.text.is_empty(),
            Shown::Picture => true,
            Shown::Problem(_) => false,
        };
        self.shown = match answer {
            Ok(Answer::Screen(text)) => return Some(text),
            Ok(Answer::NoScreen) => {
                let saved = frame_path().and_then(|path| settings.frame(&path).map(|()| path));
                match saved {
                    Ok(path) if host::one_bit(&path) => Shown::Picture,
                    Ok(_) => Shown::Problem(GRAY_PICTURE),
                    // The picture on the card is replaced only by a whole one.
                    Err(_) if on_panel => {
                        self.away = true;
                        return None;
                    }
                    Err(_) => Shown::Problem(NOT_REACHED),
                }
            }
            // What is already on the panel stays when the host is away.
            Err(Error::Unavailable | Error::Io) if on_panel => return None,
            Err(Error::Denied) => Shown::Problem(TOKEN_REFUSED),
            Err(_) => Shown::Problem(NOT_REACHED),
        };
        None
    }

    /// Shows a page the host served, if it reads.
    #[inline(never)]
    fn take(&mut self, text: String) {
        let mut page = Page::open(text, self.settings.as_ref());
        // The last page was not put on the card if it failed its check.
        let unkept = self.page.trust == Trust::Failed;
        let question = describe::press(&page.text, 0).map(|(page, ..)| page);
        let last = describe::press(&self.page.text, 0).map(|(page, ..)| page);
        if question.is_some() && question != last {
            self.focus = match self.pressable() {
                true => Focus::Leaving,
                false => Focus::Opening,
            };
        }
        self.shown = match describe::read(&page.text, Buttons::default()).map(|_| ()) {
            Ok(()) => {
                if page.trust != Trust::Failed && (unkept || page.text != self.page.text) {
                    page.keep();
                }
                self.page.text = page.text;
                Shown::Page
            }
            Err(Refused::Version) => Shown::Problem(UPDATE_NEEDED),
            Err(Refused::Line) => Shown::Problem(NOT_READ),
        };
        self.page.time = page.time;
        self.page.trust = page.trust;
    }

    /// Sends the press of the button at `place`, and gives the page the host
    /// answers with: an empty one when it has none to show.
    #[inline(never)]
    fn send(&mut self, place: u8) -> Option<String> {
        let sent = match (&self.settings, describe::press(&self.page.text, place)) {
            (Some(settings), Some((page, count, action))) => {
                settings.press(page, count, action).ok()
            }
            _ => None,
        };
        self.pressed = Some((place, system::dsn_time()));
        self.unsent = sent.is_none();
        self.away &= self.unsent;
        sent
    }
}

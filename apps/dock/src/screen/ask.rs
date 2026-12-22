//! Asking the host, and what its answer puts on the panel.

use alloc::string::String;

use xpui_dessen::{Error, system};

use super::problem::{
    GRAY_PICTURE, NO_SETTINGS, NOT_REACHED, NOT_READ, TOKEN_REFUSED, UPDATE_NEEDED,
};
use super::{Dock, Focus, Request, Shown, bit};
use crate::describe::{self, Buttons, Refused};
use crate::host::{self, Answer};
use crate::page::{Page, Trust};

impl Dock {
    /// Makes the request that is due, and shows what the host answers, over
    /// any page of the deck. The deck is asked for after an answer to a
    /// request for the screen, and not beside a question's live buttons.
    pub(super) fn fetch(&mut self) {
        self.turned = None;
        let asks = match self.request.take() {
            Some(Request::Press(place)) => {
                self.pressed.0 = 0;
                self.press(place, true)
            }
            _ => true,
        };
        if asks && let Some(text) = self.ask() {
            self.take(text, None);
        }
        if let Some(settings) = &self.settings
            && asks
            && !self.away
            && (!self.pressable() || self.macropad())
        {
            settings.deck();
        }
    }

    /// Sends the press of the button at `place` and shows the page the host
    /// answers with. A key's press that was refused because its page expired is
    /// sent once more, for the new page, if `again`. Gives whether the host had no page.
    #[inline(never)]
    fn press(&mut self, place: u8, again: bool) -> bool {
        let Some((text, refused)) = self.send(place) else {
            return false;
        };
        if text.is_empty() {
            return true;
        }
        self.take(text, (again && refused).then_some(place))
            .is_some_and(|at| self.press(at, false))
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
                let saved = settings.picture(true);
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

    /// Shows a page the host served, if it reads. When it came with the refusal
    /// of a press of the key at `refused`, gives the place on it to send that
    /// press again, if the last page only expired.
    #[inline(never)]
    fn take(&mut self, text: String, refused: Option<u8>) -> Option<u8> {
        let mut page = Page::open(text, self.settings.as_ref());
        // The last page was not put on the card if it failed its check.
        let unkept = self.page.trust == Trust::Failed;
        let mut again = None;
        if let Some((id, count)) = describe::identity(&page.text) {
            let last = describe::identity(&self.page.text);
            if last.is_none_or(|(last, _)| last != id) {
                // The identity of a macropad changes by itself, so from one
                // to the next the focus stays, if it has a key there.
                let macropads = self.macropad() && describe::keys(&page.text);
                self.focus = match self.pressable() {
                    true if macropads && describe::keeps_places(&self.page.text, &page.text) => {
                        self.focus
                    }
                    true => Focus::Leaving,
                    false => Focus::Opening,
                };
                // The same counter says that the press was never taken.
                if macropads && last.is_some_and(|(_, last)| last == count) {
                    again =
                        refused.and_then(|at| describe::same_key(&self.page.text, at, &page.text));
                }
            }
        }
        self.shown = match describe::read(&page.text, Buttons::default()).map(|_| ()) {
            Ok(()) => {
                if let Some(settings) = &self.settings
                    && page.trust != Trust::Failed
                    && describe::cover(&page.text).is_some_and(|id| !host::has_cover(id.as_bytes()))
                {
                    let _ = settings.picture(false);
                }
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
        again.filter(|_| self.pressable())
    }

    /// Sends the press of the button at `place`, and gives the page the host
    /// answers with, an empty one when it has none to show, and whether it
    /// refused the press.
    fn send(&mut self, place: u8) -> Option<(String, bool)> {
        let page = &self.page.text;
        let sent = match (
            &self.settings,
            describe::identity(page),
            describe::button_at(page, place),
        ) {
            (Some(settings), Some((page, count)), Some(action)) => {
                settings.press(page, count, describe::word(action).0).ok()
            }
            _ => None,
        };
        self.pressed = (self.pressed.0 | bit(place), system::dsn_time());
        self.unsent = sent.is_none();
        self.away &= self.unsent;
        sent
    }
}

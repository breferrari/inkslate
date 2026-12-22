//! The bar across the top.

use alloc::string::String;
use alloc::vec;

use xpui::prelude::*;
use xpui::{Alignment, AnyView, Edges, Font, HStack, Ink, Shape, Spacer};

use super::{Dock, Msg, Request, Shown};
use crate::page::Trust;

impl Dock {
    /// What the band's corner says, and whether it stands out as a warning.
    fn corner(&self) -> (String, bool) {
        let turned = self.turned.as_ref().map(|(_, page)| page);
        let on_page = turned.is_some() || matches!(self.shown, Shown::Page);
        let page = turned.unwrap_or(&self.page);
        let warned = if self.unsent && self.macropad() {
            // Its command may have run.
            Some("No answer")
        } else if self.unsent {
            Some("Not sent")
        } else if page.trust == Trust::Failed {
            Some("Not verified")
        } else {
            None
        };
        match (self.request, warned) {
            (Some(Request::Press(_)), _) => return ("Sending...".into(), false),
            (Some(Request::Screen), _) => return ("Asking...".into(), false),
            (None, Some(words)) if on_page => return (words.into(), true),
            _ => {}
        }
        // The band is over a picture only to say this.
        if !on_page && matches!(self.shown, Shown::Picture) {
            return ("No host".into(), true);
        }
        let (lead, timed) = match (on_page, self.away, page.time.is_empty()) {
            (false, ..) | (_, false, true) => ("", false),
            (_, true, true) => ("Kept screen", false),
            // With more words before it, a date is cut on a 480 px panel.
            (_, true, false) if page.dated() => ("No host, ", true),
            (_, true, false) => ("No host, as of ", true),
            (_, false, false) => ("as of ", true),
        };
        let mut words = String::from(lead);
        if timed {
            words.push_str(&page.time);
        }
        (words, on_page && self.away)
    }

    /// The bar across the top: a name, and how fresh the screen is.
    pub(super) fn band<'a>(&self, name: &'a str) -> AnyView<'a, Msg> {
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
            .extend(vec![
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

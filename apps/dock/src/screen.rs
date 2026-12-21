//! The app's one screen: what the host set for this reader.

use alloc::string::String;
use core::cell::Cell;

use xpui::prelude::*;
use xpui::{
    AnyView, Badge, ButtonStyle, Canvas, ContentUnavailable, Divider, Font, HStack, Key,
    NavigationScreen, Pen, Point, ProgressView, Rect, Spacer, VStack,
};
use xpui_dessen::app::{Need, has};
use xpui_dessen::{Error, files, library};

use crate::describe::{Described, Node, Refused, Style};
use crate::host::{self, Answer, Settings};

#[derive(Clone, Copy)]
pub enum Msg {
    /// Ask the host again.
    Refresh,
    /// A button whose action is at this place in the description's list.
    Act(usize),
}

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
    /// The description on the panel, as the host sent it.
    text: String,
    shown: Shown,
    asked: Cell<bool>,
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
            asked: Cell::new(false),
        }
    }
}

impl Dock {
    fn ask(&mut self) {
        let Some(settings) = &self.settings else {
            self.shown = Shown::Problem(Problem::NoSettings);
            return;
        };
        match settings.screen() {
            Ok(Answer::Screen(text)) => {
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
}

/// The view of one described component.
fn view(node: &Node) -> AnyView<'_, Msg> {
    match node {
        Node::Stack {
            across: false,
            gap,
            children,
        } => VStack::new(*gap).extend(children.iter().map(view)).boxed(),
        Node::Stack { gap, children, .. } => {
            HStack::new(*gap).extend(children.iter().map(view)).boxed()
        }
        Node::Card(children) => VStack::new(8)
            .extend(children.iter().map(view))
            .padding(12)
            .border(2)
            .boxed(),
        Node::Text(style, words) => {
            let text = Text::new(words.as_str()).wrap();
            match style {
                Style::Title => text.font(Font::title()),
                Style::Body => text,
                Style::Bold => text.bold(),
                Style::Small => text.font(Font::ui_small()),
            }
            .boxed()
        }
        Node::Rule => Divider::new().boxed(),
        Node::Spacer => Spacer::new().boxed(),
        Node::Badge(label) => Badge::new(label.as_str()).boxed(),
        Node::Progress(done, total) => ProgressView::value(*done, *total).boxed(),
        Node::Button(action, label) => Button::new(label.as_str(), Msg::Act(*action))
            .style(ButtonStyle::Prominent)
            .boxed(),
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

    fn title(&self) -> Option<&'static str> {
        Some("Inkslate")
    }

    fn body(&self) -> impl View<Msg> {
        let hint = if has(Need::Touch) {
            "Tap to refresh."
        } else {
            "Press Confirm to refresh."
        };
        let (content, detail) = match &self.shown {
            Shown::Connecting => (
                ContentUnavailable::new("Connecting", "Asking the inkslate host.").boxed(),
                "",
            ),
            Shown::Screen(described) => (
                VStack::new(16)
                    .extend(described.root.iter().map(view))
                    .boxed(),
                described.title.as_str(),
            ),
            Shown::Frame => (frame(), ""),
            Shown::Problem(error) => (problem(*error), ""),
        };
        NavigationScreen::new(content).detail(detail).hint(hint)
    }

    fn tick(&self) -> Option<Msg> {
        (!self.asked.replace(true)).then_some(Msg::Refresh)
    }

    fn on_key(&self, key: Key) -> Option<Msg> {
        (key == Key::Confirm).then_some(Msg::Refresh)
    }

    fn on_background_tap(&self, _point: Point) -> Option<Msg> {
        Some(Msg::Refresh)
    }

    fn update(&mut self, message: Msg) {
        if let (Msg::Act(place), Shown::Screen(described)) = (message, &self.shown)
            && described.actions.get(place).map(String::as_str) != Some("refresh")
        {
            return;
        }
        self.ask();
    }
}

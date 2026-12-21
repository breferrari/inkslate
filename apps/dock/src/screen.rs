//! The app's one screen.

use xpui::{NavigationScreen, Screen, Text, View};

#[derive(Default)]
pub struct Dock;

impl Screen for Dock {
    type Message = ();

    fn title(&self) -> Option<&'static str> {
        Some("Inkslate")
    }

    fn body(&self) -> impl View<()> {
        NavigationScreen::new(Text::new("No screen yet."))
    }

    fn update(&mut self, _message: ()) {}
}

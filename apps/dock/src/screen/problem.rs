//! What is said when nothing from the host can be shown.

use alloc::vec;
use alloc::vec::Vec;

use xpui::prelude::*;
use xpui::{AnyView, Font, Shape};

use super::Msg;
use crate::describe::plate;

/// A title and a reason.
pub type Problem = (&'static str, &'static str);

pub const NO_SETTINGS: Problem = ("No Host Set", "Put the dock file in the app's folder.");
pub const GRAY_PICTURE: Problem = (
    "Gray Picture",
    "This app shows 1-bit pictures only. The sleep screen still shows this one.",
);
pub const TOKEN_REFUSED: Problem = ("Token Refused", "The host refused this reader's token.");
pub const NOT_REACHED: Problem = ("Host Not Reached", "The host did not answer.");
pub const UPDATE_NEEDED: Problem = (
    "Update Needed",
    "The host describes screens this app cannot read.",
);
pub const NOT_READ: Problem = (
    "Screen Not Read",
    "The host sent a component this app does not know.",
);

/// The problem, and how to ask again.
pub fn views((title, reason): Problem) -> Vec<AnyView<'static, Msg>> {
    vec![
        plate(title, (10, 4), Shape::Rect),
        Text::new(reason).wrap().boxed(),
        Text::new("Tap or press Confirm to try again.")
            .font(Font::ui_small())
            .wrap()
            .boxed(),
    ]
}

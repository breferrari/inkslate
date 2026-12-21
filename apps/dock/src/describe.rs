//! A screen as the host describes it: one component a line, a child one
//! space deeper than its parent. The host's answer time, its last line, is
//! taken off before a description is read.
//!
//! ```text
//! inkslate 2
//! band FOCUS
//! text bold Live dock on dessen
//! squares 3 4
//! digits 14 35
//! card NEXT
//!  text body Record the demo
//! ```

use alloc::string::String;
use alloc::vec::Vec;

/// The description version this app reads.
const VERSION: &str = "inkslate 2";

/// The most squares one row holds.
const MAX_SQUARES: u32 = 8;

/// How a text is set.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Body,
    Bold,
    Small,
}

/// One component of a screen.
#[derive(Debug, PartialEq, Eq)]
pub enum Node {
    /// Children top to bottom, or side by side, this far apart.
    Stack {
        across: bool,
        gap: i32,
        children: Vec<Node>,
    },
    /// Children in an outlined box, under this label.
    Card(String, Vec<Node>),
    Text(Style, String),
    /// A time: hours, then minutes.
    Digits(u32, u32),
    /// This many squares filled, of this many.
    Squares(u32, u32),
    /// A short label in a capsule, filled when it needs a look.
    Pill {
        filled: bool,
        label: String,
    },
    Rule,
    /// What is left of the room, empty.
    Spacer,
}

/// A described screen.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Described {
    /// The name in the band.
    pub band: String,
    pub root: Vec<Node>,
}

/// Why a description was not read.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refused {
    /// Not a description, or one of a version this app does not read.
    Version,
    /// A line this app does not understand, counted from 1.
    Line(usize),
}

impl Described {
    /// Reads a description.
    ///
    /// # Errors
    ///
    /// [`Refused::Version`] unless the first line is this app's version, and
    /// [`Refused::Line`] for a missing band, a component it does not know, or
    /// a second card.
    pub fn read(text: &str) -> Result<Described, Refused> {
        let mut lines = text.lines().enumerate().peekable();
        if lines.next().map(|(_, line)| line) != Some(VERSION) {
            return Err(Refused::Version);
        }
        let band = lines
            .next()
            .and_then(|(_, line)| line.strip_prefix("band "))
            .ok_or(Refused::Line(2))?;
        let mut described = Described {
            band: band.into(),
            ..Described::default()
        };
        let mut cards = 0;
        described.root = children(&mut lines, 0, &mut cards)?;
        match lines.next() {
            Some((at, _)) => Err(Refused::Line(at + 1)),
            None => Ok(described),
        }
    }
}

type Lines<'a> = core::iter::Peekable<core::iter::Enumerate<core::str::Lines<'a>>>;

/// A whole number of at most four digits.
fn number(said: &str) -> Option<u32> {
    if said.is_empty() || said.len() > 4 {
        return None;
    }
    said.bytes().try_fold(0, |sum, byte| {
        byte.is_ascii_digit()
            .then(|| sum * 10 + u32::from(byte - b'0'))
    })
}

/// Two whole numbers with a space between.
fn pair(said: &str) -> Option<(u32, u32)> {
    let (first, second) = said.split_once(' ')?;
    Some((number(first)?, number(second)?))
}

/// The components at `depth`, each with the deeper lines under it.
fn children(lines: &mut Lines<'_>, depth: usize, cards: &mut u32) -> Result<Vec<Node>, Refused> {
    let mut made = Vec::new();
    while let Some((at, line)) = lines.peek().copied() {
        let rest = line.trim_start_matches(' ');
        if rest.is_empty() {
            lines.next();
            continue;
        }
        if line.len() - rest.len() != depth {
            break;
        }
        lines.next();
        let (kind, said) = rest.split_once(' ').unwrap_or((rest, ""));
        let refused = Refused::Line(at + 1);
        made.push(match kind {
            "v" | "h" => Node::Stack {
                across: kind == "h",
                gap: number(said).ok_or(refused)? as i32,
                children: children(lines, depth + 1, cards)?,
            },
            "card" => {
                *cards += 1;
                if *cards > 1 {
                    return Err(refused);
                }
                Node::Card(said.into(), children(lines, depth + 1, cards)?)
            }
            "text" => {
                let (style, words) = said.split_once(' ').ok_or(refused)?;
                let style = match style {
                    "body" => Style::Body,
                    "bold" => Style::Bold,
                    "small" => Style::Small,
                    _ => return Err(refused),
                };
                Node::Text(style, words.into())
            }
            "digits" => {
                let (hours, minutes) = pair(said).ok_or(refused)?;
                Node::Digits(hours, minutes)
            }
            "squares" => match pair(said) {
                Some((done, total)) if total <= MAX_SQUARES => Node::Squares(done, total),
                _ => return Err(refused),
            },
            "pill" => {
                let (kind, label) = said.split_once(' ').ok_or(refused)?;
                let filled = match kind {
                    "fill" => true,
                    "line" => false,
                    _ => return Err(refused),
                };
                Node::Pill {
                    filled,
                    label: label.into(),
                }
            }
            "rule" => Node::Rule,
            "spacer" => Node::Spacer,
            _ => return Err(refused),
        });
    }
    Ok(made)
}

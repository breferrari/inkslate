//! A screen as the host describes it: one component a line, a child one
//! space deeper than its parent.
//!
//! ```text
//! inkslate 1
//! title Focus
//! v 16
//!  text title Live dock on dessen
//!  progress 3 4
//!  button refresh Refresh
//! ```

use alloc::string::String;
use alloc::vec::Vec;

/// The description version this app reads.
const VERSION: &str = "inkslate 1";

/// How a text is set.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Title,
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
    /// Children in an outlined box.
    Card(Vec<Node>),
    Text(Style, String),
    Rule,
    /// What is left of the room, empty.
    Spacer,
    Badge(String),
    Progress(u32, u32),
    /// A button and the action it sends the host, by its place in
    /// [`Described::actions`].
    Button(usize, String),
}

/// A described screen.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Described {
    pub title: String,
    pub root: Vec<Node>,
    /// The action each button names, in the order the buttons come.
    pub actions: Vec<String>,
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
    /// [`Refused::Line`] for a component it does not know.
    pub fn read(text: &str) -> Result<Described, Refused> {
        let mut lines = text.lines().enumerate().peekable();
        if lines.next().map(|(_, line)| line.trim_end()) != Some(VERSION) {
            return Err(Refused::Version);
        }
        let mut described = Described::default();
        if let Some((_, line)) = lines.peek()
            && let Some(title) = line.strip_prefix("title ")
        {
            described.title = title.trim().into();
            lines.next();
        }
        described.root = children(&mut lines, 0, &mut described.actions)?;
        match lines.next() {
            Some((at, _)) => Err(Refused::Line(at + 1)),
            None => Ok(described),
        }
    }
}

type Lines<'a> = core::iter::Peekable<core::iter::Enumerate<core::str::Lines<'a>>>;

/// The components at `depth`, each with the deeper lines under it.
fn children(
    lines: &mut Lines<'_>,
    depth: usize,
    actions: &mut Vec<String>,
) -> Result<Vec<Node>, Refused> {
    let mut made = Vec::new();
    while let Some((at, line)) = lines.peek().copied() {
        let line = line.trim_end();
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
                gap: said.parse().map_err(|_| refused)?,
                children: children(lines, depth + 1, actions)?,
            },
            "card" => Node::Card(children(lines, depth + 1, actions)?),
            "text" => {
                let (style, words) = said.split_once(' ').ok_or(refused)?;
                let style = match style {
                    "title" => Style::Title,
                    "body" => Style::Body,
                    "bold" => Style::Bold,
                    "small" => Style::Small,
                    _ => return Err(refused),
                };
                Node::Text(style, words.into())
            }
            "rule" => Node::Rule,
            "spacer" => Node::Spacer,
            "badge" => Node::Badge(said.into()),
            "progress" => {
                let (done, total) = said.split_once(' ').ok_or(refused)?;
                Node::Progress(
                    done.parse().map_err(|_| refused)?,
                    total.parse().map_err(|_| refused)?,
                )
            }
            "button" => {
                let (action, label) = said.split_once(' ').ok_or(refused)?;
                actions.push(action.into());
                Node::Button(actions.len() - 1, label.into())
            }
            _ => return Err(refused),
        });
    }
    Ok(made)
}

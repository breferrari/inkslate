use std::fmt::Write as _;

use crate::Layout;
use crate::layout::{AgentFeedPayload, CommandPayload, FocusPayload, MediaPayload};

/// The first line of a description: the format's name and version.
pub const DESCRIPTION_VERSION: &str = "inkslate 1";

/// The most bytes a description holds.
pub const MAX_DESCRIPTION_BYTES: usize = 1024;

/// The most bytes one text or label holds.
const MAX_WORDS_BYTES: usize = 240;

/// The fewest bytes a text is cut to when a description is too long.
const MIN_WORDS_BYTES: usize = 15;

/// How a text is set on the reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextRole {
    /// The screen's headline.
    Title,
    /// Ordinary text.
    Body,
    /// Ordinary text, in bold.
    Bold,
    /// A caption.
    Small,
}

impl TextRole {
    fn name(self) -> &'static str {
        match self {
            TextRole::Title => "title",
            TextRole::Body => "body",
            TextRole::Bold => "bold",
            TextRole::Small => "small",
        }
    }
}

/// One part of a described screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Component {
    /// Children top to bottom, this many pixels apart.
    Column(u32, Vec<Component>),
    /// Children side by side, this many pixels apart.
    Row(u32, Vec<Component>),
    /// Children in an outlined box.
    Card(Vec<Component>),
    /// Wrapped text.
    Text(TextRole, String),
    /// A line across.
    Rule,
    /// The room that is left in a stack.
    Spacer,
    /// A short label on a plaque.
    Badge(String),
    /// A bar filled to the first number of the second.
    Progress(u32, u32),
    /// A button and the action it names. The action holds no space.
    Button(String, String),
}

/// A screen as the reader app lays it out, in place of a finished frame.
///
/// Its text form is the screen description contract, version 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Description {
    /// The name the reader shows in its bar.
    pub title: String,
    /// The screen's parts, top to bottom.
    pub parts: Vec<Component>,
}

impl Description {
    /// Describes a layout, with its payload-age stamp when there is one.
    ///
    /// To fit [`MAX_DESCRIPTION_BYTES`], items are dropped from the end of the
    /// layout's list, and then every text is cut shorter.
    #[must_use]
    pub fn of(layout: &Layout, stamp: Option<&str>) -> Description {
        let mut layout = layout.clone();
        let mut most = MAX_WORDS_BYTES;
        loop {
            let mut described = Description {
                title: title(&layout).to_owned(),
                parts: parts(&layout, stamp),
            };
            described.parts.iter_mut().for_each(|part| cut(part, most));
            if described.to_text().len() <= MAX_DESCRIPTION_BYTES {
                return described;
            }
            if !shorten(&mut layout) {
                if most <= MIN_WORDS_BYTES {
                    return described;
                }
                most /= 2;
            }
        }
    }

    /// The description as the reader fetches it.
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut text = format!("{DESCRIPTION_VERSION}\n");
        if let Some(title) = words(&self.title) {
            let _ = writeln!(text, "title {title}");
        }
        for part in &self.parts {
            write_component(&mut text, part, 0);
        }
        text
    }
}

fn write_component(text: &mut String, component: &Component, depth: usize) {
    let indent = " ".repeat(depth);
    let children = match component {
        Component::Column(gap, children) => {
            let _ = writeln!(text, "{indent}v {gap}");
            children
        }
        Component::Row(gap, children) => {
            let _ = writeln!(text, "{indent}h {gap}");
            children
        }
        Component::Card(children) => {
            let _ = writeln!(text, "{indent}card");
            children
        }
        Component::Text(role, said) => {
            if let Some(said) = words(said) {
                let _ = writeln!(text, "{indent}text {} {said}", role.name());
            }
            return;
        }
        Component::Rule => {
            let _ = writeln!(text, "{indent}rule");
            return;
        }
        Component::Spacer => {
            let _ = writeln!(text, "{indent}spacer");
            return;
        }
        Component::Badge(label) => {
            if let Some(label) = words(label) {
                let _ = writeln!(text, "{indent}badge {label}");
            }
            return;
        }
        Component::Progress(done, total) => {
            let _ = writeln!(text, "{indent}progress {done} {total}");
            return;
        }
        Component::Button(action, label) => {
            let action: String = action.split_whitespace().collect();
            if let (Some(label), false) = (words(label), action.is_empty()) {
                let _ = writeln!(text, "{indent}button {action} {label}");
            }
            return;
        }
    };
    for child in children {
        write_component(text, child, depth + 1);
    }
}

/// `said` on one line, in characters the reader's interface font draws, and
/// within [`MAX_WORDS_BYTES`]. `None` when nothing is left to show.
fn words(said: &str) -> Option<String> {
    let line = said.split_whitespace().collect::<Vec<_>>().join(" ");
    // The font has no middle dot.
    let mut line = line.replace(" · ", ", ").replace('·', "-");
    clip(&mut line, MAX_WORDS_BYTES);
    (!line.is_empty()).then_some(line)
}

/// Cuts `line` to at most `most` bytes, at a character boundary.
fn clip(line: &mut String, most: usize) {
    if line.len() > most {
        let mut end = most;
        while !line.is_char_boundary(end) {
            end -= 1;
        }
        line.truncate(end);
    }
}

/// Cuts every text and label under `component` to `most` bytes.
fn cut(component: &mut Component, most: usize) {
    match component {
        Component::Column(_, children)
        | Component::Row(_, children)
        | Component::Card(children) => {
            children.iter_mut().for_each(|child| cut(child, most));
        }
        Component::Text(_, said) | Component::Badge(said) | Component::Button(_, said) => {
            clip(said, most);
        }
        Component::Rule | Component::Spacer | Component::Progress(..) => {}
    }
}

fn title(layout: &Layout) -> &'static str {
    match layout {
        Layout::Command(_) => "Command",
        Layout::Focus(_) => "Focus",
        Layout::AgentFeed(_) => "Agent Feed",
        Layout::Media(_) => "Now Playing",
    }
}

/// Drops the last item of the layout's list. `false` when it has none left.
fn shorten(layout: &mut Layout) -> bool {
    match layout {
        Layout::Command(payload) => payload.feeds.pop().is_some(),
        Layout::AgentFeed(payload) => payload.items.pop().is_some(),
        Layout::Focus(_) | Layout::Media(_) => false,
    }
}

fn parts(layout: &Layout, stamp: Option<&str>) -> Vec<Component> {
    let mut parts = match layout {
        Layout::Command(payload) => command(payload),
        Layout::Focus(payload) => focus(payload),
        Layout::AgentFeed(payload) => agent_feed(payload),
        Layout::Media(payload) => media(payload),
    };
    if let Some(stamp) = stamp {
        parts.push(Component::Spacer);
        parts.push(small(stamp));
    }
    vec![Component::Column(16, parts)]
}

fn text(role: TextRole, said: &str) -> Component {
    Component::Text(role, said.to_owned())
}

fn small(said: &str) -> Component {
    text(TextRole::Small, said)
}

/// A name at the left edge and something at the right.
fn heading(name: &str, trailing: Component) -> Component {
    Component::Row(
        8,
        vec![text(TextRole::Bold, name), Component::Spacer, trailing],
    )
}

fn command(payload: &CommandPayload) -> Vec<Component> {
    let mut parts = Vec::new();
    if let Some(up_next) = &payload.up_next {
        parts.push(small("UP NEXT"));
        parts.push(text(TextRole::Title, &up_next.title));
        parts.push(text(TextRole::Body, &up_next.detail));
        parts.push(Component::Rule);
    }
    for feed in &payload.feeds {
        parts.push(heading(&feed.name, Component::Badge(feed.badge.clone())));
        parts.push(text(TextRole::Body, &feed.detail));
    }
    parts
}

fn focus(payload: &FocusPayload) -> Vec<Component> {
    let mut parts = vec![
        small(&payload.session),
        text(TextRole::Title, &payload.target),
    ];
    if let Some(sessions) = payload.sessions {
        parts.push(Component::Progress(sessions.done, sessions.total));
    }
    parts.push(text(TextRole::Body, &payload.progress));
    if let Some(next) = &payload.next {
        parts.push(Component::Rule);
        parts.push(Component::Row(
            12,
            vec![text(TextRole::Bold, "Next"), text(TextRole::Body, next)],
        ));
    }
    parts
}

fn agent_feed(payload: &AgentFeedPayload) -> Vec<Component> {
    let mut parts = Vec::new();
    for (index, item) in payload.items.iter().enumerate() {
        let message = vec![
            heading(&item.sender, small(&item.timestamp)),
            text(TextRole::Body, &item.summary),
        ];
        if index == 0 {
            parts.push(Component::Card(message));
        } else {
            if index > 1 {
                parts.push(Component::Rule);
            }
            parts.extend(message);
        }
    }
    parts
}

fn media(payload: &MediaPayload) -> Vec<Component> {
    let mut parts = vec![
        small(&payload.source),
        text(TextRole::Title, &payload.title),
        text(TextRole::Body, &payload.artist),
        small(&payload.album),
    ];
    if let (Some(at), Some(length)) = (payload.progress_sec, payload.duration_sec)
        && length > 0
    {
        parts.push(Component::Progress(at.min(length), length));
    }
    match payload.is_playing {
        Some(true) => parts.push(small("Playing")),
        Some(false) => parts.push(small("Paused")),
        None => {}
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{Feed, FeedItem, Sessions, UpNext};

    fn text_of(layout: &Layout, stamp: Option<&str>) -> String {
        Description::of(layout, stamp).to_text()
    }

    fn focus_layout() -> Layout {
        Layout::Focus(FocusPayload {
            session: "FOCUS SESSION 3 / 4".into(),
            target: "Live dock".into(),
            progress: "3 of 4 sessions".into(),
            sessions: Some(Sessions { done: 3, total: 4 }),
            next: Some("Record the demo".into()),
        })
    }

    fn feed_layout(count: usize, summary: &str) -> Layout {
        Layout::AgentFeed(AgentFeedPayload {
            items: (0..count)
                .map(|index| FeedItem {
                    sender: format!("agent-{index}"),
                    timestamp: "14:10".into(),
                    summary: summary.into(),
                })
                .collect(),
        })
    }

    #[test]
    fn components_nest() {
        let described = Description {
            title: "Any".into(),
            parts: vec![Component::Column(
                4,
                vec![
                    Component::Card(vec![Component::Row(
                        2,
                        vec![Component::Badge("OK".into()), Component::Spacer],
                    )]),
                    Component::Rule,
                    Component::Progress(1, 2),
                    Component::Button("refresh".into(), "Try Again".into()),
                ],
            )],
        };
        assert_eq!(
            described.to_text(),
            "inkslate 1\ntitle Any\nv 4\n card\n  h 2\n   badge OK\n   spacer\n rule\n progress 1 2\n button refresh Try Again\n"
        );
    }

    #[test]
    fn focus_described() {
        assert_eq!(
            text_of(&focus_layout(), Some("Dec 21 · 12:42")),
            "inkslate 1\ntitle Focus\nv 16\n text small FOCUS SESSION 3 / 4\n text title Live dock\n progress 3 4\n text body 3 of 4 sessions\n rule\n h 12\n  text bold Next\n  text body Record the demo\n spacer\n text small Dec 21, 12:42\n"
        );
    }

    #[test]
    fn command_described() {
        let layout = Layout::Command(CommandPayload {
            up_next: Some(UpNext {
                title: "Release review".into(),
                detail: "22:00, 25 min".into(),
            }),
            feeds: vec![Feed {
                name: "ci-runner".into(),
                detail: "Job 1842 packing".into(),
                badge: "SYNC".into(),
            }],
        });
        assert_eq!(
            text_of(&layout, None),
            "inkslate 1\ntitle Command\nv 16\n text small UP NEXT\n text title Release review\n text body 22:00, 25 min\n rule\n h 8\n  text bold ci-runner\n  spacer\n  badge SYNC\n text body Job 1842 packing\n"
        );
    }

    #[test]
    fn feed_described() {
        assert_eq!(
            text_of(&feed_layout(3, "Done."), None),
            "inkslate 1\ntitle Agent Feed\nv 16\n card\n  h 8\n   text bold agent-0\n   spacer\n   text small 14:10\n  text body Done.\n h 8\n  text bold agent-1\n  spacer\n  text small 14:10\n text body Done.\n rule\n h 8\n  text bold agent-2\n  spacer\n  text small 14:10\n text body Done.\n"
        );
    }

    #[test]
    fn media_described() {
        let media: MediaPayload = serde_json::from_str(
            r#"{"title":"Night Ferry","artist":"Harbor Line","album":"Low Tide","source":"Apple Music","progress_sec":30,"duration_sec":120,"is_playing":false}"#,
        )
        .unwrap();
        assert_eq!(
            text_of(&Layout::Media(media), None),
            "inkslate 1\ntitle Now Playing\nv 16\n text small Apple Music\n text title Night Ferry\n text body Harbor Line\n text small Low Tide\n progress 30 120\n text small Paused\n"
        );
    }

    #[test]
    fn line_breaks_become_spaces() {
        let text = text_of(&feed_layout(1, "one\ntwo\r\n  three"), None);
        assert!(text.contains(" text body one two three\n"));
    }

    #[test]
    fn empty_text_left_out() {
        let text = text_of(&feed_layout(1, " \n "), None);
        assert!(!text.contains("text body"));
    }

    #[test]
    fn long_text_cut() {
        let text = text_of(&feed_layout(1, &"é".repeat(400)), None);
        let line = text
            .lines()
            .find(|line| line.contains("text body"))
            .unwrap();
        assert_eq!(line.trim_start(), format!("text body {}", "é".repeat(120)));
    }

    #[test]
    fn fits_the_limit() {
        let long = "long ".repeat(200);
        let feeds = ["first", "second", "third"].map(|name| Feed {
            name: name.into(),
            detail: long.clone(),
            badge: long.clone(),
        });
        let layout = Layout::Command(CommandPayload {
            up_next: None,
            feeds: feeds.into(),
        });
        let text = text_of(&layout, Some("Dec 21 · 12:42"));
        assert!(text.len() <= MAX_DESCRIPTION_BYTES);
        assert!(text.contains("first") && !text.contains("third"));
        assert!(text.ends_with(" text small Dec 21, 12:42\n"));
    }

    #[test]
    fn texts_cut_without_a_list() {
        let long = "long ".repeat(200);
        let layout = Layout::Focus(FocusPayload {
            session: long.clone(),
            target: long.clone(),
            progress: long.clone(),
            sessions: None,
            next: Some(long),
        });
        let text = text_of(&layout, Some("Dec 21 · 12:42"));
        assert!(text.len() <= MAX_DESCRIPTION_BYTES);
        assert!(text.contains(" text title long long"));
    }

    #[test]
    fn middle_dot_replaced() {
        let layout = feed_layout(1, "22:00 · 25 min, a·b");
        let text = text_of(&layout, Some("Dec 21 · 12:42"));
        assert!(text.contains(" text body 22:00, 25 min, a-b\n"));
        assert!(text.contains(" text small Dec 21, 12:42\n"));
        assert!(!text.contains('·'));
    }

    #[test]
    fn items_dropped_from_the_end() {
        let mut layout = feed_layout(2, "Done.");
        assert!(shorten(&mut layout));
        assert!(!text_of(&layout, None).contains("agent-1"));
        assert!(!shorten(&mut focus_layout()));
    }
}

use std::fmt::Write as _;

use inkslate_core::{
    ActionLabel, ActionName, Approval, ApprovalState, KeyState, Orientation, Taps,
};

use crate::layout::{AgentFeedPayload, CommandPayload, FocusPayload, MediaPayload, clock_time};
use crate::{Cover, Layout};

/// The first line of a description: the format's name and version.
pub const DESCRIPTION_VERSION: &str = "inkslate 3";

/// The first line of a description with keys and no picture: a macropad's, for
/// one.
const KEYS_VERSION: &str = "inkslate 4";

/// The first line of a description with a picture, with or without keys.
const PICTURE_VERSION: &str = "inkslate 5";

/// The band of a macropad.
const MACROPAD: &str = "MACROPAD";

/// The most bytes a served description holds.
pub const MAX_DESCRIPTION_BYTES: usize = 1024;

/// The room kept for what a server adds when it serves a description: the
/// answer time, `now HH:MM`, and the tag, `tag` with 64 hex digits, each
/// with its line end.
const SERVED_BYTES: usize = 10 + 69;

/// As [`SERVED_BYTES`] on a reader with a deck, where the answer time has a
/// date: `now MMM DD, HH:MM`.
const DECK_SERVED_BYTES: usize = SERVED_BYTES + 8;

/// The action of the button that approves.
pub const ACTION_APPROVE: &str = "approve";

/// The action of the button that rejects.
pub const ACTION_REJECT: &str = "reject";

/// The band of a media layout.
const NOW_PLAYING: &str = "NOW PLAYING";

/// The most bytes one text or label holds.
const MAX_WORDS_BYTES: usize = 240;

/// The fewest bytes a text is cut to when a description is too long.
const MIN_WORDS_BYTES: usize = 15;

/// The most bytes the title and each other text of a Now Playing page with a
/// cover or keys hold.
const MAX_TITLE_BYTES: usize = 64;
const MAX_LINE_BYTES: usize = 48;

/// How a text is set on the reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextRole {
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
            TextRole::Body => "body",
            TextRole::Bold => "bold",
            TextRole::Small => "small",
        }
    }
}

/// How a pill is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PillKind {
    /// Filled with ink: what needs a look.
    Fill,
    /// Outlined.
    Line,
}

impl PillKind {
    fn name(self) -> &'static str {
        match self {
            PillKind::Fill => "fill",
            PillKind::Line => "line",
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
    /// Children in a heavy outline, under this label. A description holds
    /// one at most.
    Card(String, Vec<Component>),
    /// Wrapped text.
    Text(TextRole, String),
    /// A time in large digits: hours, then minutes.
    Digits(u32, u32),
    /// Squares in a row: how many are filled, of how many.
    Squares(u32, u32),
    /// A short label in a capsule.
    Pill(PillKind, String),
    /// A button: how it is drawn, the action a press sends, and its label.
    Button(PillKind, String, String),
    /// A key of a macropad or a Now Playing page.
    Key(Key),
    /// The page's cover: its side in pixels, and its identity.
    Picture(u32, String),
    /// A line across.
    Rule,
    /// The room that is left in a stack.
    Spacer,
}

/// A macropad's key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    /// The action a press names.
    pub action: ActionName,
    /// What the key is called.
    pub label: ActionLabel,
    /// How many taps send its press.
    pub taps: Taps,
    /// What it says of its action. A key is solid when it says `ON`.
    pub state: Option<KeyState>,
}

/// What ties a press to the page its button or key was on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageMark {
    /// The page's identity: 16 lowercase hex digits.
    pub id: String,
    /// The highest press counter the host has accepted for the reader.
    pub count: u64,
}

/// A screen as the reader app lays it out, in place of a finished frame.
///
/// Its text form is the screen description contract, version 5 with a cover, 4
/// with keys, and 3 for the rest, without the answer time and the tag a server adds as
/// the last lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Description {
    /// The name in the band across the top.
    pub band: String,
    /// The page's identity and press counter, on a page with buttons or
    /// keys.
    pub page: Option<PageMark>,
    /// The screen's parts, top to bottom.
    pub parts: Vec<Component>,
}

impl Description {
    /// Describes a layout.
    ///
    /// To leave room for the answer time within [`MAX_DESCRIPTION_BYTES`],
    /// items are dropped from the end of the layout's list, and then every
    /// text is cut shorter.
    #[must_use]
    pub fn of(layout: &Layout) -> Description {
        Self::fitted(layout, band(layout), SERVED_BYTES)
    }

    /// Describes a Now Playing page that has a cover or is to have keys. Its
    /// texts are cut, so that they push neither off the panel. The keys are
    /// added when it is served, by [`with_keys`].
    #[must_use]
    pub fn now_playing(
        payload: &MediaPayload,
        cover: Option<&Cover>,
        orientation: Orientation,
    ) -> Description {
        let payload = MediaPayload {
            title: marked(&payload.title, MAX_TITLE_BYTES),
            artist: marked(&payload.artist, MAX_LINE_BYTES),
            album: marked(&payload.album, MAX_LINE_BYTES),
            source: marked(&payload.source, MAX_LINE_BYTES),
            ..payload.clone()
        };
        let words = Component::Column(6, media_words(&payload));
        let state = media_state(&payload);
        let picture = cover.map(|cover| Component::Picture(cover.side, cover.id.clone()));
        let parts = match picture {
            Some(picture) if orientation.is_landscape() => {
                let mut beside = vec![words];
                beside.extend(state);
                vec![Component::Row(
                    16,
                    vec![picture, Component::Column(16, beside)],
                )]
            }
            picture => picture
                .map(|picture| {
                    Component::Row(0, vec![Component::Spacer, picture, Component::Spacer])
                })
                .into_iter()
                .chain([words])
                .chain(state)
                .collect(),
        };
        Description::new(NOW_PLAYING, None, parts)
    }

    /// Describes a layout as a page of a deck, the `place`th of `pages`,
    /// under `name` or else the layout's.
    ///
    /// It is cut as [`Description::of`] cuts, and leaves room for a time with
    /// a date.
    #[must_use]
    pub fn deck_page(
        layout: &Layout,
        name: Option<&str>,
        place: usize,
        pages: usize,
    ) -> Description {
        let name = name.unwrap_or(short_band(band(layout)));
        let band = format!("{name} {place}/{pages}");
        Self::fitted(layout, &band, DECK_SERVED_BYTES)
    }

    /// A layout's description under `band`, with `room` bytes left.
    fn fitted(layout: &Layout, band: &str, room: usize) -> Description {
        let describe = |layout: &Layout| Description::new(band, None, parts(layout));
        let mut layout = layout.clone();
        let mut described = describe(&layout);
        while !described.fits(room) && shorten(&mut layout) {
            described = describe(&layout);
        }
        described.trimmed(room)
    }

    /// Describes an approval in `state`, which it reached at `when`, a time
    /// as the reader shows it.
    ///
    /// To stay within [`MAX_DESCRIPTION_BYTES`] every text but the question is
    /// cut, and a cut text ends in dots: the owner decides on what is shown.
    ///
    /// A pending approval has its two buttons only when `page` is given. A
    /// reader that cannot sign a press is told its buttons are off.
    #[must_use]
    pub fn approval(
        approval: &Approval,
        state: ApprovalState,
        when: &str,
        page: Option<PageMark>,
    ) -> Description {
        let buttons = page.is_some();
        let page = page.filter(|_| state == ApprovalState::Pending);
        let mut most = MAX_WORDS_BYTES;
        loop {
            let parts = approval_parts(approval, state, when, buttons, most);
            let described = Description::new(approval_band(state), page.clone(), parts);
            if described.fits(SERVED_BYTES) || most <= MIN_WORDS_BYTES {
                return described;
            }
            most /= 2;
        }
    }

    /// Describes a macropad: `keys` in rows of two on a portrait reader and of
    /// three on a landscape one. Without a `page` no key can be pressed.
    #[must_use]
    pub fn macropad(keys: &[Key], orientation: Orientation, page: Option<PageMark>) -> Description {
        let columns = if orientation.is_landscape() { 3 } else { 2 };
        let rows = keys.chunks(columns).map(|row| {
            let mut cells: Vec<Component> = row.iter().cloned().map(Component::Key).collect();
            cells.resize(columns, Component::Spacer);
            Component::Row(12, cells)
        });
        Description::new(MACROPAD, page, rows.collect())
    }

    fn new(band: &str, page: Option<PageMark>, mut parts: Vec<Component>) -> Description {
        parts.iter_mut().for_each(|part| cut(part, MAX_WORDS_BYTES));
        Description {
            band: band.to_owned(),
            page,
            parts,
        }
    }

    fn fits(&self, room: usize) -> bool {
        self.to_text().len() + room <= MAX_DESCRIPTION_BYTES
    }

    /// The description with every text cut shorter until it fits.
    fn trimmed(mut self, room: usize) -> Description {
        let mut most = MAX_WORDS_BYTES;
        while !self.fits(room) && most > MIN_WORDS_BYTES {
            most /= 2;
            self.parts.iter_mut().for_each(|part| cut(part, most));
        }
        self
    }

    /// The description as it is stored.
    #[must_use]
    pub fn to_text(&self) -> String {
        let band = words(&self.band).unwrap_or_default();
        let version = if self.parts.iter().any(|part| has(part, &is_picture)) {
            PICTURE_VERSION
        } else if self.parts.iter().any(|part| has(part, &is_key)) {
            KEYS_VERSION
        } else {
            DESCRIPTION_VERSION
        };
        let mut text = format!("{version}\nband {band}\n");
        if let Some(page) = &self.page {
            write_mark(&mut text, page);
        }
        for part in &self.parts {
            write_component(&mut text, part, 0);
        }
        text
    }
}

/// A stored description as the first of `pages` on a reader with a deck: its
/// place is added to the band.
///
/// The stored text was fitted without the place and without a date in its
/// answer time. When they do not fit, the longest text is cut to make room,
/// and ends in dots.
#[must_use]
pub fn first_of_deck(stored: &str, pages: usize) -> String {
    let mut lines: Vec<String> = stored.lines().map(str::to_owned).collect();
    if let Some(line) = lines.get_mut(1) {
        let name = line.strip_prefix("band ").unwrap_or_default();
        *line = format!("band {} 1/{pages}", short_band(name));
    }
    let most = MAX_DESCRIPTION_BYTES - DECK_SERVED_BYTES;
    let size = |lines: &[String]| lines.iter().map(|line| line.len() + 1).sum::<usize>();
    let over = size(&lines).saturating_sub(most);
    let longest = lines
        .iter_mut()
        .filter(|line| line.trim_start().starts_with("text "))
        .max_by_key(|line| line.len());
    if let Some(line) = longest.filter(|line| over > 0 && line.len() > over + MIN_WORDS_BYTES) {
        *line = marked(line, line.len() - over);
    }
    // The last line is never the parent of another, so it can go alone.
    while size(&lines) > most {
        lines.pop();
    }
    lines.iter().flat_map(|line| [line, "\n"]).collect()
}

/// A layout's band where a page's place follows it. The corner of a 480 px
/// panel needs the room `NOW` takes.
fn short_band(band: &str) -> &str {
    if band == NOW_PLAYING { "PLAYING" } else { band }
}

fn is_key(component: &Component) -> bool {
    matches!(component, Component::Key(_))
}

fn is_picture(component: &Component) -> bool {
    matches!(component, Component::Picture(..))
}

/// Whether `component` or one under it is `wanted`.
fn has(component: &Component, wanted: &dyn Fn(&Component) -> bool) -> bool {
    wanted(component)
        || match component {
            Component::Column(_, children)
            | Component::Row(_, children)
            | Component::Card(_, children) => children.iter().any(|child| has(child, wanted)),
            _ => false,
        }
}

/// Whether `stored` is a layout's description as this version writes one.
#[must_use]
pub fn is_current(stored: &str) -> bool {
    matches!(
        stored.lines().next(),
        Some(DESCRIPTION_VERSION | PICTURE_VERSION)
    )
}

/// A stored Now Playing description with a row of `keys` at its foot.
/// Without a `page` none can be pressed.
#[must_use]
pub fn with_keys(stored: &str, keys: &[Key], page: Option<&PageMark>) -> String {
    let mut text = String::with_capacity(MAX_DESCRIPTION_BYTES);
    for (at, line) in stored.lines().enumerate() {
        let line = match at {
            0 if line == DESCRIPTION_VERSION => KEYS_VERSION,
            _ => line,
        };
        let _ = writeln!(text, "{line}");
        if at == 1
            && let Some(page) = page
        {
            write_mark(&mut text, page);
        }
    }
    let row = keys.iter().cloned().map(Component::Key).collect();
    write_component(&mut text, &Component::Spacer, 0);
    write_component(&mut text, &Component::Row(12, row), 0);
    text
}

fn write_mark(text: &mut String, page: &PageMark) {
    let _ = writeln!(text, "page {}\ncount {}", page.id, page.count);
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
        Component::Card(label, children) => {
            let label = words(label).unwrap_or_default();
            let _ = writeln!(text, "{indent}card {label}");
            children
        }
        Component::Text(role, said) => {
            if let Some(said) = words(said) {
                let _ = writeln!(text, "{indent}text {} {said}", role.name());
            }
            return;
        }
        Component::Digits(hours, minutes) => {
            let _ = writeln!(text, "{indent}digits {hours} {minutes}");
            return;
        }
        Component::Squares(done, total) => {
            let _ = writeln!(text, "{indent}squares {done} {total}");
            return;
        }
        Component::Pill(kind, label) => {
            if let Some(label) = words(label) {
                let _ = writeln!(text, "{indent}pill {} {label}", kind.name());
            }
            return;
        }
        Component::Button(kind, action, label) => {
            if let Some(label) = words(label) {
                let _ = writeln!(text, "{indent}button {} {action} {label}", kind.name());
            }
            return;
        }
        Component::Key(key) => {
            let on = key.state.as_ref().is_some_and(KeyState::is_on);
            let style = if on { PillKind::Fill } else { PillKind::Line };
            let label = words(key.label.as_str()).unwrap_or_default();
            // A character the font lacks can become several.
            let label: String = label.chars().take(ActionLabel::MAX_CHARS).collect();
            let _ = writeln!(
                text,
                "{indent}key {} {} {} {} {label}",
                style.name(),
                key.action,
                key.taps.count(),
                key.state.as_ref().map_or("-", KeyState::as_str),
            );
            return;
        }
        Component::Picture(side, id) => {
            let _ = writeln!(text, "{indent}picture {side} {id}");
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
    };
    for child in children {
        write_component(text, child, depth + 1);
    }
}

/// `said` on one line, in characters the reader's interface font draws, and
/// within [`MAX_WORDS_BYTES`]. `None` when nothing is left to show.
fn words(said: &str) -> Option<String> {
    let line = said.split_whitespace().collect::<Vec<_>>().join(" ");
    // The font has no middle dot and no ellipsis.
    let mut line = line
        .replace(" · ", ", ")
        .replace('·', "-")
        .replace('…', "...");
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

/// `said` within `most` bytes, ending in dots when it was cut.
fn marked(said: &str, most: usize) -> String {
    const DOTS: &str = "...";
    let mut said = said.to_owned();
    if said.len() > most {
        clip(&mut said, most.saturating_sub(DOTS.len()));
        said.push_str(DOTS);
    }
    said
}

/// Cuts every text and label under `component` to `most` bytes.
fn cut(component: &mut Component, most: usize) {
    match component {
        Component::Column(_, children) | Component::Row(_, children) => {
            children.iter_mut().for_each(|child| cut(child, most));
        }
        Component::Card(label, children) => {
            clip(label, most);
            children.iter_mut().for_each(|child| cut(child, most));
        }
        Component::Text(_, said) | Component::Pill(_, said) | Component::Button(_, _, said) => {
            clip(said, most);
        }
        Component::Key(_)
        | Component::Picture(..)
        | Component::Rule
        | Component::Spacer
        | Component::Digits(..)
        | Component::Squares(..) => {}
    }
}

fn approval_band(state: ApprovalState) -> &'static str {
    match state {
        ApprovalState::Pending => "APPROVAL",
        ApprovalState::Approved => "APPROVED",
        ApprovalState::Rejected => "REJECTED",
        ApprovalState::Withdrawn => "WITHDRAWN",
        ApprovalState::Expired => "EXPIRED",
    }
}

fn approval_parts(
    approval: &Approval,
    state: ApprovalState,
    when: &str,
    buttons: bool,
    most: usize,
) -> Vec<Component> {
    let question = text(
        TextRole::Bold,
        &marked(approval.question(), MAX_WORDS_BYTES),
    );
    let asker = marked(approval.asker(), most);
    if state != ApprovalState::Pending {
        let decided = match state {
            ApprovalState::Approved => "Approved",
            ApprovalState::Rejected => "Rejected",
            ApprovalState::Withdrawn => "Withdrawn",
            _ => "Expired",
        };
        return vec![
            Component::Card("REQUEST".into(), vec![question, small(&asker)]),
            text(TextRole::Body, &format!("{decided} at {when}")),
        ];
    }
    let asks = edges(text(TextRole::Bold, &asker), small(when));
    let mut parts = vec![Component::Card(
        "REQUEST".into(),
        vec![asks, question, small(&marked(approval.context(), most))],
    )];
    parts.extend(ruled(approval.facts().iter().map(|(name, value)| {
        edges(
            small(&marked(name, most)),
            text(TextRole::Body, &marked(value, most)),
        )
    })));
    if !approval.changes().is_empty() {
        let mut lines = vec![small("CHANGE")];
        lines.extend(
            approval
                .changes()
                .iter()
                .map(|change| small(&marked(change, most))),
        );
        parts.push(Component::Column(4, lines));
    }
    parts.push(Component::Spacer);
    if buttons {
        parts.push(Component::Row(
            12,
            vec![
                Component::Button(PillKind::Line, ACTION_REJECT.into(), "Reject".into()),
                Component::Button(PillKind::Fill, ACTION_APPROVE.into(), "Approve".into()),
            ],
        ));
    } else {
        parts.push(small("Buttons are off for this reader."));
    }
    parts
}

fn band(layout: &Layout) -> &'static str {
    match layout {
        Layout::Command(_) => "COMMAND",
        Layout::Focus(_) => "FOCUS",
        Layout::AgentFeed(_) => "AGENT FEED",
        Layout::Media(_) => NOW_PLAYING,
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

fn parts(layout: &Layout) -> Vec<Component> {
    match layout {
        Layout::Command(payload) => command(payload),
        Layout::Focus(payload) => focus(payload),
        Layout::AgentFeed(payload) => agent_feed(payload),
        Layout::Media(payload) => media(payload),
    }
}

fn text(role: TextRole, said: &str) -> Component {
    Component::Text(role, said.to_owned())
}

fn small(said: &str) -> Component {
    text(TextRole::Small, said)
}

/// One part at the left edge and one at the right.
fn edges(left: Component, right: Component) -> Component {
    Component::Row(8, vec![left, Component::Spacer, right])
}

/// A name at the left edge and something at the right, over a line of
/// detail.
fn row(name: &str, trailing: Component, detail: Component) -> Component {
    let heading = edges(text(TextRole::Bold, name), trailing);
    Component::Column(4, vec![heading, detail])
}

/// `rows` with a rule between each two.
fn ruled(rows: impl IntoIterator<Item = Component>) -> Vec<Component> {
    let mut parts = Vec::new();
    for row in rows {
        if !parts.is_empty() {
            parts.push(Component::Rule);
        }
        parts.push(row);
    }
    parts
}

fn command(payload: &CommandPayload) -> Vec<Component> {
    let mut parts = Vec::new();
    if let Some(up_next) = &payload.up_next {
        parts.push(Component::Card(
            "NEXT".into(),
            vec![
                text(TextRole::Bold, &up_next.title),
                text(TextRole::Body, &up_next.detail),
            ],
        ));
    }
    parts.extend(ruled(payload.feeds.iter().map(|feed| {
        row(
            &feed.name,
            Component::Pill(PillKind::Line, feed.badge.clone()),
            small(&feed.detail),
        )
    })));
    parts
}

fn focus(payload: &FocusPayload) -> Vec<Component> {
    let mut parts = vec![
        small(&payload.session),
        text(TextRole::Bold, &payload.target),
    ];
    match payload.sessions {
        Some(sessions) => parts.push(Component::Squares(sessions.done, sessions.total)),
        None => parts.push(small(&payload.progress)),
    }
    if let Some((hours, minutes)) = payload.ends.as_deref().and_then(clock_time) {
        parts.push(small("ENDS AT"));
        parts.push(Component::Digits(hours, minutes));
    }
    if let Some(next) = &payload.next {
        parts.push(Component::Card(
            "NEXT".into(),
            vec![text(TextRole::Body, next)],
        ));
    }
    parts
}

fn agent_feed(payload: &AgentFeedPayload) -> Vec<Component> {
    let mut rows = payload.items.iter().map(|item| {
        (
            edges(text(TextRole::Bold, &item.sender), small(&item.timestamp)),
            text(TextRole::Body, &item.summary),
        )
    });
    let mut parts = Vec::new();
    if let Some((heading, message)) = rows.next() {
        parts.push(Component::Card("LATEST".into(), vec![heading, message]));
    }
    parts.extend(ruled(rows.map(|(heading, message)| {
        Component::Column(4, vec![heading, message])
    })));
    parts
}

fn media(payload: &MediaPayload) -> Vec<Component> {
    let mut parts = media_words(payload);
    parts.extend(media_state(payload));
    parts
}

fn media_words(payload: &MediaPayload) -> Vec<Component> {
    vec![
        small(&payload.source),
        text(TextRole::Bold, &payload.title),
        text(TextRole::Body, &payload.artist),
        small(&payload.album),
    ]
}

fn media_state(payload: &MediaPayload) -> Option<Component> {
    let state = if payload.is_playing? {
        "PLAYING"
    } else {
        "PAUSED"
    };
    Some(Component::Pill(PillKind::Line, state.into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{Feed, FeedItem, Sessions, UpNext};

    fn text_of(layout: &Layout) -> String {
        Description::of(layout).to_text()
    }

    fn focus_payload() -> FocusPayload {
        FocusPayload {
            session: "SESSION 3 OF 4".into(),
            target: "Live dock".into(),
            progress: "3 of 4 sessions".into(),
            sessions: Some(Sessions { done: 3, total: 4 }),
            next: Some("Record the demo".into()),
            starts: Some("13:45".into()),
            ends: Some("14:35".into()),
        }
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

    fn approval() -> Approval {
        let new = inkslate_core::NewApproval {
            asker: "deploy-bot".into(),
            question: "Ship build 412 to production?".into(),
            context: "All checks passed on main".into(),
            facts: vec![
                ("Branch".into(), "main".into()),
                ("Files".into(), "3".into()),
            ],
            changes: vec!["- retries: 3".into(), "+ retries: 5".into()],
            limit_secs: None,
        };
        Approval::new("9f2c41d07a3be518", new, 0).unwrap()
    }

    fn mark() -> Option<PageMark> {
        Some(PageMark {
            id: "9f2c41d07a3be518".into(),
            count: 41,
        })
    }

    #[test]
    fn pending_approval_described() {
        let text =
            Description::approval(&approval(), ApprovalState::Pending, "14:10", mark()).to_text();
        assert_eq!(
            text,
            "inkslate 3\nband APPROVAL\npage 9f2c41d07a3be518\ncount 41\ncard REQUEST\n h 8\n  text bold deploy-bot\n  spacer\n  text small 14:10\n text bold Ship build 412 to production?\n text small All checks passed on main\nh 8\n text small Branch\n spacer\n text body main\nrule\nh 8\n text small Files\n spacer\n text body 3\nv 4\n text small CHANGE\n text small - retries: 3\n text small + retries: 5\nspacer\nh 12\n button line reject Reject\n button fill approve Approve\n"
        );
    }

    #[test]
    fn no_buttons_without_a_mark() {
        let text =
            Description::approval(&approval(), ApprovalState::Pending, "14:10", None).to_text();
        assert!(!text.contains("button"));
        assert!(!text.contains("page "));
        assert!(!text.contains("count "));
        assert!(text.ends_with("text small Buttons are off for this reader.\n"));
    }

    #[test]
    fn decided_approval_described() {
        let text =
            Description::approval(&approval(), ApprovalState::Approved, "14:12", mark()).to_text();
        assert_eq!(
            text,
            "inkslate 3\nband APPROVED\ncard REQUEST\n text bold Ship build 412 to production?\n text small deploy-bot\ntext body Approved at 14:12\n"
        );
        let rejected =
            Description::approval(&approval(), ApprovalState::Rejected, "14:12", mark()).to_text();
        assert!(rejected.starts_with("inkslate 3\nband REJECTED\n"));
        assert!(rejected.ends_with("text body Rejected at 14:12\n"));
        assert!(!rejected.contains("button"));
    }

    #[test]
    fn largest_approval_fits() {
        let wide = |count: usize| "\u{10348}".repeat(count);
        let new = inkslate_core::NewApproval {
            asker: wide(24),
            question: wide(80),
            context: wide(96),
            facts: vec![(wide(16), wide(32)); 3],
            changes: vec![wide(48); 3],
            limit_secs: None,
        };
        let largest = Approval::new("9f2c41d07a3be518", new, 0).unwrap();
        let mark = Some(PageMark {
            id: "9f2c41d07a3be518".into(),
            count: u64::MAX,
        });
        let text = Description::approval(&largest, ApprovalState::Pending, "14:10", mark).to_text();
        assert!(text.len() + SERVED_BYTES <= MAX_DESCRIPTION_BYTES);
        assert!(text.contains("button fill approve Approve"));
    }

    #[test]
    fn question_shown_whole() {
        let words = |count: usize| {
            "слово ".repeat(count)[..]
                .chars()
                .take(count)
                .collect::<String>()
        };
        let question = format!(
            "{}, кроме продакшена",
            "Выпустить сборку 412 для всех клиентов прямо сейчас"
        );
        let new = inkslate_core::NewApproval {
            asker: words(24),
            question: question.clone(),
            context: words(96),
            facts: vec![(words(16), words(32)); 3],
            changes: vec![words(48); 3],
            limit_secs: None,
        };
        let asked = Approval::new("9f2c41d07a3be518", new, 0).unwrap();
        let text = Description::approval(&asked, ApprovalState::Pending, "14:10", mark()).to_text();
        assert!(text.len() + SERVED_BYTES <= MAX_DESCRIPTION_BYTES);
        assert!(text.contains(&format!(" text bold {question}\n")), "{text}");
        assert!(text.contains("...\n"), "a cut text says so: {text}");
    }

    fn key(action: &str, taps: Taps, state: &str, label: &str) -> Key {
        Key {
            action: ActionName::new(action).unwrap(),
            label: ActionLabel::new(label).unwrap(),
            taps,
            state: KeyState::new(state).ok(),
        }
    }

    fn four_keys() -> [Key; 4] {
        [
            key("focus", Taps::Two, "", "Focus 25m"),
            key("deploy", Taps::Two, "", "Deploy Staging"),
            key("ci", Taps::Two, "PASS", "CI Status"),
            key("lamp", Taps::One, "ON", "Desk Lamp"),
        ]
    }

    #[test]
    fn macropad_described() {
        let text = Description::macropad(&four_keys(), Orientation::Portrait, mark()).to_text();
        assert_eq!(
            text,
            "inkslate 4\nband MACROPAD\npage 9f2c41d07a3be518\ncount 41\nh 12\n key line focus 2 - Focus 25m\n key line deploy 2 - Deploy Staging\nh 12\n key line ci 2 PASS CI Status\n key fill lamp 1 ON Desk Lamp\n"
        );
        let bare = Description::macropad(&four_keys(), Orientation::Portrait, None).to_text();
        assert!(bare.starts_with("inkslate 4\nband MACROPAD\nh 12\n"));
    }

    #[test]
    fn short_rows_filled() {
        let rows = |count: usize, orientation| {
            let text = Description::macropad(&four_keys()[..count], orientation, None).to_text();
            text.lines()
                .skip(2)
                .map(|line| line.split_whitespace().next().unwrap())
                .collect::<Vec<_>>()
                .join(" ")
        };
        assert_eq!(rows(1, Orientation::Portrait), "h key spacer");
        assert_eq!(rows(3, Orientation::Portrait), "h key key h key spacer");
        assert_eq!(
            rows(4, Orientation::LandscapeCw),
            "h key key key h key spacer spacer"
        );
        assert_eq!(rows(3, Orientation::LandscapeCcw), "h key key key");
    }

    #[test]
    fn largest_macropad_fits() {
        for letter in ["\u{10348}", "…", "W"] {
            let largest = key(&"a".repeat(24), Taps::Two, "ABCDEFGH", &letter.repeat(16));
            let mark = Some(PageMark {
                id: "9f2c41d07a3be518".into(),
                count: u64::MAX,
            });
            let keys = vec![largest; 6];
            let text = Description::macropad(&keys, Orientation::Portrait, mark).to_text();
            let first = first_of_deck(&text, 9);
            assert!(first.len() + DECK_SERVED_BYTES <= MAX_DESCRIPTION_BYTES);
            assert!(first.contains("\nband MACROPAD 1/9\n"));
            assert_eq!(first.lines().count(), text.lines().count());
            for line in text.lines().filter(|line| line.contains("key ")) {
                let label = line.rsplit(' ').next().unwrap();
                assert_eq!(label.chars().count(), 16);
            }
        }
    }

    #[test]
    fn components_nest() {
        let described = Description {
            band: "ANY".into(),
            page: None,
            parts: vec![
                Component::Card(
                    "NEXT".into(),
                    vec![Component::Row(
                        2,
                        vec![
                            Component::Pill(PillKind::Fill, "OK".into()),
                            Component::Spacer,
                        ],
                    )],
                ),
                Component::Rule,
                Component::Squares(1, 2),
                Component::Digits(9, 5),
            ],
        };
        assert_eq!(
            described.to_text(),
            "inkslate 3\nband ANY\ncard NEXT\n h 2\n  pill fill OK\n  spacer\nrule\nsquares 1 2\ndigits 9 5\n"
        );
    }

    #[test]
    fn focus_described() {
        assert_eq!(
            text_of(&Layout::Focus(focus_payload())),
            "inkslate 3\nband FOCUS\ntext small SESSION 3 OF 4\ntext bold Live dock\nsquares 3 4\ntext small ENDS AT\ndigits 14 35\ncard NEXT\n text body Record the demo\n"
        );
    }

    #[test]
    fn focus_without_times() {
        let payload = FocusPayload {
            sessions: None,
            next: None,
            ends: None,
            ..focus_payload()
        };
        assert_eq!(
            text_of(&Layout::Focus(payload)),
            "inkslate 3\nband FOCUS\ntext small SESSION 3 OF 4\ntext bold Live dock\ntext small 3 of 4 sessions\n"
        );
    }

    #[test]
    fn command_described() {
        let feed = |name: &str, badge: &str| Feed {
            name: name.into(),
            detail: "Job 1842 packing".into(),
            badge: badge.into(),
        };
        let layout = Layout::Command(CommandPayload {
            up_next: Some(UpNext {
                title: "Release review".into(),
                detail: "22:00, 25 min".into(),
            }),
            feeds: vec![feed("ci-runner", "SYNC"), feed("inbox", "")],
        });
        assert_eq!(
            text_of(&layout),
            "inkslate 3\nband COMMAND\ncard NEXT\n text bold Release review\n text body 22:00, 25 min\nv 4\n h 8\n  text bold ci-runner\n  spacer\n  pill line SYNC\n text small Job 1842 packing\nrule\nv 4\n h 8\n  text bold inbox\n  spacer\n text small Job 1842 packing\n"
        );
    }

    #[test]
    fn command_without_next() {
        let layout = Layout::Command(CommandPayload {
            up_next: None,
            feeds: vec![Feed {
                name: "ci-runner".into(),
                detail: String::new(),
                badge: "OK".into(),
            }],
        });
        assert_eq!(
            text_of(&layout),
            "inkslate 3\nband COMMAND\nv 4\n h 8\n  text bold ci-runner\n  spacer\n  pill line OK\n"
        );
    }

    #[test]
    fn feed_described() {
        assert_eq!(
            text_of(&feed_layout(3, "Done.")),
            "inkslate 3\nband AGENT FEED\ncard LATEST\n h 8\n  text bold agent-0\n  spacer\n  text small 14:10\n text body Done.\nv 4\n h 8\n  text bold agent-1\n  spacer\n  text small 14:10\n text body Done.\nrule\nv 4\n h 8\n  text bold agent-2\n  spacer\n  text small 14:10\n text body Done.\n"
        );
    }

    #[test]
    fn short_feeds() {
        assert_eq!(
            text_of(&feed_layout(0, "")),
            "inkslate 3\nband AGENT FEED\n"
        );
        let one = text_of(&feed_layout(1, "Done."));
        assert!(one.contains("card LATEST\n") && !one.contains("rule"));
    }

    #[test]
    fn media_described() {
        let media: MediaPayload = serde_json::from_str(
            r#"{"title":"Night Ferry","artist":"Harbor Line","album":"Low Tide","source":"Apple Music","progress_sec":30,"duration_sec":120,"is_playing":false}"#,
        )
        .unwrap();
        assert_eq!(
            text_of(&Layout::Media(media)),
            "inkslate 3\nband NOW PLAYING\ntext small Apple Music\ntext bold Night Ferry\ntext body Harbor Line\ntext small Low Tide\npill line PAUSED\n"
        );
    }

    fn cover() -> Cover {
        Cover {
            id: "q3Zk".into(),
            side: 256,
            bmp: Vec::new(),
        }
    }

    fn media_key(name: &str, label: &str) -> Key {
        Key {
            action: ActionName::new(name).unwrap(),
            label: ActionLabel::new(label).unwrap(),
            taps: Taps::One,
            state: None,
        }
    }

    #[test]
    fn cover_and_keys_described() {
        let media: MediaPayload =
            serde_json::from_str(r#"{"title":"Night Ferry","is_playing":true}"#).unwrap();
        let cover = cover();
        let stored =
            Description::now_playing(&media, Some(&cover), Orientation::Portrait).to_text();
        assert_eq!(
            stored,
            "inkslate 5\nband NOW PLAYING\nh 0\n spacer\n picture 256 q3Zk\n spacer\nv 6\n text bold Night Ferry\npill line PLAYING\n"
        );
        let mark = PageMark {
            id: "9f2c41d07a3be518".into(),
            count: 41,
        };
        let served = with_keys(&stored, &[media_key("next", "Next")], Some(&mark));
        assert!(
            served.starts_with(
                "inkslate 5\nband NOW PLAYING\npage 9f2c41d07a3be518\ncount 41\nh 0\n"
            )
        );
        assert!(served.ends_with("PLAYING\nspacer\nh 12\n key line next 1 - Next\n"));

        let wide = Description::now_playing(&media, Some(&cover), Orientation::LandscapeCw);
        assert!(wide.to_text().contains(
            "h 16\n picture 256 q3Zk\n v 16\n  v 6\n   text bold Night Ferry\n  pill line PLAYING\n"
        ));
        let plain = Description::now_playing(&media, None, Orientation::Portrait).to_text();
        assert!(plain.starts_with("inkslate 3\n") && is_current(&plain) && is_current(&stored));
        assert!(with_keys(&plain, &[media_key("next", "Next")], None).starts_with("inkslate 4\n"));
    }

    #[test]
    fn longest_media_page_fits() {
        let long = "\u{1f3b5}".repeat(100);
        let media = MediaPayload {
            title: long.clone(),
            artist: long.clone(),
            album: long.clone(),
            source: long,
            artwork_base64: None,
            artwork_path: None,
            progress_sec: None,
            duration_sec: None,
            is_playing: Some(true),
            keys: Vec::new(),
        };
        let label = "\u{1f3b5}".repeat(ActionLabel::MAX_CHARS);
        let key = Key {
            state: Some(KeyState::new("QUEUED12").unwrap()),
            ..media_key(&"n".repeat(24), &label)
        };
        let mark = PageMark {
            id: "0".repeat(16),
            count: u64::MAX,
        };
        let stored =
            Description::now_playing(&media, Some(&cover()), Orientation::LandscapeCw).to_text();
        let served = with_keys(&stored, &[key.clone(), key.clone(), key], Some(&mark));
        assert!(served.len() + DECK_SERVED_BYTES <= MAX_DESCRIPTION_BYTES);
    }

    #[test]
    fn line_breaks_become_spaces() {
        let text = text_of(&feed_layout(1, "one\ntwo\r\n  three"));
        assert!(text.contains(" text body one two three\n"));
    }

    #[test]
    fn empty_text_left_out() {
        let text = text_of(&feed_layout(1, " \n "));
        assert!(!text.contains("text body"));
    }

    #[test]
    fn long_text_cut() {
        let text = text_of(&feed_layout(1, &"é".repeat(400)));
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
        let text = text_of(&layout);
        assert!(text.len() + SERVED_BYTES <= MAX_DESCRIPTION_BYTES);
        assert!(text.contains("first") && !text.contains("third"));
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
            starts: None,
            ends: None,
        });
        let text = text_of(&layout);
        assert!(text.len() + SERVED_BYTES <= MAX_DESCRIPTION_BYTES);
        assert!(text.contains("text bold long long"));
    }

    #[test]
    fn missing_glyphs_replaced() {
        let text = text_of(&feed_layout(1, "22:00 · 25 min, a·b, more…"));
        assert!(text.contains(" text body 22:00, 25 min, a-b, more...\n"));
        assert!(!text.contains('·') && !text.contains('…'));
    }

    #[test]
    fn nothing_counts_time() {
        let media: MediaPayload =
            serde_json::from_str(r#"{"title":"Night Ferry","progress_sec":30,"duration_sec":120}"#)
                .unwrap();
        let text = text_of(&Layout::Media(media));
        assert!(!text.contains("30") && !text.contains("120"));
    }

    #[test]
    fn items_dropped_from_the_end() {
        let mut layout = feed_layout(2, "Done.");
        assert!(shorten(&mut layout));
        assert!(!text_of(&layout).contains("agent-1"));
        assert!(!shorten(&mut Layout::Focus(focus_payload())));
    }

    fn deck_text(layout: &Layout, name: Option<&str>) -> String {
        Description::deck_page(layout, name, 2, 4).to_text()
    }

    #[test]
    fn deck_page_placed() {
        let media: MediaPayload = serde_json::from_str(r#"{"title":"Night Ferry"}"#).unwrap();
        let command = CommandPayload {
            up_next: None,
            feeds: Vec::new(),
        };
        for (layout, band) in [
            (Layout::Command(command), "COMMAND 2/4"),
            (Layout::Focus(focus_payload()), "FOCUS 2/4"),
            (feed_layout(1, "Done."), "AGENT FEED 2/4"),
            (Layout::Media(media), "PLAYING 2/4"),
        ] {
            let text = deck_text(&layout, None);
            assert_eq!(text.lines().nth(1), Some(format!("band {band}").as_str()));
            let body = |text: &str| text.splitn(3, '\n').nth(2).map(str::to_owned);
            assert_eq!(body(&text), body(&text_of(&layout)));
        }
        let named = deck_text(&feed_layout(1, "Done."), Some("CI"));
        assert!(named.starts_with("inkslate 3\nband CI 2/4\n"));
    }

    #[test]
    fn full_deck_page_fits() {
        for length in 200..260 {
            let page = Description::deck_page(
                &feed_layout(3, &"x".repeat(length)),
                Some("RELEASES"),
                9,
                9,
            );
            assert!(page.to_text().len() + DECK_SERVED_BYTES <= MAX_DESCRIPTION_BYTES);
        }
    }

    #[test]
    fn first_page_placed() {
        assert_eq!(
            first_of_deck("inkslate 3\nband FOCUS\ntext bold Live dock\n", 4),
            "inkslate 3\nband FOCUS 1/4\ntext bold Live dock\n"
        );
        assert_eq!(
            first_of_deck("inkslate 3\nband NOW PLAYING\ntext bold Night Ferry\n", 9),
            "inkslate 3\nband PLAYING 1/9\ntext bold Night Ferry\n"
        );
    }

    #[test]
    fn full_first_page_fits() {
        let room = MAX_DESCRIPTION_BYTES - SERVED_BYTES;
        let mut full = 0;
        for length in 150..260 {
            for letter in ["x", "é", "\u{10348}"] {
                let summary = letter.repeat(length / letter.len());
                let stored = text_of(&feed_layout(3, &summary));
                let first = first_of_deck(&stored, 9);
                assert!(first.len() + DECK_SERVED_BYTES <= MAX_DESCRIPTION_BYTES);
                assert!(first.contains("\nband AGENT FEED 1/9\n"));
                assert_eq!(first.lines().count(), stored.lines().count());
                let cut = first.contains("...\n");
                assert_eq!(cut, stored.len() + 12 > room, "{}", stored.len());
                full += usize::from(cut);
            }
        }
        assert!(full > 0, "no page was near the limit");
    }

    #[test]
    fn first_page_without_long_text() {
        // No text here can give the room, so the last lines go.
        let rows = "text small a\n".repeat(71);
        let stored = format!("inkslate 3\nband FOCUS\n{rows}");
        assert!(stored.len() + SERVED_BYTES <= MAX_DESCRIPTION_BYTES);
        assert!(stored.len() + DECK_SERVED_BYTES + 4 > MAX_DESCRIPTION_BYTES);
        let first = first_of_deck(&stored, 9);
        assert!(first.len() + DECK_SERVED_BYTES <= MAX_DESCRIPTION_BYTES);
    }
}

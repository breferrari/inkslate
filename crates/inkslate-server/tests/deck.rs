//! Decks: setting, reading, and clearing one, what it leaves alone, and what
//! a reader is served with one and without.

mod common;

use std::fs;
use std::ops::Deref;

use common::{Host as Dock, PNG_BASE64, bytes, text};

use axum::body::Body;
use axum::http::{Method, Request, Response, StatusCode};
use hmac::{Hmac, Mac};
use inkslate_core::{ActionSecret, DeviceId, DeviceRegistry, NewApproval, ProfileRegistry, hex};
use inkslate_render::{Layout, MAX_DESCRIPTION_BYTES, Output};
use inkslate_server::{DeckRequest, Error, ImageRequest, MAX_DECK_PAGES, PlaylistRequest};
use serde_json::{Value, json};
use sha2::Sha256;
use tower::ServiceExt;

const SCREEN: &str = "/d/desk/screen";
const DECK: &str = "/d/desk/screen?deck";

struct Host(Dock);

impl Deref for Host {
    type Target = Dock;

    fn deref(&self) -> &Dock {
        &self.0
    }
}

impl Host {
    fn new() -> Self {
        Self(Dock::desk())
    }

    /// Turns the reader's actions on, so its pages are tagged.
    fn enable_actions(&self) -> ActionSecret {
        let file = self.data.devices_file();
        let profiles = ProfileRegistry::builtin().unwrap();
        let mut devices = DeviceRegistry::load(&file, &profiles).unwrap();
        let secret = devices.enable_actions(&desk()).unwrap().clone();
        devices.save(&file).unwrap();
        secret
    }

    fn set(&self, pages: Value) -> Result<inkslate_server::Deck, Error> {
        self.dock.set_deck(None, request(pages))
    }

    fn set_layout(&self, layout: Value) {
        let layout: Layout = serde_json::from_value(layout).unwrap();
        self.dock
            .set_layout(None, layout, Output::default())
            .unwrap();
    }

    fn slot(&self, name: &str) -> std::path::PathBuf {
        self.data.root().join("frames/desk").join(name)
    }

    fn stored(&self) -> String {
        fs::read_to_string(self.slot("screen.txt")).unwrap()
    }

    async fn send(&self, method: Method, uri: &str, token: Option<&str>) -> Response<Body> {
        let mut builder = Request::builder().method(method).uri(uri);
        if let Some(token) = token {
            builder = builder.header("authorization", format!("Bearer {token}"));
        }
        let request = builder.body(Body::empty()).unwrap();
        self.pull_router(1000).oneshot(request).await.unwrap()
    }

    async fn get(&self, uri: &str) -> Response<Body> {
        self.send(Method::GET, uri, Some(&self.tokens[0])).await
    }

    async fn screen(&self) -> String {
        text(self.get(SCREEN).await).await
    }

    /// The deck as a reader takes it apart: 1,024 bytes a page.
    async fn pages(&self) -> Vec<String> {
        let response = self.get(DECK).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = bytes(response).await;
        assert_eq!(body.len() % MAX_DESCRIPTION_BYTES, 0);
        body.chunks(MAX_DESCRIPTION_BYTES)
            .map(|page| {
                let page = std::str::from_utf8(page).unwrap();
                format!("{}\n", page.trim_end_matches('\n'))
            })
            .collect()
    }
}

fn desk() -> DeviceId {
    DeviceId::new("desk").unwrap()
}

fn request(pages: Value) -> DeckRequest {
    serde_json::from_value(json!({ "pages": pages })).unwrap()
}

fn focus() -> Value {
    json!({ "layout": "focus", "payload": { "session": "Deep work", "target": "Write tests" } })
}

fn feed(name: &str, summary: &str) -> Value {
    let item = json!({ "sender": "ci-runner", "timestamp": "14:10", "summary": summary });
    json!({ "name": name, "layout": "agent_feed", "payload": { "items": [item] } })
}

fn two_pages() -> Value {
    json!([feed("CI", "Build 412 is out."), focus()])
}

fn question() -> NewApproval {
    NewApproval {
        asker: "deploy-bot".into(),
        question: "Ship build 412?".into(),
        context: String::new(),
        facts: Vec::new(),
        changes: Vec::new(),
        limit_secs: None,
    }
}

/// The time on a page's `now` line.
fn now(page: &str) -> &str {
    page.lines()
        .find_map(|line| line.strip_prefix("now "))
        .unwrap()
}

/// Whether `time` reads `Dec 21, 13:42`.
fn dated(time: &str) -> bool {
    let shape: String = time
        .chars()
        .map(|c| match c {
            '0'..='9' => '0',
            'A'..='Z' => 'A',
            'a'..='z' => 'a',
            other => other,
        })
        .collect();
    shape == "Aaa 00, 00:00"
}

fn verifies(secret: &ActionSecret, page: &str) -> bool {
    let (signed, last) = page.split_at(page.len() - 69);
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.expose().as_bytes()).unwrap();
    mac.update(signed.as_bytes());
    last == format!("tag {}\n", hex(&mac.finalize().into_bytes()))
}

#[test]
fn deck_set_and_read() {
    let host = Host::new();
    assert!(host.dock.deck(None).unwrap().is_none());
    let deck = host.set(two_pages()).unwrap();
    assert_eq!(deck.device_id, desk());
    assert_eq!(host.dock.deck(None).unwrap(), Some(deck.clone()));
    let shown = serde_json::to_value(&deck).unwrap();
    assert_eq!(shown["pages"][0]["name"], "CI");
    assert_eq!(shown["pages"][0]["layout"], "agent_feed");
    assert!(shown["pages"][1].get("name").is_none());
    // What is read can be set again.
    let again = request(shown["pages"].clone());
    let again = host.dock.set_deck(None, again).unwrap();
    assert_eq!(again.pages, deck.pages);
}

#[test]
fn deck_cleared() {
    let host = Host::new();
    assert!(!host.dock.clear_deck(None).unwrap());
    host.set(two_pages()).unwrap();
    assert!(host.dock.clear_deck(None).unwrap());
    assert!(host.dock.deck(None).unwrap().is_none());
    assert!(!host.slot("deck.json").exists());
}

#[test]
fn bad_deck_changes_nothing() {
    let host = Host::new();
    host.set(two_pages()).unwrap();
    let before = fs::read(host.slot("deck.json")).unwrap();
    let item = json!({ "sender": "a", "timestamp": "14:10", "summary": "b" });
    let crowded = json!({ "layout": "agent_feed", "payload": { "items": vec![item; 40] } });
    let lost = json!({ "layout": "media", "payload": { "title": "a", "artwork_path": "no.png" } });
    for pages in [
        json!([]),
        json!(vec![focus(); MAX_DECK_PAGES + 1]),
        json!([focus(), crowded]),
        json!([focus(), lost]),
    ] {
        let refused = host.set(pages.clone());
        assert!(matches!(refused, Err(Error::Deck(_))), "{pages}");
    }
    let message = host.set(json!([focus(), crowded])).unwrap_err().to_string();
    assert!(
        message.starts_with("deck: page 2 of the list: "),
        "{message}"
    );
    assert_eq!(fs::read(host.slot("deck.json")).unwrap(), before);
    host.set(json!(vec![focus(); MAX_DECK_PAGES])).unwrap();
}

#[test]
fn bad_pages_unread() {
    let payload = json!({ "session": "a", "target": "b" });
    let image = json!({ "layout": "image", "file_path": "art.png" });
    let typo = json!({ "nmae": "CI", "layout": "focus", "payload": payload });
    let loose = json!({ "layout": "focus", "payload": { "session": "a" } });
    for page in [image, typo, loose, json!("focus")] {
        let read = serde_json::from_value::<DeckRequest>(json!({ "pages": [page] }));
        assert!(read.is_err(), "{page}");
    }
    let extra = json!({ "pages": [focus()], "interval_seconds": 60 });
    assert!(serde_json::from_value::<DeckRequest>(extra).is_err());
}

#[test]
fn page_names_checked() {
    let named = |name: &str| {
        let mut page = focus();
        page["name"] = name.into();
        serde_json::from_value::<DeckRequest>(json!({ "pages": [page] }))
    };
    for (given, kept) in [("Today", "TODAY"), (" ci ", "CI"), ("a/b c-9!", "A/B C-9!")] {
        let deck = named(given).unwrap();
        assert_eq!(deck.pages[0].name.as_ref().unwrap().as_str(), kept);
    }
    for name in ["", "  ", "RELEASES9", "a\nb", "a·b", "more…", "ßßßßß"] {
        assert!(named(name).is_err(), "{name:?}");
    }
}

#[test]
fn deck_leaves_the_rest_alone() {
    let host = Host::new();
    host.enable_actions();
    let playlist: PlaylistRequest = serde_json::from_value(json!({
        "interval_seconds": 600,
        "entries": [focus(), { "layout": "image", "file_path": "art.png" }]
    }))
    .unwrap();
    host.dock.set_playlist(None, &playlist).unwrap();
    host.dock.ask(None, question()).unwrap();
    let files = || {
        [
            "frame.bmp",
            "screen.txt",
            "playlist.json",
            "approval.json",
            "waiting.bmp",
        ]
        .map(|name| fs::read(host.slot(name)).unwrap())
    };
    let before = files();
    host.set(two_pages()).unwrap();
    assert_eq!(files(), before);
    host.dock.clear_deck(None).unwrap();
    assert_eq!(files(), before);
}

#[test]
fn content_leaves_the_deck_alone() {
    let host = Host::new();
    host.set(two_pages()).unwrap();
    let before = fs::read(host.slot("deck.json")).unwrap();
    host.set_layout(focus());
    let image: ImageRequest = serde_json::from_str(r#"{ "file_path": "art.png" }"#).unwrap();
    host.dock.set_image(None, &image).unwrap();
    assert_eq!(fs::read(host.slot("deck.json")).unwrap(), before);
}

#[test]
fn cover_checked_and_not_kept() {
    let host = Host::new();
    let media = json!({ "layout": "media", "payload": { "title": "Night Ferry", "artwork_base64": PNG_BASE64 } });
    host.set(json!([media])).unwrap();
    let kept = fs::read_to_string(host.slot("deck.json")).unwrap();
    assert!(kept.contains("Night Ferry") && !kept.contains(PNG_BASE64));
}

#[test]
fn deck_goes_with_its_reader() {
    let host = Host::new();
    host.set(two_pages()).unwrap();
    host.data.remove_frame_slot(&desk()).unwrap();
    assert!(host.dock.deck(None).unwrap().is_none());
}

#[tokio::test]
async fn deck_served_by_the_page() {
    let host = Host::new();
    let secret = host.enable_actions();
    host.set(two_pages()).unwrap();
    let response = host.get(DECK).await;
    assert_eq!(
        response.headers()["content-type"],
        "text/plain; charset=utf-8"
    );
    assert_eq!(response.headers()["cache-control"], "no-store");
    assert_eq!(bytes(response).await.len(), 2 * MAX_DESCRIPTION_BYTES);
    let pages = host.pages().await;
    assert!(pages[0].starts_with("inkslate 3\nband CI 2/3\ncard LATEST\n"));
    assert!(pages[1].starts_with("inkslate 3\nband FOCUS 3/3\ntext small Deep work\n"));
    for page in &pages {
        assert!(dated(now(page)), "{page}");
        assert!(verifies(&secret, page));
        for word in ["\npage ", "\ncount ", "button"] {
            assert!(!page.contains(word));
        }
    }
}

#[tokio::test]
async fn deck_without_a_secret_untagged() {
    let host = Host::new();
    host.set(two_pages()).unwrap();
    for page in host.pages().await {
        assert!(!page.contains("\ntag "));
        assert!(page.lines().last().unwrap().starts_with("now "));
    }
}

#[tokio::test]
async fn deck_page_keeps_its_time() {
    let host = Host::new();
    host.set(json!([focus()])).unwrap();
    let mut state: Value =
        serde_json::from_slice(&fs::read(host.slot("deck.json")).unwrap()).unwrap();
    // The middle of a month, so that no timezone moves it to another.
    state["set_at"] = 1_792_000_000_u64.into();
    fs::write(host.slot("deck.json"), state.to_string()).unwrap();
    assert!(now(&host.pages().await[0]).starts_with("Oct 1"));
}

#[tokio::test]
async fn full_pages_fit() {
    let host = Host::new();
    host.enable_actions();
    let long = "long ".repeat(200);
    let item = json!({ "sender": "release-watch", "timestamp": "14:10", "summary": long });
    let page = json!({ "name": "RELEASES", "layout": "agent_feed", "payload": { "items": vec![item; 3] } });
    host.set(json!(vec![page.clone(); MAX_DECK_PAGES])).unwrap();
    let pages = host.pages().await;
    assert_eq!(pages.len(), MAX_DECK_PAGES);
    for page in pages {
        assert!(page.len() <= MAX_DESCRIPTION_BYTES);
        assert!(page.lines().last().unwrap().starts_with("tag "));
    }
    let mut layout = page;
    layout.as_object_mut().unwrap().remove("name");
    host.set_layout(layout);
    let first = host.screen().await;
    assert!(first.len() <= MAX_DESCRIPTION_BYTES);
    assert!(first.contains("\nband AGENT FEED 1/9\n"));
}

#[tokio::test]
async fn no_deck_says_none() {
    let host = Host::new();
    host.set_layout(focus());
    assert_eq!(bytes(host.get(DECK).await).await, b"none\n");
    host.set(two_pages()).unwrap();
    host.dock.clear_deck(None).unwrap();
    assert_eq!(bytes(host.get(DECK).await).await, b"none\n");
}

#[tokio::test]
async fn deck_needs_the_token() {
    let host = Host::new();
    host.set(two_pages()).unwrap();
    let other = "a".repeat(43);
    for (uri, token) in [
        (DECK, None),
        (DECK, Some(other.as_str())),
        ("/d/attic/screen?deck", Some(host.tokens[0].as_str())),
    ] {
        let response = host.send(Method::GET, uri, token).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert!(bytes(response).await.is_empty());
    }
}

#[tokio::test]
async fn only_get_and_head() {
    let host = Host::new();
    host.set(two_pages()).unwrap();
    let token = Some(host.tokens[0].as_str());
    let head = host.send(Method::HEAD, DECK, token).await;
    assert_eq!(head.status(), StatusCode::OK);
    assert!(bytes(head).await.is_empty());
    for method in [Method::POST, Method::PUT, Method::DELETE] {
        let response = host.send(method, DECK, token).await;
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    }
}

#[tokio::test]
async fn other_queries_get_the_screen() {
    let host = Host::new();
    host.set_layout(focus());
    host.set(two_pages()).unwrap();
    for query in ["", "deck=1", "decks", "x&deck"] {
        let served = text(host.get(&format!("{SCREEN}?{query}")).await).await;
        assert!(served.contains("\nband FOCUS 1/3\n"), "{query:?}");
    }
}

#[tokio::test]
async fn first_page_has_place_and_date() {
    let host = Host::new();
    let secret = host.enable_actions();
    host.set_layout(json!({ "layout": "media", "payload": { "title": "Night Ferry" } }));
    host.set(two_pages()).unwrap();
    let served = host.screen().await;
    assert!(served.starts_with("inkslate 3\nband PLAYING 1/3\ntext bold Night Ferry\n"));
    assert!(dated(now(&served)));
    assert!(verifies(&secret, &served));
    assert!(
        host.stored().contains("\nband NOW PLAYING\n"),
        "it is stored as before"
    );
}

#[tokio::test]
async fn approval_has_no_place() {
    let host = Host::new();
    host.enable_actions();
    host.set_layout(focus());
    host.set(two_pages()).unwrap();
    host.dock.ask(None, question()).unwrap();
    let served = host.screen().await;
    assert!(served.starts_with("inkslate 3\nband APPROVAL\npage "));
    assert_eq!(now(&served).len(), 5);
    assert_eq!(host.pages().await.len(), 2, "the deck is still served");
}

#[tokio::test]
async fn same_bytes_without_a_deck() {
    let host = Host::new();
    host.set_layout(json!({ "layout": "media", "payload": { "title": "Night Ferry" } }));
    let plain = |served: &str| {
        let time = now(served);
        assert_eq!(time.len(), 5);
        format!("{}now {time}\n", host.stored())
    };
    let set_and_clear = || {
        host.set(two_pages()).unwrap();
        host.dock.clear_deck(None).unwrap();
    };
    let before = host.screen().await;
    assert_eq!(before, plain(&before));
    set_and_clear();
    let after = host.screen().await;
    assert_eq!(after, plain(&after));

    let secret = host.enable_actions();
    for _ in 0..2 {
        let served = host.screen().await;
        assert!(verifies(&secret, &served));
        assert_eq!(served[..served.len() - 69], plain(&served));
        set_and_clear();
    }
}

#[tokio::test]
async fn damaged_deck_set_aside() {
    let host = Host::new();
    host.set_layout(focus());
    fs::write(host.slot("deck.json"), "{").unwrap();
    assert!(host.screen().await.contains("\nband FOCUS\n"));
    assert_eq!(bytes(host.get(DECK).await).await, b"none\n");
    assert!(host.dock.deck(None).is_err());
    let status = host.dock.status(None).unwrap();
    assert_eq!((status.deck_pages, status.problems.len()), (None, 1));
    host.set(two_pages()).unwrap();
    assert_eq!(host.pages().await.len(), 2);
    fs::write(host.slot("deck.json"), "{").unwrap();
    assert!(host.dock.clear_deck(None).unwrap());
}

#[tokio::test]
async fn deck_pull_not_recorded() {
    let host = Host::new();
    host.set_layout(focus());
    host.set(two_pages()).unwrap();
    host.get(DECK).await;
    let status = host.dock.status(None).unwrap();
    assert!(status.last_screen_pull.is_none());
    assert_eq!(status.deck_pages, Some(2));
}

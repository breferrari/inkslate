//! The Now Playing page in the reader's app: its keys and its cover.

mod common;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use common::signed::{FRAME, Host, desk, mark_in};
use common::{bytes, text};

use axum::http::StatusCode;
use inkslate_core::{
    Action, ActionLabel, ActionName, ActionRegistry, DeviceRegistry, NewApproval, ProfileRegistry,
    Taps,
};
use inkslate_render::{Layout, Output, encode_1bit};
use inkslate_server::{DeckRequest, EntryRequest, Error, MacropadChange, PlaylistRequest};
use serde_json::{Value, json};

const COVER: &str = "/d/desk/frame.bmp?cover";

fn name(text: &str) -> ActionName {
    ActionName::new(text).unwrap()
}

/// A track, with `more` in its payload.
fn track(title: &str, more: Value) -> Layout {
    let mut payload = json!({ "title": title, "artist": "Harbor Line" });
    payload
        .as_object_mut()
        .unwrap()
        .extend(more.as_object().unwrap().clone());
    Layout::Media(serde_json::from_value(payload).unwrap())
}

/// Artwork that is ink left of `ink` and paper right of it, as base64.
fn artwork(ink: u32) -> String {
    let pixels: Vec<u8> = (0..1024).map(|at| u8::from(at % 32 >= ink)).collect();
    STANDARD.encode(encode_1bit(32, 32, &pixels).unwrap())
}

impl Host {
    /// A host whose operator has added `prev` and `next`, without commands.
    fn with_player() -> Self {
        let host = Self::new();
        host.add(&["prev", "next"]);
        host
    }

    fn add(&self, names: &[&str]) {
        let file = self.data.actions_file();
        let mut registry = ActionRegistry::load(&file).unwrap();
        for text in names {
            let action = Action {
                name: name(text),
                label: ActionLabel::new(text).unwrap(),
                taps: Taps::One,
                command: None,
            };
            registry.add(action).unwrap();
        }
        registry.save(&file).unwrap();
    }

    fn remove(&self, text: &str) {
        let file = self.data.actions_file();
        let mut registry = ActionRegistry::load(&file).unwrap();
        registry.remove(&name(text)).unwrap();
        registry.save(&file).unwrap();
        self.dock.forget_action(&name(text)).unwrap();
    }

    fn set(&self, layout: Layout) -> Result<(), Error> {
        self.dock
            .set_layout(None, layout, Output::default())
            .map(drop)
    }

    fn pressed(&self, text: &str) -> bool {
        let actions = self.dock.actions().unwrap();
        let action = actions.iter().find(|action| action.name == name(text));
        action.unwrap().last_press.is_some()
    }

    /// The identity in the `picture` line of the page.
    async fn picture(&self) -> String {
        let page = self.screen().await;
        let line = page
            .lines()
            .find_map(|line| line.trim_start().strip_prefix("picture "));
        let id = line.and_then(|line| line.split(' ').nth(1));
        id.unwrap_or_else(|| panic!("no picture in {page:?}"))
            .to_owned()
    }
}

#[tokio::test]
async fn keys_shown_and_pressed() {
    let host = Host::with_player();
    host.set(track("Night Ferry", json!({ "keys": ["prev", "next"] })))
        .unwrap();
    let page = host.screen().await;
    assert!(host.tagged(&page) && page.starts_with("inkslate 4\nband NOW PLAYING\npage "));
    assert!(
        page.contains("\nspacer\nh 12\n key line prev 1 - prev\n key line next 1 - next\nnow ")
    );
    assert!(!page.contains("\nkeys "));

    let (id, count) = mark_in(&page);
    let answer = host.send(host.press(&id, "next", count + 1)).await;
    assert_eq!(answer.status(), StatusCode::OK);
    assert_eq!(mark_in(&text(answer).await), (id.clone(), count + 1));
    assert!(host.pressed("next") && !host.pressed("prev"));

    let other = host.send(host.press(&id, "lamp", count + 2)).await;
    assert_eq!(other.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn new_track_is_a_new_page() {
    let host = Host::with_player();
    let keys = json!({ "keys": ["next"] });
    host.set(track("Night Ferry", keys.clone())).unwrap();
    let (first, count) = host.mark().await;
    host.set(track("Night Ferry", keys.clone())).unwrap();
    assert_eq!(host.mark().await.0, first);

    host.set(track("Glass Weather", keys)).unwrap();
    let late = host.send(host.press(&first, "next", count + 1)).await;
    assert_eq!(late.status(), StatusCode::CONFLICT);
    assert!(text(late).await.contains("Glass Weather"));
    assert!(!host.pressed("next"));
}

#[tokio::test]
async fn bad_keys_change_nothing() {
    let host = Host::with_player();
    host.set(track("Night Ferry", json!({ "keys": ["next"] })))
        .unwrap();
    let before = host.screen().await;
    for keys in [
        json!(["lamp"]),
        json!(["next", "next"]),
        json!(["next", "prev", "a", "b"]),
    ] {
        let layout = track("Glass Weather", json!({ "keys": keys }));
        assert!(host.set(layout.clone()).is_err());
        let entries = vec![EntryRequest::Layout(layout)];
        let playlist = PlaylistRequest {
            interval_seconds: 60,
            entries,
        };
        assert!(host.dock.set_playlist(None, &playlist).is_err());
    }
    assert_eq!(host.screen().await, before);

    let off = Host::without_actions();
    off.add(&["next"]);
    let refused = off
        .set(track("Night Ferry", json!({ "keys": ["next"] })))
        .unwrap_err();
    assert!(
        refused
            .to_string()
            .contains("inkslate device actions enable desk")
    );
}

#[tokio::test]
async fn keys_dead_when_actions_go_off() {
    let host = Host::with_player();
    host.set(track("Night Ferry", json!({ "keys": ["next"] })))
        .unwrap();
    let profiles = ProfileRegistry::builtin().unwrap();
    let file = host.data.devices_file();
    let mut devices = DeviceRegistry::load(&file, &profiles).unwrap();
    devices.disable_actions(&desk()).unwrap();
    devices.save(&file).unwrap();
    let page = host.screen().await;
    assert!(page.contains(" key line next ") && !page.contains("\npage "));
}

#[tokio::test]
async fn removed_action_loses_its_key() {
    let host = Host::with_player();
    let layout = track("Night Ferry", json!({ "keys": ["prev", "next"] }));
    let playlist = PlaylistRequest {
        interval_seconds: 60,
        entries: vec![EntryRequest::Layout(layout)],
    };
    host.dock.set_playlist(None, &playlist).unwrap();
    host.remove("prev");
    host.add(&["prev"]);
    for _ in 0..2 {
        let page = host.screen().await;
        assert!(page.contains(" key line next ") && !page.contains(" prev "));
        host.dock.advance_playlist(None).unwrap();
    }
    host.remove("next");
    assert!(host.screen().await.starts_with("inkslate 3\n"));
}

#[tokio::test]
async fn cover_follows_the_track() {
    let host = Host::with_player();
    let with_art = |title: &str, ink, playing| {
        let more =
            json!({ "artwork_base64": artwork(ink), "is_playing": playing, "keys": ["next"] });
        track(title, more)
    };
    host.set(with_art("Night Ferry", 8, true)).unwrap();
    assert!(host.screen().await.starts_with("inkslate 5\n"));
    let first = host.picture().await;
    let answer = host.get(COVER).await;
    assert_eq!(answer.status(), StatusCode::OK);
    assert_eq!(answer.headers()["content-type"], "image/bmp");
    let bmp = bytes(answer).await;
    assert_eq!(&bmp[6..10], first.as_bytes());
    assert_ne!(bmp, bytes(host.get(FRAME).await).await);

    host.set(with_art("Night Ferry", 8, false)).unwrap();
    assert_eq!(host.picture().await, first);
    host.set(with_art("Glass Weather", 24, true)).unwrap();
    assert_ne!(host.picture().await, first);

    host.set(track("No Art", json!({}))).unwrap();
    assert!(host.screen().await.starts_with("inkslate 3\n"));
    assert_eq!(host.get(COVER).await.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn cover_needs_the_token() {
    let mut host = Host::with_player();
    host.set(track(
        "Night Ferry",
        json!({ "artwork_base64": artwork(8) }),
    ))
    .unwrap();
    host.base.tokens[0] = "wrong".into();
    assert_eq!(host.get(COVER).await.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn others_come_first() {
    let host = Host::with_player();
    host.set(track("Night Ferry", json!({ "keys": ["next"] })))
        .unwrap();
    let (id, count) = host.mark().await;
    let keys = MacropadChange {
        keys: Some(vec![name("prev")]),
        ..MacropadChange::default()
    };
    host.dock.change_macropad(None, &keys).unwrap();
    assert!(host.screen().await.contains("band MACROPAD\n"));
    let hidden = host.send(host.press(&id, "next", count + 1)).await;
    assert_eq!(hidden.status(), StatusCode::CONFLICT);
    host.dock.clear_macropad(None).unwrap();
    assert_eq!(host.mark().await, (id.clone(), count));

    let ask = NewApproval {
        asker: "ci".into(),
        question: "Ship it?".into(),
        ..NewApproval::default()
    };
    host.dock.ask(None, ask).unwrap();
    assert!(host.screen().await.contains("band APPROVAL\n"));
    let hidden = host.send(host.press(&id, "next", count + 1)).await;
    assert_eq!(hidden.status(), StatusCode::CONFLICT);
    host.dock.withdraw(None, None).unwrap();
    assert!(!host.pressed("next"));
}

#[tokio::test]
async fn deck_page_is_text() {
    let host = Host::with_player();
    let media = track(
        "Night Ferry",
        json!({ "artwork_base64": artwork(8), "keys": ["next"] }),
    );
    host.set(media.clone()).unwrap();
    let Layout::Media(payload) = &media else {
        unreachable!()
    };
    let pages = json!({ "pages": [{ "layout": "media", "payload": payload }] });
    let request: DeckRequest = serde_json::from_value(pages).unwrap();
    host.dock.set_deck(None, request).unwrap();
    let deck = text(host.get("/d/desk/screen?deck").await).await;
    assert!(deck.contains("Night Ferry") && !deck.contains("key ") && !deck.contains("picture"));
    let first = host.screen().await;
    assert!(first.contains("band PLAYING 1/2\n") && first.contains(" key line next "));
}

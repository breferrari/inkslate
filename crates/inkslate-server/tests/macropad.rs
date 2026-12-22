//! The macropad: setting, reading, and clearing one, what replaces it, and
//! what a reader is served with it.

mod common;

use std::collections::BTreeMap;

use common::signed::{FRAME, Host, desk};
use common::{bytes, text};

use axum::http::StatusCode;
use inkslate_core::{
    Action, ActionLabel, ActionName, ActionRegistry, DeviceRegistry, KeyState, NewApproval,
    Orientation, Taps,
};
use inkslate_render::{Layout, Output};
use inkslate_server::{DeckRequest, Error, ImageRequest, MacropadChange, PlaylistRequest};
use serde_json::{Value, json};

impl Host {
    /// A host with these actions, none of which runs anything.
    fn with_actions(names: &[&str]) -> Self {
        let host = Self::new();
        for text in names {
            host.add(text);
        }
        host
    }

    fn change_registry(&self, change: impl FnOnce(&mut ActionRegistry)) {
        let mut registry = ActionRegistry::load(&self.data.actions_file()).unwrap();
        change(&mut registry);
        registry.save(&self.data.actions_file()).unwrap();
    }

    fn add(&self, text: &str) {
        self.change_registry(|registry| {
            let action = Action {
                name: name(text),
                label: ActionLabel::new(&text.to_uppercase()).unwrap(),
                taps: Taps::Two,
                command: None,
            };
            registry.add(action).unwrap();
        });
    }

    fn remove(&self, text: &str) {
        self.change_registry(|registry| registry.remove(&name(text)).unwrap());
    }

    fn set(&self, keys: &[&str]) -> Result<Vec<String>, Error> {
        let change = MacropadChange {
            keys: Some(keys.iter().map(|key| name(key)).collect()),
            ..MacropadChange::default()
        };
        let macropad = self.dock.change_macropad(None, &change)?;
        Ok(macropad.keys.into_iter().map(String::from).collect())
    }

    fn set_layout(&self) {
        let layout: Layout = serde_json::from_value(focus()).unwrap();
        self.dock
            .set_layout(None, layout, Output::default())
            .unwrap();
    }

    fn change_devices(&self, change: impl FnOnce(&mut DeviceRegistry)) {
        let mut devices = self.dock.devices().unwrap();
        change(&mut devices);
        devices.save(&self.data.devices_file()).unwrap();
    }

    /// The names of the served keys, in order.
    async fn served_keys(&self) -> Vec<String> {
        let screen = self.screen().await;
        screen
            .lines()
            .filter_map(|line| line.strip_prefix(" key "))
            .map(|key| key.split(' ').nth(1).unwrap().to_owned())
            .collect()
    }
}

fn name(text: &str) -> ActionName {
    ActionName::new(text).unwrap()
}

fn focus() -> Value {
    json!({ "layout": "focus", "payload": { "session": "Deep work", "target": "Write tests" } })
}

fn playlist() -> PlaylistRequest {
    serde_json::from_value(json!({ "interval_seconds": 60, "entries": [focus(), focus()] }))
        .unwrap()
}

#[tokio::test]
async fn served_as_first_page() {
    let host = Host::with_actions(&["lamp", "ci", "note"]);
    host.set_layout();
    let sleep = bytes(host.get(FRAME).await).await;
    assert_eq!(host.set(&["ci", "lamp", "note"]).unwrap().len(), 3);
    host.dock
        .set_action_state(&name("lamp"), Some(KeyState::new("on").unwrap()))
        .unwrap();

    let screen = host.screen().await;
    let (page, count) = host.mark().await;
    assert_eq!((page.len(), count), (16, 0));
    let keys = "h 12\n key line ci 2 - CI\n key fill lamp 2 ON LAMP\nh 12\n key line note 2 - NOTE\n spacer\nnow ";
    let whole = format!("inkslate 4\nband MACROPAD\npage {page}\ncount 0\n{keys}");
    assert!(screen.starts_with(&whole), "{screen}");
    assert!(host.tagged(&screen));
    assert_eq!(bytes(host.get(FRAME).await).await, sleep);

    assert!(host.dock.clear_macropad(None).unwrap());
    assert!(!host.dock.clear_macropad(None).unwrap());
    assert!(host.screen().await.starts_with("inkslate 3\nband FOCUS\n"));
}

#[tokio::test]
async fn landscape_rows_of_three() {
    let host = Host::with_actions(&["a", "b", "c", "d"]);
    let file = host.data.devices_file();
    let text = std::fs::read_to_string(&file).unwrap();
    let turned = text.replace("\"portrait\"", "\"landscape-cw\"");
    std::fs::write(&file, turned).unwrap();
    let devices = host.dock.devices().unwrap();
    assert_eq!(
        devices.primary().unwrap().orientation,
        Orientation::LandscapeCw
    );
    host.set(&["a", "b", "c", "d"]).unwrap();
    let screen = host.screen().await;
    assert!(screen.contains("h 12\n key line d 2 - D\n spacer\n spacer\nnow "));
}

#[tokio::test]
async fn bad_sets_change_nothing() {
    let host = Host::with_actions(&["a", "b", "c", "d", "e", "f", "g"]);
    host.set(&["a", "b"]).unwrap();
    let before = host.mark().await;
    for keys in [
        &["a", "nope"][..],
        &["a", "a"],
        &["a", "b", "c", "d", "e", "f", "g"],
    ] {
        assert!(host.set(keys).is_err(), "{keys:?}");
    }
    let mixed = MacropadChange {
        keys: Some(vec![name("c")]),
        states: BTreeMap::from([
            (name("a"), Some(KeyState::new("pass").unwrap())),
            (name("nope"), None),
        ]),
    };
    assert!(host.dock.change_macropad(None, &mixed).is_err());
    assert_eq!(host.mark().await, before);
    assert_eq!(host.served_keys().await, ["a", "b"]);
    assert_eq!(host.dock.actions().unwrap()[0].state, None);

    assert_eq!(host.set(&["a", "b", "c", "d", "e", "f"]).unwrap().len(), 6);
    assert_ne!(host.mark().await.0, before.0);
}

#[tokio::test]
async fn state_keeps_the_page() {
    let host = Host::with_actions(&["ci"]);
    host.set(&["ci"]).unwrap();
    let before = host.mark().await;
    let change = MacropadChange {
        keys: None,
        states: BTreeMap::from([(name("ci"), Some(KeyState::new("pass").unwrap()))]),
    };
    let macropad = host.dock.change_macropad(None, &change).unwrap();
    assert_eq!(macropad.actions[0].state.as_ref().unwrap().as_str(), "PASS");
    assert!(host.screen().await.contains("key line ci 2 PASS CI\n"));
    assert_eq!(host.mark().await, before);
}

#[tokio::test]
async fn needs_actions_on() {
    let host = Host::without_actions();
    host.add("lamp");
    let refused = host.set(&["lamp"]).unwrap_err().to_string();
    assert!(refused.contains("inkslate device actions enable desk"));

    let host = Host::with_actions(&["lamp"]);
    host.set(&["lamp"]).unwrap();
    host.change_devices(|devices| devices.disable_actions(&desk()).unwrap());
    let screen = host.screen().await;
    assert!(screen.starts_with("inkslate 4\nband MACROPAD\nh 12\n key "));
    assert!(!screen.contains("\ntag "));
}

#[tokio::test]
async fn new_content_replaces_it() {
    let host = Host::with_actions(&["lamp"]);
    let image: ImageRequest = serde_json::from_value(json!({ "file_path": "art.png" })).unwrap();
    let sets: [(&str, &dyn Fn()); 4] = [
        ("layout", &|| host.set_layout()),
        ("image", &|| {
            host.dock.set_image(None, &image).unwrap();
        }),
        ("chart", &|| {
            host.dock.set_chart(None).unwrap();
        }),
        ("playlist", &|| {
            host.dock.set_playlist(None, &playlist()).unwrap();
        }),
    ];
    for (what, set) in sets {
        host.set(&["lamp"]).unwrap();
        set();
        assert!(host.served_keys().await.is_empty(), "{what}");
        assert!(host.dock.macropad(None).unwrap().keys.is_empty(), "{what}");
    }
}

#[tokio::test]
async fn playlist_step_leaves_it() {
    let host = Host::with_actions(&["lamp"]);
    host.dock.set_playlist(None, &playlist()).unwrap();
    host.set(&["lamp"]).unwrap();
    let before = host.mark().await;
    host.dock.advance_playlist(None).unwrap();
    assert_eq!(host.mark().await, before);

    let mut state: Value = host
        .data
        .read_slot_json(&desk(), "playlist.json")
        .unwrap()
        .unwrap();
    state["next_at"] = "2020-01-01T00:00:00Z".into();
    host.data
        .write_slot_json(&desk(), "playlist.json", &state)
        .unwrap();
    assert_eq!(host.dock.tick().unwrap().len(), 1);
    assert_eq!(host.mark().await, before);
}

#[tokio::test]
async fn removed_action_leaves_it() {
    let host = Host::with_actions(&["lamp", "ci"]);
    host.set_layout();
    host.set(&["lamp", "ci"]).unwrap();
    let (first, _) = host.mark().await;
    assert!(host.dock.forget_action(&name("lamp")).is_err());

    host.remove("lamp");
    let (between, _) = host.mark().await;
    assert_ne!(between, first, "the key is gone at once");
    assert_eq!(host.served_keys().await, ["ci"]);
    host.dock.forget_action(&name("lamp")).unwrap();
    assert_ne!(host.mark().await.0, first);

    host.add("lamp");
    assert_eq!(host.served_keys().await, ["ci"], "it does not come back");
    host.remove("ci");
    host.dock.forget_action(&name("ci")).unwrap();
    assert!(host.screen().await.starts_with("inkslate 3\nband FOCUS\n"));
    let stale = host.send(host.press(&first, "lamp", 1)).await;
    assert_eq!(stale.status(), StatusCode::CONFLICT);
}

#[tokio::test]
async fn deck_and_approval_beside_it() {
    let host = Host::with_actions(&["lamp"]);
    host.set(&["lamp"]).unwrap();
    let deck: DeckRequest = serde_json::from_value(json!({ "pages": [focus()] })).unwrap();
    host.dock.set_deck(None, deck).unwrap();
    let screen = host.screen().await;
    assert!(screen.starts_with("inkslate 4\nband MACROPAD 1/2\npage "));
    let time = screen
        .lines()
        .find_map(|line| line.strip_prefix("now "))
        .unwrap();
    assert_eq!(time.len(), "Dec 22, 13:42".len());
    let pages = text(host.get("/d/desk/screen?deck").await).await;
    assert!(pages.starts_with("inkslate 3\nband FOCUS 2/2\n"));

    let approval = NewApproval {
        asker: "deploy-bot".into(),
        question: "Ship build 412?".into(),
        ..NewApproval::default()
    };
    host.dock.ask(None, approval).unwrap();
    assert!(
        host.screen()
            .await
            .starts_with("inkslate 3\nband APPROVAL\n")
    );
    let (page, count) = host.mark().await;
    let answered = host.send(host.press(&page, "approve", count + 1)).await;
    assert_eq!(answered.status(), StatusCode::OK);
    assert_eq!(host.served_keys().await, ["lamp"]);
    assert_eq!(host.mark().await.1, count + 1, "one counter for both");
}

#[tokio::test]
async fn damaged_records_set_aside() {
    let host = Host::with_actions(&["lamp"]);
    host.set_layout();
    host.set(&["lamp"]).unwrap();
    let states = host.data.root().join("action-states.json");
    std::fs::write(&states, "{").unwrap();
    assert_eq!(host.served_keys().await, ["lamp"]);
    std::fs::remove_file(&states).unwrap();

    host.data
        .write_slot_file(&desk(), "macropad.json", b"{")
        .unwrap();
    assert!(host.screen().await.starts_with("inkslate 3\nband FOCUS\n"));
    assert!(host.dock.macropad(None).is_err());
    assert!(host.dock.clear_macropad(None).unwrap());

    host.set(&["lamp"]).unwrap();
    std::fs::write(host.data.actions_file(), "{").unwrap();
    assert!(host.screen().await.starts_with("inkslate 3\nband FOCUS\n"));
}

//! The `inkslate action` and `inkslate macropad` commands, run as the real
//! binary against a temporary data directory.

mod common;

use std::fs;

use common::Sandbox;
use inkslate_core::{ActionName, ActionRegistry, DataDir, Error};

impl Sandbox {
    /// Runs a command and gives whether it worked and everything it printed.
    fn said(&self, args: &[&str]) -> (bool, String) {
        let output = self.run(args);
        let text = [output.stdout, output.stderr].concat();
        (output.status.success(), String::from_utf8(text).unwrap())
    }

    fn ok(&self, args: &[&str]) -> String {
        let (worked, text) = self.said(args);
        assert!(worked, "{args:?} failed: {text}");
        text
    }

    fn fails(&self, args: &[&str]) -> String {
        let (worked, text) = self.said(args);
        assert!(!worked, "{args:?} should fail");
        text
    }

    fn actions_file(&self) -> String {
        fs::read_to_string(self.data.path().join("actions.json")).unwrap()
    }
}

/// A host with a reader whose actions are on, and two actions.
fn with_two_actions() -> Sandbox {
    let sandbox = Sandbox::new();
    sandbox.add("desk", "xteink-x4-pro");
    sandbox.ok(&["device", "actions", "enable", "desk"]);
    let lamp = "action add lamp --label Lamp --one-tap -- lampctl --key hunter2 $HOME";
    sandbox.ok(&lamp.split(' ').collect::<Vec<_>>());
    sandbox.ok(&["action", "add", "note", "--label", "Take Note"]);
    sandbox
}

#[test]
fn commands_kept_as_typed() {
    let sandbox = with_two_actions();
    let file: serde_json::Value = serde_json::from_str(&sandbox.actions_file()).unwrap();
    let lamp = &file["actions"][0];
    let words = serde_json::json!(["lampctl", "--key", "hunter2", "$HOME"]);
    assert_eq!((&lamp["command"], &lamp["taps"]), (&words, &1.into()));
    let note = &file["actions"][1];
    assert!(note["command"].is_null());
    assert_eq!(note["taps"], 2);
}

#[test]
fn list_hides_commands() {
    let sandbox = with_two_actions();
    let listed = sandbox.ok(&["action", "list"]);
    let lines: Vec<&str> = listed.lines().collect();
    assert!(lines[0].starts_with("lamp ") && lines[0].contains("  command"));
    assert!(lines[1].starts_with("note ") && lines[1].contains("no command"));
    let set = sandbox.ok(&["macropad", "set", "lamp"]);
    for text in [listed, set] {
        assert!(!text.contains("hunter2") && !text.contains("lampctl"));
    }
}

#[test]
fn bad_actions_refused() {
    let sandbox = with_two_actions();
    let before = sandbox.actions_file();
    for args in [
        &["action", "add", "lamp", "--label", "Lamp"][..],
        &["action", "add", "Lamp", "--label", "Lamp"],
        &["action", "add", "two", "--label", "Seventeen letters"],
        &["action", "add", "two"],
        &["action", "add", "two", "--label", "Two", "--", ""],
        &["action", "remove", "nope"],
        &["action", "state", "nope", "ON"],
        &["action", "state", "lamp", "RUNNING"],
        &["action", "state", "lamp", "too long a state"],
    ] {
        sandbox.fails(args);
    }
    assert_eq!(sandbox.actions_file(), before);
}

#[test]
fn state_set_and_cleared() {
    let sandbox = with_two_actions();
    sandbox.ok(&["action", "state", "lamp", "on"]);
    assert!(sandbox.ok(&["action", "list"]).contains("  ON "));
    sandbox.ok(&["action", "state", "lamp"]);
    assert!(!sandbox.ok(&["action", "list"]).contains("  ON "));
}

#[test]
fn macropad_set_shown_and_cleared() {
    let sandbox = with_two_actions();
    let none = "No macropad is set.\n";
    assert_eq!(sandbox.ok(&["macropad", "show"]), none);
    sandbox.fails(&["macropad", "set"]);
    sandbox.fails(&["macropad", "set", "lamp", "nope"]);
    let set = sandbox.ok(&["macropad", "set", "note", "lamp", "--device", "desk"]);
    assert!(set.starts_with("Macropad for desk:\nnote "));
    assert_eq!(sandbox.ok(&["macropad", "show"]), set);

    sandbox.ok(&["action", "remove", "note"]);
    let left = sandbox.ok(&["macropad", "show"]);
    assert!(left.contains("lamp ") && !left.contains("note "));
    assert_eq!(sandbox.ok(&["macropad", "clear"]), "Macropad removed.\n");
    assert_eq!(sandbox.ok(&["macropad", "clear"]), none);
}

#[test]
fn running_action_kept() {
    let sandbox = with_two_actions();
    sandbox.ok(&["macropad", "set", "lamp"]);
    let data = DataDir::at(sandbox.data.path());
    let lamp = ActionName::new("lamp").unwrap();
    data.change_action_states(|states| states.start(&lamp, 1))
        .unwrap();
    let before = sandbox.actions_file();
    let refused = sandbox.fails(&["action", "remove", "lamp"]);
    assert!(refused.contains("start inkslate serve once"), "{refused}");
    assert_eq!(sandbox.actions_file(), before);
    assert!(sandbox.ok(&["macropad", "show"]).contains("RUNNING"));

    data.change_action_states(|states| Ok::<_, Error>(states.abandon()))
        .unwrap();
    sandbox.ok(&["action", "remove", "lamp"]);
}

#[test]
fn used_name_starts_clean() {
    let sandbox = with_two_actions();
    sandbox.ok(&["macropad", "set", "lamp", "note"]);
    sandbox.ok(&["action", "state", "lamp", "on"]);
    // What a removal that was cut short leaves.
    let file = sandbox.data.path().join("actions.json");
    let mut actions = ActionRegistry::load(&file).unwrap();
    actions.remove(&ActionName::new("lamp").unwrap()).unwrap();
    actions.save(&file).unwrap();

    sandbox.ok(&["action", "add", "lamp", "--label", "Other", "--", "other"]);
    let keys = sandbox.ok(&["macropad", "show"]);
    assert!(keys.contains("note ") && !keys.contains("lamp "), "{keys}");
    assert!(!sandbox.ok(&["action", "list"]).contains("  ON "));
}

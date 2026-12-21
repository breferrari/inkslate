//! The `inkslate device` commands, run as the real binary against a temporary
//! data directory.

use std::fs;
use std::process::{Command, Output};

use tempfile::TempDir;

struct Sandbox {
    data: TempDir,
}

impl Sandbox {
    fn new() -> Self {
        Self {
            data: tempfile::tempdir().unwrap(),
        }
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_inkslate"))
            .args(args)
            .env("INKSLATE_DATA_DIR", self.data.path())
            .output()
            .unwrap()
    }

    fn ok(&self, args: &[&str]) -> String {
        let output = self.run(args);
        assert!(
            output.status.success(),
            "{args:?} failed: {}",
            stderr(&output)
        );
        String::from_utf8(output.stdout).unwrap()
    }

    fn fails(&self, args: &[&str]) -> String {
        let output = self.run(args);
        assert!(!output.status.success(), "{args:?} should fail");
        stderr(&output)
    }

    fn add(&self, id: &str, profile: &str) -> String {
        token_in(&self.ok(&["device", "add", id, "--profile", profile]))
    }

    fn devices_file(&self) -> String {
        fs::read_to_string(self.data.path().join("devices.json")).unwrap()
    }
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn token_in(stdout: &str) -> String {
    stdout
        .lines()
        .find_map(|line| line.strip_prefix("Pull token: "))
        .expect("a pull token line")
        .to_owned()
}

#[test]
fn add_prints_token() {
    let sandbox = Sandbox::new();
    let stdout = sandbox.ok(&[
        "device",
        "add",
        "desk",
        "--profile",
        "xteink-x4-pro",
        "--panel",
        "uc8279",
    ]);
    assert!(stdout.contains("Registered desk (xteink-x4-pro, panel uc8279, portrait)."));
    assert!(stdout.contains("It is the primary device."));
    assert_eq!(token_in(&stdout).len(), 43);
    assert!(sandbox.devices_file().contains(&token_in(&stdout)));
}

#[test]
fn list_hides_tokens() {
    let sandbox = Sandbox::new();
    let desk = sandbox.add("desk", "xteink-x4-pro");
    let shelf = sandbox.add("shelf", "xteink-x3");

    let stdout = sandbox.ok(&["device", "list"]);
    let lines: Vec<_> = stdout.lines().collect();
    assert_eq!(
        lines[0],
        "ID     PROFILE        PANEL    ORIENTATION  PRIMARY  ACTIONS"
    );
    assert_eq!(lines[1], "desk   xteink-x4-pro  ssd1677  portrait     yes");
    assert_eq!(lines[2], "shelf  xteink-x3      unknown  portrait");
    assert!(!stdout.contains(&desk));
    assert!(!stdout.contains(&shelf));
}

#[test]
fn empty_list() {
    let stdout = Sandbox::new().ok(&["device", "list"]);
    assert!(stdout.starts_with("No devices registered."));
}

#[test]
fn add_options() {
    let sandbox = Sandbox::new();
    sandbox.ok(&[
        "device",
        "add",
        "shelf",
        "--profile",
        "eego-a4",
        "--orientation",
        "landscape-ccw",
        "--gray-levels",
        "0,80,160,255",
    ]);
    let file = sandbox.devices_file();
    assert!(file.contains("\"orientation\": \"landscape-ccw\""));
    assert!(file.contains("\"panel_variant\": \"uc8279c\""));
    assert!(sandbox.ok(&["device", "list"]).contains("landscape-ccw"));
}

#[test]
fn bad_input_rejected() {
    let sandbox = Sandbox::new();
    sandbox.add("desk", "xteink-x4-pro");
    let before = sandbox.devices_file();

    let cases: [&[&str]; 5] = [
        &["device", "add", "desk", "--profile", "xteink-x3"],
        &["device", "add", "attic", "--profile", "kindle"],
        &["device", "add", "Attic", "--profile", "xteink-x3"],
        &[
            "device",
            "add",
            "attic",
            "--profile",
            "xteink-x4-pro",
            "--panel",
            "ssd1683",
        ],
        &[
            "device",
            "add",
            "attic",
            "--profile",
            "xteink-x3",
            "--gray-levels",
            "0,9",
        ],
    ];
    for args in cases {
        assert!(!sandbox.fails(args).is_empty(), "{args:?}");
    }
    assert_eq!(sandbox.devices_file(), before);
}

#[test]
fn set_primary() {
    let sandbox = Sandbox::new();
    sandbox.add("desk", "xteink-x4-pro");
    sandbox.add("shelf", "xteink-x3");

    sandbox.ok(&["device", "set-primary", "shelf"]);
    let stdout = sandbox.ok(&["device", "list"]);
    assert!(
        stdout
            .lines()
            .any(|l| l.starts_with("shelf") && l.ends_with("yes"))
    );
    assert!(
        stdout
            .lines()
            .any(|l| l.starts_with("desk") && !l.ends_with("yes"))
    );

    let message = sandbox.fails(&["device", "set-primary", "attic"]);
    assert!(message.contains("unknown device attic"));
}

#[test]
fn remove_primary_needs_successor() {
    let sandbox = Sandbox::new();
    sandbox.add("desk", "xteink-x4-pro");
    sandbox.add("shelf", "xteink-x3");

    let message = sandbox.fails(&["device", "remove", "desk"]);
    assert!(message.contains("make another device primary"));

    let stdout = sandbox.ok(&["device", "remove", "desk", "--new-primary", "shelf"]);
    assert!(stdout.contains("Removed desk."));
    assert!(stdout.contains("shelf is now the primary device."));

    sandbox.ok(&["device", "remove", "shelf"]);
    assert!(
        sandbox
            .ok(&["device", "list"])
            .starts_with("No devices registered.")
    );
}

#[test]
fn remove_deletes_frames() {
    let sandbox = Sandbox::new();
    sandbox.add("desk", "xteink-x4-pro");
    let slot = sandbox.data.path().join("frames").join("desk");
    fs::create_dir_all(&slot).unwrap();
    fs::write(slot.join("frame.bmp"), b"frame").unwrap();

    sandbox.ok(&["device", "remove", "desk"]);
    assert!(!slot.exists());
}

#[test]
fn set_gray_levels() {
    let sandbox = Sandbox::new();
    sandbox.add("desk", "xteink-x4-pro");

    let set = sandbox.ok(&["device", "set-gray-levels", "desk", "0,100,220,255"]);
    assert!(set.contains("0/100/220/255 (measured)"), "{set}");
    assert!(sandbox.devices_file().contains("\"gray_levels\""));

    for bad in [
        &["0,220,100,255"][..],
        &["0,1,2"],
        &[],
        &["0,1,2,3", "--clear"],
    ] {
        let mut args = vec!["device", "set-gray-levels", "desk"];
        args.extend(bad);
        assert!(!sandbox.run(&args).status.success(), "{bad:?}");
    }

    let cleared = sandbox.ok(&["device", "set-gray-levels", "desk", "--clear"]);
    assert!(
        cleared.contains("0/89/204/255 (reference table)"),
        "{cleared}"
    );
    assert!(!sandbox.devices_file().contains("\"gray_levels\""));
}

#[test]
fn rotate_token() {
    let sandbox = Sandbox::new();
    let old = sandbox.add("desk", "xteink-x4-pro");

    let new = token_in(&sandbox.ok(&["device", "rotate-token", "desk"]));
    assert_ne!(old, new);
    let file = sandbox.devices_file();
    assert!(file.contains(&new));
    assert!(!file.contains(&old));
}

fn secret_in(stdout: &str) -> String {
    stdout
        .lines()
        .find_map(|line| line.strip_prefix("Action secret: "))
        .expect("an action secret line")
        .to_owned()
}

#[test]
fn actions_print_secret_once() {
    let sandbox = Sandbox::new();
    sandbox.add("desk", "xteink-x4-pro");
    assert!(!sandbox.devices_file().contains("action_secret"));

    let secret = secret_in(&sandbox.ok(&["device", "actions", "enable", "desk"]));
    assert_eq!(secret.len(), 64);
    assert!(sandbox.devices_file().contains(&secret));

    let list = sandbox.ok(&["device", "list"]);
    assert!(list.lines().nth(1).unwrap().ends_with("yes      on"));
    assert!(!list.contains(&secret));
    assert!(
        sandbox
            .fails(&["device", "actions", "enable", "desk"])
            .contains("already on")
    );
}

#[test]
fn actions_rotate_and_disable() {
    let sandbox = Sandbox::new();
    sandbox.add("desk", "xteink-x4-pro");
    assert!(
        sandbox
            .fails(&["device", "actions", "rotate", "desk"])
            .contains("actions are off")
    );

    let old = secret_in(&sandbox.ok(&["device", "actions", "enable", "desk"]));
    let new = secret_in(&sandbox.ok(&["device", "actions", "rotate", "desk"]));
    assert_ne!(old, new);
    assert!(!sandbox.devices_file().contains(&old));

    sandbox.ok(&["device", "actions", "disable", "desk"]);
    assert!(!sandbox.devices_file().contains("action_secret"));
}

#[test]
fn earlier_file_still_loads() {
    let sandbox = Sandbox::new();
    sandbox.add("desk", "xteink-x4-pro");
    let file = sandbox.devices_file();
    assert!(!file.contains("action_secret"));
    fs::write(sandbox.data.path().join("devices.json"), file).unwrap();
    assert!(sandbox.ok(&["device", "list"]).contains("desk"));
}

#[test]
fn approval_asked_and_withdrawn() {
    let sandbox = Sandbox::new();
    sandbox.add("desk", "xteink-x4-pro");
    assert!(
        sandbox
            .ok(&["approval", "status"])
            .contains("No approval has been asked.")
    );
    let ask = [
        "approval",
        "ask",
        "--asker",
        "deploy-bot",
        "--question",
        "Ship build 412?",
        "--fact",
        "Branch=main",
        "--change",
        "- retries: 3",
        "--change",
        "+ retries: 5",
    ];
    assert!(
        sandbox
            .fails(&ask)
            .contains("inkslate device actions enable desk")
    );

    let secret = secret_in(&sandbox.ok(&["device", "actions", "enable", "desk"]));
    let asked = sandbox.ok(&ask);
    assert!(asked.contains("on desk: Ship build 412?"));
    assert!(asked.contains("Pending since "));
    assert!(!asked.contains(&secret));
    assert!(
        sandbox
            .fails(&ask)
            .contains("already has a pending approval")
    );
    assert!(sandbox.ok(&["status"]).contains("Pending since "));

    assert!(
        sandbox
            .ok(&["approval", "withdraw"])
            .contains("Withdrawn at ")
    );
    assert!(
        sandbox
            .ok(&["approval", "status"])
            .contains("Withdrawn at ")
    );
    assert!(
        sandbox
            .fails(&["approval", "withdraw"])
            .contains("no pending approval")
    );
}

#[test]
fn approval_fact_needs_a_value() {
    let sandbox = Sandbox::new();
    sandbox.add("desk", "xteink-x4-pro");
    let stderr = sandbox.fails(&[
        "approval",
        "ask",
        "--asker",
        "a",
        "--question",
        "b",
        "--fact",
        "Branch",
    ]);
    assert!(stderr.contains("NAME=VALUE"));
}

#[test]
fn concurrent_adds_all_kept() {
    let sandbox = Sandbox::new();
    std::thread::scope(|scope| {
        for index in 0..8 {
            let sandbox = &sandbox;
            scope.spawn(move || sandbox.add(&format!("r{index}"), "xteink-x4"));
        }
    });
    let listed = sandbox.ok(&["device", "list"]);
    assert_eq!(listed.lines().count(), 9, "{listed}");
}

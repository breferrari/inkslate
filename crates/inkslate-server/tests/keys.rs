//! Presses of a macropad's keys: what runs, how often, what the reader is
//! answered, and everything that must run nothing.

mod common;

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::signed::{Host, desk, mark_in, noon};
use common::text;

use axum::http::StatusCode;
use inkslate_core::{
    Action, ActionCommand, ActionLabel, ActionName, ActionRegistry, NewApproval, Taps,
};
use inkslate_server::{Dock, Error, MacropadChange, RunLimits};

/// Long enough for any command here that is meant to end.
const LIMITS: RunLimits = RunLimits {
    answer: Duration::from_secs(20),
    run: Duration::from_secs(20),
};

/// A command for the shell of the platform the test runs on.
/// In `cmd`, `echo on` prints nothing, and `echo(on` prints the word.
fn shell(unix: &str, windows: &str) -> Vec<String> {
    let words = if cfg!(windows) {
        ["cmd", "/C", windows]
    } else {
        ["sh", "-c", unix]
    };
    words.map(str::to_owned).into()
}

fn name(text: &str) -> ActionName {
    ActionName::new(text).unwrap()
}

impl Host {
    /// A host with these limits, and a macropad of one key, `lamp`, that runs
    /// `command`. Another action, `other`, is on no macropad.
    fn with_lamp(limits: RunLimits, command: impl FnOnce(&Self) -> Vec<String>) -> Self {
        let mut host = Self::new();
        host.base.dock = Arc::new(host.open(limits));
        let mut registry = ActionRegistry::default();
        let command = command(&host);
        for text in ["lamp", "other"] {
            let action = Action {
                name: name(text),
                label: ActionLabel::new("Desk Lamp").unwrap(),
                taps: Taps::One,
                command: Some(ActionCommand::new(command.clone()).unwrap()),
            };
            registry.add(action).unwrap();
        }
        registry.save(&host.data.actions_file()).unwrap();
        let change = MacropadChange {
            keys: Some(vec![name("lamp")]),
            ..MacropadChange::default()
        };
        host.dock.change_macropad(None, &change).unwrap();
        host
    }

    fn open(&self, limits: RunLimits) -> Dock {
        Dock::open(self.data.clone())
            .unwrap()
            .with_limits(limits)
            .with_clock(noon)
    }

    /// A command that adds a line to a file, then does the rest.
    fn counted(&self, unix: &str, windows: &str) -> Vec<String> {
        let file = self.runs_file();
        let file = file.display();
        shell(
            &format!("echo run >> '{file}'; {unix}"),
            &format!("echo run>>{file}& {windows}"),
        )
    }

    fn runs_file(&self) -> PathBuf {
        self.data.root().join("runs.txt")
    }

    /// How often a counted command ran.
    fn runs(&self) -> usize {
        fs::read_to_string(self.runs_file()).map_or(0, |text| text.lines().count())
    }

    /// The state on the `lamp` key of a page.
    fn state(page: &str) -> &str {
        let key = page.lines().find_map(|line| {
            line.strip_prefix(" key line lamp 1 ")
                .or(line.strip_prefix(" key fill lamp 1 "))
        });
        key.unwrap_or_else(|| panic!("no key in {page:?}"))
            .split(' ')
            .next()
            .unwrap()
    }

    /// Waits until the key says something else than `RUNNING`.
    async fn settled(&self) -> String {
        let started = Instant::now();
        loop {
            let page = self.screen().await;
            if Self::state(&page) != "RUNNING" {
                return Self::state(&page).to_owned();
            }
            assert!(started.elapsed() < LIMITS.run, "it runs for ever");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
}

fn missing_command() -> Vec<String> {
    vec!["inkslate-no-such-program".to_owned()]
}

fn slow_lamp(host: &Host) -> Vec<String> {
    host.counted("sleep 1; echo on", "ping -n 2 127.0.0.1 >nul& echo(on")
}

fn quick_answer() -> RunLimits {
    RunLimits {
        answer: Duration::from_millis(50),
        ..LIMITS
    }
}

#[tokio::test]
async fn press_runs_once() {
    let host = Host::with_lamp(LIMITS, |host| host.counted("echo on", "echo(on"));
    let (page, count) = host.mark().await;
    let press = host.press(&page, "lamp", count + 1);
    let answer = host.send(press.clone()).await;
    assert_eq!(answer.status(), StatusCode::OK);
    let answer = text(answer).await;
    assert!(answer.contains(" key fill lamp 1 ON Desk Lamp\n"));
    assert!(host.tagged(&answer));
    assert_eq!(mark_in(&answer), (page.clone(), count + 1));

    for old in [press, host.press(&page, "lamp", 0)] {
        let again = host.send(old).await;
        assert_eq!(again.status(), StatusCode::CONFLICT);
        assert_eq!(Host::state(&text(again).await), "ON");
    }
    assert_eq!(host.runs(), 1);
    let seen = &host.dock.actions().unwrap()[0];
    assert!(seen.last_press.is_some());

    let next = host.send(host.press(&page, "lamp", count + 2)).await;
    assert_eq!(next.status(), StatusCode::OK);
    assert_eq!(host.runs(), 2);
}

#[tokio::test]
async fn counter_stored_before_start() {
    let host = Host::with_lamp(LIMITS, |host| {
        let slot = host.data.root().join("frames").join("desk");
        let from = slot.join("count.json");
        let states = host.data.root().join("action-states.json");
        let to = host.data.root().join("seen.txt");
        let (from, states, to) = (from.display(), states.display(), to.display());
        shell(
            &format!("cat '{from}' '{states}' > '{to}'"),
            &format!("type {from} {states} > {to}"),
        )
    });
    let (page, _) = host.mark().await;
    host.send(host.press(&page, "lamp", 1)).await;
    let seen = fs::read_to_string(host.data.root().join("seen.txt")).unwrap();
    assert!(seen.contains("\"count\": 1"), "{seen}");
    assert!(seen.contains("\"run\": "), "{seen}");
}

#[tokio::test]
async fn bad_presses_run_nothing() {
    let host = Host::with_lamp(LIMITS, |host| host.counted("echo on", "echo(on"));
    let (page, count) = host.mark().await;
    let good = host.press(&page, "lamp", count + 1);
    for (body, status) in [
        (good.replace("mac ", "mac 0"), 403),
        (good.replace("count 1", "count 2"), 403),
        (good.replace("action lamp", "action other"), 403),
        (host.press(&page, "other", count + 1), 403),
        (host.press(&page, "approve", count + 1), 403),
        (host.press("0123456789abcdef", "lamp", count + 1), 409),
        (host.press(&page, "lamp", count), 409),
        (host.press(&page, "lamp", count + 2), 409),
        (host.press(&page, "lamp", u64::MAX), 409),
        (good.replace("press 1", "press 1\nargument x"), 403),
    ] {
        assert_eq!(host.send(body.clone()).await.status(), status, "{body:?}");
    }
    let foreign = host.post(Some(&"x".repeat(43)), good.clone()).await;
    assert_eq!(foreign.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(host.runs(), 0);
    assert_eq!(host.mark().await, (page.clone(), count));

    let change = MacropadChange {
        keys: Some(vec![name("lamp")]),
        ..MacropadChange::default()
    };
    host.dock.change_macropad(None, &change).unwrap();
    assert_eq!(host.send(good).await.status(), StatusCode::CONFLICT);
    assert_eq!(host.runs(), 0);
}

#[tokio::test]
async fn slow_command_answers_running() {
    let host = Host::with_lamp(quick_answer(), slow_lamp);
    let (page, count) = host.mark().await;
    let first = host.send(host.press(&page, "lamp", count + 1)).await;
    assert_eq!(first.status(), StatusCode::OK);
    assert_eq!(Host::state(&text(first).await), "RUNNING");

    let during = host.press(&page, "lamp", count + 2);
    let second = host.send(during.clone()).await;
    assert_eq!(second.status(), StatusCode::CONFLICT);
    let second = text(second).await;
    assert_eq!(Host::state(&second), "RUNNING");
    assert_eq!(mark_in(&second).1, count + 2);
    assert!(host.dock.set_action_state(&name("lamp"), None).is_err());

    assert_eq!(host.settled().await, "ON");
    let late = host.send(during).await;
    assert_eq!(late.status(), StatusCode::CONFLICT);
    assert_eq!(host.runs(), 1);
}

#[test]
fn presses_at_once_run_one() {
    let host = Host::with_lamp(LIMITS, slow_lamp);
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let (page, _) = runtime.block_on(host.mark());
    let mut statuses: Vec<u16> = std::thread::scope(|scope| {
        let presses: Vec<_> = [1, 1, 2, 3]
            .map(|count| {
                let body = host.press(&page, "lamp", count);
                scope.spawn(|| runtime.block_on(host.send(body)).status().as_u16())
            })
            .into();
        presses.into_iter().map(|one| one.join().unwrap()).collect()
    });
    statuses.sort_unstable();
    assert_eq!(statuses, [200, 409, 409, 409]);
    assert_eq!(host.runs(), 1);
}

#[test]
fn slot_free_during_a_run() {
    let host = Host::with_lamp(LIMITS, slow_lamp);
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let (page, _) = runtime.block_on(host.mark());
    let body = host.press(&page, "lamp", 1);
    std::thread::scope(|scope| {
        let press = scope.spawn(|| runtime.block_on(host.send(body)));
        while host.runs() == 0 {
            std::thread::sleep(Duration::from_millis(5));
        }
        drop(host.data.lock_slot(&desk()).unwrap());
        host.data
            .change_action_states(|_| Ok::<_, inkslate_core::Error>(()))
            .unwrap();
        assert!(!press.is_finished());
        assert_eq!(press.join().unwrap().status(), StatusCode::OK);
    });
}

#[tokio::test]
async fn failures_say_so() {
    let limits = RunLimits {
        run: Duration::from_millis(300),
        ..LIMITS
    };
    for command in [
        shell("echo on; exit 3", "echo(on& exit 3"),
        missing_command(),
        shell(
            "while :; do echo on; done",
            "for /L %i in (0,0,1) do @echo(on",
        ),
    ] {
        let host = Host::with_lamp(limits, |_| command);
        let (page, _) = host.mark().await;
        let answer = host.send(host.press(&page, "lamp", 1)).await;
        assert_eq!(answer.status(), StatusCode::OK);
        assert_eq!(Host::state(&text(answer).await), "FAILED");
    }
}

#[tokio::test]
async fn action_without_a_command() {
    let host = Host::with_lamp(LIMITS, |_| missing_command());
    let mut registry = ActionRegistry::load(&host.data.actions_file()).unwrap();
    let mut lamp = registry.get(&name("lamp")).unwrap().clone();
    registry.remove(&lamp.name).unwrap();
    lamp.command = None;
    registry.add(lamp).unwrap();
    registry.save(&host.data.actions_file()).unwrap();

    let (page, _) = host.mark().await;
    let answer = host.send(host.press(&page, "lamp", 1)).await;
    assert_eq!(answer.status(), StatusCode::OK);
    let answer = text(answer).await;
    assert_eq!(Host::state(&answer), "-");
    assert_eq!(mark_in(&answer), (page, 1));
    let actions = host.dock.actions().unwrap();
    let lamp = actions.iter().find(|a| a.name == name("lamp")).unwrap();
    assert!(lamp.last_press.is_some() && !lamp.has_command);
}

#[test]
fn approval_takes_the_answer() {
    let host = Host::with_lamp(LIMITS, slow_lamp);
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let (page, _) = runtime.block_on(host.mark());
    let body = host.press(&page, "lamp", 1);
    let answer = std::thread::scope(|scope| {
        let press = scope.spawn(|| runtime.block_on(async { text(host.send(body).await).await }));
        while host.runs() == 0 {
            std::thread::sleep(Duration::from_millis(5));
        }
        let approval = NewApproval {
            asker: "deploy-bot".into(),
            question: "Ship build 412?".into(),
            ..NewApproval::default()
        };
        host.dock.ask(None, approval).unwrap();
        press.join().unwrap()
    });
    assert!(
        answer.starts_with("inkslate 3\nband APPROVAL\n"),
        "{answer}"
    );
    assert_eq!(mark_in(&answer).1, 1);
}

#[tokio::test]
async fn restart_runs_nothing_again() {
    let host = Host::with_lamp(quick_answer(), slow_lamp);
    let (page, _) = host.mark().await;
    let press = host.press(&page, "lamp", 1);
    let first = host.send(press.clone()).await;
    assert_eq!(Host::state(&text(first).await), "RUNNING");

    let _next = host.open(LIMITS).take_host().unwrap();
    let again = host.send(press).await;
    assert_eq!(again.status(), StatusCode::CONFLICT);
    assert_eq!(Host::state(&text(again).await), "UNKNOWN");
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert_eq!(host.settled().await, "UNKNOWN");
    assert_eq!(host.runs(), 1);
}

#[tokio::test]
async fn damaged_states_run_nothing() {
    let host = Host::with_lamp(LIMITS, |host| host.counted("echo on", "echo(on"));
    let (page, count) = host.mark().await;
    fs::write(host.data.root().join("action-states.json"), "{").unwrap();
    let press = host.press(&page, "lamp", count + 1);
    let refused = host.send(press.clone()).await;
    assert_eq!(refused.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!((host.runs(), host.mark().await.1), (0, count));

    let _next = host.dock.take_host().unwrap();
    assert_eq!(host.send(press).await.status(), StatusCode::OK);
    assert_eq!(host.runs(), 1);
}

#[tokio::test]
async fn held_press_expires() {
    let mut host = Host::with_lamp(LIMITS, |host| host.counted("echo on", "echo(on"));
    let (first, _) = host.mark().await;
    let held = host.press(&first, "lamp", 1);
    let at = |host: &mut Host, clock| {
        host.base.dock = Arc::new(host.open(LIMITS).with_clock(clock));
    };
    at(&mut host, || noon() + 299);
    assert_eq!(host.mark().await.0, first);
    at(&mut host, || noon() + 300);
    assert_ne!(host.mark().await.0, first);

    at(&mut host, || noon() + 600);
    let late = host.send(held).await;
    assert_eq!(late.status(), StatusCode::CONFLICT);
    let fresh = text(late).await;
    assert!(host.tagged(&fresh));
    let (page, count) = mark_in(&fresh);
    assert_ne!(page, first);
    assert_eq!((count, host.runs()), (0, 0), "the press was never taken");

    let again = host.send(host.press(&page, "lamp", 1)).await;
    assert_eq!(again.status(), StatusCode::OK);
    assert_eq!(host.runs(), 1);
}

#[tokio::test]
async fn page_before_still_counts() {
    let mut host = Host::with_lamp(LIMITS, |host| host.counted("echo on", "echo(on"));
    let (page, _) = host.mark().await;
    let press = host.press(&page, "lamp", 1);
    host.base.dock = Arc::new(host.open(LIMITS).with_clock(|| noon() + 599));
    assert_eq!(host.send(press).await.status(), StatusCode::OK);
    assert_eq!(host.runs(), 1);
}

#[test]
fn removal_beats_a_waiting_press() {
    let host = Host::with_lamp(LIMITS, |host| host.counted("echo on", "echo(on"));
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let (page, _) = runtime.block_on(host.mark());
    let body = host.press(&page, "lamp", 1);
    let status = std::thread::scope(|scope| {
        let press = host
            .data
            .change_action_states(|_| {
                let press = scope.spawn(|| runtime.block_on(host.send(body)).status());
                std::thread::sleep(Duration::from_millis(300));
                ActionRegistry::default().save(&host.data.actions_file())?;
                Ok::<_, inkslate_core::Error>(press)
            })
            .unwrap();
        press.join().unwrap()
    });
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(host.runs(), 0);
}

#[tokio::test]
async fn second_host_refused() {
    let host = Host::with_lamp(quick_answer(), slow_lamp);
    let first = host.dock.take_host().unwrap();
    let (page, _) = host.mark().await;
    host.send(host.press(&page, "lamp", 1)).await;

    let refused = host.open(LIMITS).take_host().unwrap_err();
    assert!(matches!(refused, Error::HostRunning(_)), "{refused}");
    let during = host.send(host.press(&page, "lamp", 2)).await;
    assert_eq!(during.status(), StatusCode::CONFLICT);
    assert_eq!(host.settled().await, "ON");
    assert_eq!(host.runs(), 1);
    drop(first);
    assert!(host.open(LIMITS).take_host().is_ok());
}

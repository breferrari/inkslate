//! Approvals: the page a reader is served, the signed press that answers it,
//! and everything that must not.

mod common;

use std::ops::Deref;
use std::time::Duration;

use common::{bytes, text};

use axum::body::Body;
use axum::http::{Method, Request, Response, StatusCode};
use hmac::{Hmac, Mac};

use inkslate_core::{ApprovalState, DeviceId, DeviceRegistry, NewApproval, ProfileRegistry, hex};
use inkslate_render::{FocusPayload, Layout, MAX_DESCRIPTION_BYTES, Output};
use inkslate_server::{Error, ImageRequest, PlaylistRequest};
use sha2::Sha256;

use tower::ServiceExt;

const SCREEN: &str = "/d/desk/screen";
const FRAME: &str = "/d/desk/frame.bmp";
const ACTION: &str = "/d/desk/action";

/// A dock and the action secret of its reader.
struct Host {
    base: common::Host,
    secret: String,
}

impl Deref for Host {
    type Target = common::Host;

    fn deref(&self) -> &common::Host {
        &self.base
    }
}

impl Host {
    fn new() -> Self {
        let host = Self::without_actions();
        let profiles = ProfileRegistry::builtin().unwrap();
        let mut devices = DeviceRegistry::load(&host.data.devices_file(), &profiles).unwrap();
        let secret = devices.enable_actions(&desk()).unwrap().expose().to_owned();
        devices.save(&host.data.devices_file()).unwrap();
        Self { secret, ..host }
    }

    fn without_actions() -> Self {
        Self {
            base: common::Host::desk(),
            secret: String::new(),
        }
    }

    fn set_focus(&self) {
        let payload = FocusPayload {
            session: "Deep work".into(),
            target: "Write tests".into(),
            progress: String::new(),
            sessions: None,
            next: None,
            starts: None,
            ends: None,
        };
        self.dock
            .set_layout(None, Layout::Focus(payload), Output::default())
            .unwrap();
    }

    fn ask(&self) -> String {
        self.dock.ask(None, question(None)).unwrap().id
    }

    /// Moves the time the approval was asked back past its limit.
    fn run_out(&self) {
        let mut held: serde_json::Value = self
            .data
            .read_slot_json(&desk(), "approval.json")
            .unwrap()
            .unwrap();
        held["approval"]["asked_at"] = 0.into();
        self.data
            .write_slot_json(&desk(), "approval.json", &held)
            .unwrap();
    }

    fn state(&self) -> ApprovalState {
        self.dock.approval(None, None).unwrap().unwrap().state
    }

    fn sign(&self, signed: &str) -> String {
        let mut mac = Hmac::<Sha256>::new_from_slice(self.secret.as_bytes()).unwrap();
        mac.update(signed.as_bytes());
        hex(&mac.finalize().into_bytes())
    }

    fn press(&self, page: &str, action: &str, count: u64) -> String {
        let signed = format!("press 1\npage {page}\naction {action}\ncount {count}\n");
        let mac = self.sign(&signed);
        format!("{signed}mac {mac}\n")
    }

    async fn get(&self, uri: &str) -> Response<Body> {
        let request = Request::builder()
            .method(Method::GET)
            .uri(uri)
            .header("authorization", format!("Bearer {}", self.tokens[0]))
            .body(Body::empty())
            .unwrap();
        self.pull_router(1000).oneshot(request).await.unwrap()
    }

    async fn post(&self, token: Option<&str>, body: String) -> Response<Body> {
        let mut builder = Request::builder().method(Method::POST).uri(ACTION);
        if let Some(token) = token {
            builder = builder.header("authorization", format!("Bearer {token}"));
        }
        let request = builder.body(Body::from(body)).unwrap();
        self.pull_router(1000).oneshot(request).await.unwrap()
    }

    async fn send(&self, body: String) -> Response<Body> {
        self.post(Some(&self.tokens[0]), body).await
    }

    async fn screen(&self) -> String {
        text(self.get(SCREEN).await).await
    }

    /// The page id and the counter of the page the reader is served.
    async fn mark(&self) -> (String, u64) {
        let screen = self.screen().await;
        let line = |name: &str| {
            screen
                .lines()
                .find_map(|line| line.strip_prefix(name))
                .unwrap_or_else(|| panic!("no {name:?} line in {screen:?}"))
                .to_owned()
        };
        (line("page "), line("count ").parse().unwrap())
    }

    /// Whether the last line of a served page is its tag.
    fn tagged(&self, served: &str) -> bool {
        let Some(at) = served.len().checked_sub(69) else {
            return false;
        };
        let (body, last) = served.split_at(at);
        last.strip_prefix("tag ")
            .and_then(|tag| tag.strip_suffix('\n'))
            == Some(&self.sign(body))
    }
}

fn desk() -> DeviceId {
    DeviceId::new("desk").unwrap()
}

fn question(limit_secs: Option<u64>) -> NewApproval {
    NewApproval {
        asker: "deploy-bot".into(),
        question: "Ship build 412 to production?".into(),
        context: "All checks passed on main".into(),
        facts: vec![("Branch".into(), "main".into())],
        changes: vec!["+ retries: 5".into()],
        limit_secs,
    }
}

#[tokio::test]
async fn pending_page_served() {
    let host = Host::new();
    host.set_focus();
    let id = host.ask();
    let screen = host.screen().await;
    assert!(screen.starts_with(&format!(
        "inkslate 3\nband APPROVAL\npage {id}\ncount 0\ncard REQUEST\n"
    )));
    assert!(screen.contains(" text bold Ship build 412 to production?\n"));
    assert!(
        screen.contains("h 12\n button line reject Reject\n button fill approve Approve\nnow ")
    );
    assert!(screen.len() <= MAX_DESCRIPTION_BYTES);
    assert!(host.tagged(&screen));
}

#[tokio::test]
async fn layouts_tagged_too() {
    let host = Host::new();
    host.set_focus();
    let screen = host.screen().await;
    assert!(screen.starts_with("inkslate 3\nband FOCUS\n"));
    assert!(!screen.contains("page "));
    assert!(host.tagged(&screen));

    let plain = Host::without_actions();
    plain.set_focus();
    let screen = plain.screen().await;
    assert!(!screen.contains("\ntag "));
    assert!(
        screen
            .trim_end()
            .lines()
            .last()
            .unwrap()
            .starts_with("now ")
    );
}

#[tokio::test]
async fn press_approves_once() {
    let host = Host::new();
    host.set_focus();
    host.ask();
    let (page, count) = host.mark().await;
    let press = host.press(&page, "approve", count + 1);

    let response = host.send(press.clone()).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["cache-control"], "no-store");
    let decided = text(response).await;
    assert!(decided.starts_with("inkslate 3\nband APPROVED\ncard REQUEST\n"));
    assert!(!decided.contains("button"));
    assert!(host.tagged(&decided));
    let outcome = host.dock.approval(None, None).unwrap().unwrap();
    assert_eq!(outcome.state, ApprovalState::Approved);
    assert_eq!(outcome.expires_at, None);

    let again = host.send(press).await;
    assert_eq!(again.status(), StatusCode::CONFLICT);
    let current = text(again).await;
    assert!(current.starts_with("inkslate 3\nband FOCUS\n"));
    assert!(host.tagged(&current));
    assert_eq!(host.dock.approval(None, None).unwrap().unwrap(), outcome);
}

#[tokio::test]
async fn press_rejects() {
    let host = Host::new();
    host.ask();
    let (page, count) = host.mark().await;
    let response = host.send(host.press(&page, "reject", count + 1)).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        text(response)
            .await
            .starts_with("inkslate 3\nband REJECTED\n")
    );
    assert_eq!(host.state(), ApprovalState::Rejected);
}

#[tokio::test]
async fn counter_carries_over() {
    let host = Host::new();
    host.ask();
    let (page, _) = host.mark().await;
    host.send(host.press(&page, "approve", 7)).await;

    host.ask();
    let (page, count) = host.mark().await;
    assert_eq!(count, 7);
    let old = host.send(host.press(&page, "approve", 7)).await;
    assert_eq!(old.status(), StatusCode::CONFLICT);
    assert_eq!(host.state(), ApprovalState::Pending);
    let new = host.send(host.press(&page, "approve", 8)).await;
    assert_eq!(new.status(), StatusCode::OK);
}

#[tokio::test]
async fn bad_presses_refused() {
    let host = Host::new();
    host.ask();
    let (page, count) = host.mark().await;
    let good = host.press(&page, "approve", count + 1);

    let mut forged = good.clone().into_bytes();
    let last = forged.len() - 2;
    forged[last] = if forged[last] == b'0' { b'1' } else { b'0' };
    let altered = good.replace("action approve", "action reject");
    let undeclared = host.press(&page, "deploy", count + 1);
    for body in [
        String::from_utf8(forged).unwrap(),
        altered,
        undeclared,
        "press 1\n".to_owned(),
        String::new(),
        good.replace('\n', "\r\n"),
    ] {
        let response = host.send(body.clone()).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN, "{body:?}");
        assert!(text(response).await.is_empty());
    }
    assert_eq!(host.state(), ApprovalState::Pending);
}

#[tokio::test]
async fn long_body_refused() {
    let host = Host::new();
    host.ask();
    let response = host.send("x".repeat(4096)).await;
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(host.state(), ApprovalState::Pending);
}

#[tokio::test]
async fn earlier_page_is_stale() {
    let host = Host::new();
    let first = host.ask();
    host.dock.withdraw(None, None).unwrap();
    let second = host.ask();
    assert_ne!(first, second);

    let response = host.send(host.press(&first, "approve", 1)).await;
    assert_eq!(response.status(), StatusCode::CONFLICT);
    let current = text(response).await;
    assert!(current.contains(&format!("page {second}\n")));
    assert!(host.tagged(&current));
    assert_eq!(host.state(), ApprovalState::Pending);
}

#[tokio::test]
async fn withdrawn_page_is_stale() {
    let host = Host::new();
    let id = host.ask();
    host.dock.withdraw(None, None).unwrap();
    let response = host.send(host.press(&id, "approve", 1)).await;
    assert_eq!(response.status(), StatusCode::CONFLICT);
    assert!(text(response).await.is_empty(), "nothing is set underneath");
    assert_eq!(host.state(), ApprovalState::Withdrawn);
}

#[tokio::test]
async fn late_press_is_stale() {
    let host = Host::new();
    host.set_focus();
    let id = host.ask();
    assert!(host.screen().await.contains("band APPROVAL"));
    host.run_out();

    assert_eq!(host.state(), ApprovalState::Expired);
    assert!(host.screen().await.starts_with("inkslate 3\nband FOCUS\n"));
    let response = host.send(host.press(&id, "approve", 1)).await;
    assert_eq!(response.status(), StatusCode::CONFLICT);
    assert_eq!(host.state(), ApprovalState::Expired);
}

#[tokio::test]
async fn token_gates_the_route() {
    let host = Host::new();
    host.ask();
    let (page, count) = host.mark().await;
    let press = host.press(&page, "approve", count + 1);

    let none = host.post(None, press.clone()).await;
    let wrong = host.post(Some(&"x".repeat(43)), press.clone()).await;
    for response in [none, wrong] {
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert!(bytes(response).await.is_empty());
    }
    assert_eq!(host.state(), ApprovalState::Pending);
}

#[tokio::test]
async fn reader_without_secret_denied() {
    let host = Host::without_actions();
    let body = "press 1\npage 9f2c41d07a3be518\naction approve\ncount 1\n".to_owned()
        + &format!("mac {}\n", "0".repeat(64));
    let response = host.send(body).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn only_post_is_served() {
    let host = Host::new();
    host.ask();
    for method in [Method::GET, Method::HEAD, Method::PUT, Method::DELETE] {
        let request = Request::builder()
            .method(method.clone())
            .uri(ACTION)
            .header("authorization", format!("Bearer {}", host.tokens[0]))
            .body(Body::empty())
            .unwrap();
        let response = host.pull_router(1000).oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{method}");
    }
}

#[tokio::test]
async fn presses_are_rate_limited() {
    let host = Host::new();
    let router = host.pull_router(2);
    let mut last = StatusCode::OK;
    for _ in 0..3 {
        let request = Request::builder()
            .method(Method::POST)
            .uri(ACTION)
            .body(Body::empty())
            .unwrap();
        last = router.clone().oneshot(request).await.unwrap().status();
    }
    assert_eq!(last, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn tag_and_mac_do_not_swap() {
    let host = Host::new();
    host.ask();
    let screen = host.screen().await;
    let (page, count) = host.mark().await;

    let as_press = screen.replace("\ntag ", "\nmac ");
    assert_eq!(host.send(as_press).await.status(), StatusCode::FORBIDDEN);

    let tag = screen.trim_end().rsplit(' ').next().unwrap().to_owned();
    let signed = format!(
        "press 1\npage {page}\naction approve\ncount {}\n",
        count + 1
    );
    let borrowed = host.send(format!("{signed}mac {tag}\n")).await;
    assert_eq!(borrowed.status(), StatusCode::FORBIDDEN);

    let press = host.press(&page, "approve", count + 1);
    let mac = press.trim_end().rsplit(' ').next().unwrap();
    let body = screen.rsplit_once("tag ").unwrap().0;
    assert!(!host.tagged(&format!("{body}tag {mac}\n")));
    assert_eq!(host.state(), ApprovalState::Pending);
}

#[tokio::test]
async fn approval_sits_on_top() {
    let host = Host::new();
    host.set_focus();
    let layout_frame = bytes(host.get(FRAME).await).await;
    host.ask();

    let waiting = bytes(host.get(FRAME).await).await;
    assert_ne!(waiting, layout_frame);
    assert_eq!(waiting.len(), layout_frame.len());

    let request: ImageRequest = serde_json::from_str(r#"{ "file_path": "art.png" }"#).unwrap();
    host.dock.set_image(None, &request).unwrap();
    host.set_focus();
    assert!(host.screen().await.contains("band APPROVAL"));
    assert_eq!(bytes(host.get(FRAME).await).await, waiting);

    let (page, count) = host.mark().await;
    host.send(host.press(&page, "approve", count + 1)).await;
    assert!(host.screen().await.starts_with("inkslate 3\nband FOCUS\n"));
    assert_ne!(bytes(host.get(FRAME).await).await, waiting);
}

#[tokio::test]
async fn playlist_keeps_stepping() {
    let host = Host::new();
    let playlist: PlaylistRequest = serde_json::from_str(
        r#"{
            "interval_seconds": 600,
            "entries": [
                { "layout": "focus", "payload": { "session": "One", "target": "First" } },
                { "layout": "focus", "payload": { "session": "Two", "target": "Second" } }
            ]
        }"#,
    )
    .unwrap();
    host.dock.set_playlist(None, &playlist).unwrap();
    host.ask();
    host.dock.advance_playlist(None).unwrap();
    assert!(host.screen().await.contains("band APPROVAL"));

    host.dock.withdraw(None, None).unwrap();
    assert!(host.screen().await.contains("text bold Second\n"));
}

#[tokio::test]
async fn secret_removed_while_pending() {
    let host = Host::new();
    host.ask();
    let profiles = ProfileRegistry::builtin().unwrap();
    let mut devices = DeviceRegistry::load(&host.data.devices_file(), &profiles).unwrap();
    devices.disable_actions(&desk()).unwrap();
    devices.save(&host.data.devices_file()).unwrap();

    let screen = host.screen().await;
    assert!(screen.contains("band APPROVAL"));
    for absent in ["button", "\npage ", "\ncount ", "\ntag "] {
        assert!(!screen.contains(absent), "{absent:?}");
    }
    assert!(screen.contains("text small Buttons are off for this reader.\n"));
}

#[test]
fn one_approval_at_a_time() {
    let host = Host::new();
    host.ask();
    let second = host.dock.ask(None, question(None)).unwrap_err();
    assert!(matches!(second, Error::Approval(_)));
    assert!(
        second
            .to_string()
            .contains("already has a pending approval")
    );

    host.dock.withdraw(None, None).unwrap();
    assert!(matches!(
        host.dock.withdraw(None, None).unwrap_err(),
        Error::Approval(_)
    ));
    host.ask();
}

#[test]
fn asking_needs_actions() {
    let host = Host::without_actions();
    assert_eq!(host.dock.approval(None, None).unwrap(), None);
    let refused = host.dock.ask(None, question(None)).unwrap_err();
    assert!(
        refused
            .to_string()
            .contains("inkslate device actions enable desk")
    );
    assert_eq!(host.dock.approval(None, None).unwrap(), None);
}

#[test]
fn outcome_reads_pending() {
    let host = Host::new();
    let id = host.ask();
    let outcome = host.dock.approval(None, None).unwrap().unwrap();
    assert_eq!(outcome.id, id);
    assert_eq!(outcome.state, ApprovalState::Pending);
    assert!(outcome.expires_at.is_some());
    let status = host.dock.status(None).unwrap();
    assert_eq!(status.approval, Some(outcome));
}

#[test]
fn secrets_stay_out_of_text() {
    let host = Host::new();
    host.ask();
    let devices = host.dock.devices().unwrap();
    let outcome = host.dock.approval(None, None).unwrap();
    let status = serde_json::to_string(&host.dock.status(None).unwrap()).unwrap();
    let refused = host.dock.ask(None, question(None)).unwrap_err();
    for shown in [
        format!("{devices:?}"),
        format!("{outcome:?}"),
        status,
        format!("{refused} {refused:?}"),
    ] {
        assert!(!shown.contains(&host.secret), "{shown}");
        assert!(!shown.contains(&host.tokens[0]), "{shown}");
    }
}

#[test]
fn withdraw_and_press_agree() {
    let host = Host::new();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    for count in 1..=12 {
        let id = host.ask();
        let body = host.press(&id, "approve", count);
        let (withdrawn, pressed) = std::thread::scope(|scope| {
            let withdraw = scope.spawn(|| host.dock.withdraw(None, None).is_ok());
            let press = runtime.block_on(host.send(body)).status();
            (withdraw.join().unwrap(), press)
        });
        let expected = if withdrawn {
            (StatusCode::CONFLICT, ApprovalState::Withdrawn)
        } else {
            (StatusCode::OK, ApprovalState::Approved)
        };
        assert_eq!((pressed, host.state()), expected);
    }
}

#[tokio::test]
async fn damaged_approval_is_set_aside() {
    let host = Host::new();
    host.set_focus();
    let plain = bytes(host.get(FRAME).await).await;
    let old = host.ask();
    host.data
        .write_slot_file(&desk(), "approval.json", b"{}\n}")
        .unwrap();

    assert_eq!(bytes(host.get(FRAME).await).await, plain);
    assert!(host.screen().await.contains("Deep work"));
    let status = host.dock.status(None).unwrap();
    assert!(status.approval.is_none());
    assert!(status.problems[0].contains("approval.json"));
    let late = host.send(host.press(&old, "approve", 1)).await;
    assert_eq!(late.status(), StatusCode::CONFLICT);
    assert!(host.dock.approval(None, None).is_err());

    let id = host.ask();
    let (page, count) = host.mark().await;
    assert_eq!(page, id);
    let taken = host.send(host.press(&id, "approve", count + 1)).await;
    assert_eq!(taken.status(), StatusCode::OK);
}

#[test]
fn revoked_secret_loses_to_the_lock() {
    let host = Host::new();
    let id = host.ask();
    let body = host.press(&id, "approve", 1);
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let lock = host.data.lock_slot(&desk()).unwrap();
    let status = std::thread::scope(|scope| {
        let press = scope.spawn(|| runtime.block_on(host.send(body)).status());
        std::thread::sleep(Duration::from_millis(300));
        let mut devices = host.dock.devices().unwrap();
        devices.disable_actions(&desk()).unwrap();
        devices.save(&host.data.devices_file()).unwrap();
        drop(lock);
        press.join().unwrap()
    });
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(host.state(), ApprovalState::Pending);
}

#[tokio::test]
async fn late_withdrawal_names_the_answer() {
    let host = Host::new();
    let id = host.ask();
    host.send(host.press(&id, "approve", 1)).await;
    let error = host.dock.withdraw(None, Some(&id)).unwrap_err().to_string();
    assert!(error.contains(&format!("{id} is approved")), "{error}");
}

#[test]
fn unknown_id_without_a_record() {
    let host = Host::new();
    let error = host.dock.approval(None, Some("x")).unwrap_err();
    assert!(matches!(error, Error::Approval(_)), "{error}");
}

#[tokio::test]
async fn damaged_metadata_still_serves() {
    let host = Host::new();
    host.set_focus();
    let whole = bytes(host.get(FRAME).await).await;
    host.data
        .write_slot_file(&desk(), "frame.json", b"\xff")
        .unwrap();
    let response = host.get(FRAME).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.headers().get("x-inkslate-rendered-at").is_none());
    assert_eq!(bytes(response).await, whole);
    assert_eq!(host.dock.status(None).unwrap().problems.len(), 1);
}

#[tokio::test]
async fn older_counter_taken_over() {
    let host = Host::new();
    host.ask();
    let mut held: serde_json::Value = host
        .data
        .read_slot_json(&desk(), "approval.json")
        .unwrap()
        .unwrap();
    assert!(held.get("count").is_none());
    held["count"] = 41.into();
    host.data
        .write_slot_json(&desk(), "approval.json", &held)
        .unwrap();
    host.data.remove_slot_file(&desk(), "count.json").unwrap();

    assert_eq!(host.mark().await.1, 41);
    host.dock.withdraw(None, None).unwrap();
    let id = host.ask();
    assert_eq!(host.mark().await, (id.clone(), 41));
    let old = host.send(host.press(&id, "approve", 41)).await;
    assert_eq!(old.status(), StatusCode::CONFLICT);
    let new = host.send(host.press(&id, "approve", 42)).await;
    assert_eq!(new.status(), StatusCode::OK);
}

#[tokio::test]
async fn damaged_counter_goes_on() {
    let host = Host::new();
    let id = host.ask();
    host.data
        .write_slot_file(&desk(), "count.json", b"{")
        .unwrap();
    let (_, count) = host.mark().await;
    assert!(count > 1_700_000_000, "{count}");
    assert_eq!(host.mark().await.1, count, "it is settled once");
    let taken = host.send(host.press(&id, "approve", count + 1)).await;
    assert_eq!(taken.status(), StatusCode::OK);
}

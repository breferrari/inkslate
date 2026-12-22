//! `inkslate set-layout`, `inkslate set-image` and `inkslate serve`, run as the
//! real binary.

mod common;

use std::fs;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Output, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use common::Sandbox;

const PAYLOAD: &str = r#"{
    "up_next": { "title": "Release review", "detail": "22:00 · 25 min" },
    "feeds": [{ "name": "ci-runner", "detail": "main green", "badge": "OK" }]
}"#;

const CHART: &[u8] = include_bytes!("../../../testdata/chart-480x800.bmp");
const PNG: &[u8] = include_bytes!("../../../testdata/gradient-96x64.png");

impl Sandbox {
    fn with_desk() -> (Self, String) {
        let sandbox = Self::new();
        let token = sandbox.add("desk", "xteink-x4-pro");
        (sandbox, token)
    }

    fn payload_file(&self, text: &str) -> PathBuf {
        let path = self.data.path().join("payload.json");
        fs::write(&path, text).unwrap();
        path
    }

    fn set_command(&self, payload: &str) -> Output {
        let path = self.payload_file(payload);
        self.run(&["set-layout", "command", "--payload", path.to_str().unwrap()])
    }

    fn frame_slot(&self) -> PathBuf {
        self.data.path().join("frames").join("desk")
    }
}

struct Server {
    child: Child,
    port: u16,
}

impl Server {
    fn start(sandbox: &Sandbox) -> Self {
        let port = free_port();
        let child = sandbox
            .command(&["serve", "--port", &port.to_string()])
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let server = Self { child, port };
        server.wait_until_listening();
        server
    }

    fn wait_until_listening(&self) {
        let deadline = Instant::now() + Duration::from_secs(20);
        while TcpStream::connect(self.address()).is_err() {
            assert!(Instant::now() < deadline, "the server did not start");
            sleep(Duration::from_millis(50));
        }
    }

    fn address(&self) -> SocketAddr {
        SocketAddr::from((Ipv4Addr::LOCALHOST, self.port))
    }

    /// Sends one request and returns the status code and the body.
    fn get(&self, path: &str, token: Option<&str>) -> (u16, Vec<u8>) {
        let mut stream = TcpStream::connect(self.address()).unwrap();
        let authorization =
            token.map_or(String::new(), |t| format!("Authorization: Bearer {t}\r\n"));
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: localhost\r\n{authorization}Connection: close\r\n\r\n"
        )
        .unwrap();
        let mut response = Vec::new();
        stream.read_to_end(&mut response).unwrap();

        let split = response.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
        let head = String::from_utf8_lossy(&response[..split]).into_owned();
        let status = head.split(' ').nth(1).unwrap().parse().unwrap();
        (status, response[split + 4..].to_vec())
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn free_port() -> u16 {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.local_addr().unwrap().port()
}

fn read(path: &Path) -> Vec<u8> {
    fs::read(path).unwrap()
}

#[test]
fn set_layout_stores_frame() {
    let (sandbox, _) = Sandbox::with_desk();
    let output = sandbox.set_command(PAYLOAD);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.starts_with("Rendered command for desk: 480x800, hash "));

    assert_eq!(read(&sandbox.frame_slot().join("frame.bmp")).len(), 96_070);
    let meta = String::from_utf8(read(&sandbox.frame_slot().join("frame.json"))).unwrap();
    assert!(meta.contains("\"layout\": \"command\""));
    assert!(meta.contains("\"show_stamp\": true"));
}

#[test]
fn mono_and_chart() {
    let (sandbox, _) = Sandbox::with_desk();
    let payload = sandbox.payload_file(PAYLOAD);
    let payload = payload.to_str().unwrap();
    let frame = sandbox.frame_slot().join("frame.bmp");
    let meta = sandbox.frame_slot().join("frame.json");

    let output = sandbox.run(&[
        "set-layout",
        "command",
        "--payload",
        payload,
        "--mode",
        "mono1",
    ]);
    assert!(output.status.success());
    assert_eq!(read(&frame).len(), 48_062);
    assert!(
        String::from_utf8(read(&meta))
            .unwrap()
            .contains("\"mode\": \"mono1\"")
    );

    let output = sandbox.run(&["set-chart"]);
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .starts_with("Rendered chart for desk")
    );
    assert_eq!(read(&frame), CHART);

    let output = sandbox.run(&[
        "set-layout",
        "command",
        "--payload",
        payload,
        "--mode",
        "gray16",
    ]);
    assert!(!output.status.success());
}

#[test]
fn bad_payload_rejected() {
    let (sandbox, _) = Sandbox::with_desk();
    for payload in [
        "not json",
        r#"{ "clock": "21:42" }"#,
        r#"{ "feeds": [{}] }"#,
    ] {
        let output = sandbox.set_command(payload);
        assert!(!output.status.success(), "{payload}");
        assert!(String::from_utf8_lossy(&output.stderr).contains("cannot use "));
    }
    assert!(!sandbox.frame_slot().exists());
}

#[test]
fn set_layout_needs_a_device() {
    let sandbox = Sandbox {
        data: tempfile::tempdir().unwrap(),
    };
    let output = sandbox.set_command(PAYLOAD);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("no device is registered"));
}

#[test]
fn set_image_stores_frame() {
    let (sandbox, _) = Sandbox::with_desk();
    let image = sandbox.data.path().join("art.png");
    fs::write(&image, PNG).unwrap();

    let output = sandbox.run(&[
        "set-image",
        image.to_str().unwrap(),
        "--presentation",
        "captioned",
        "--title",
        "Gradient",
        "--fit",
        "contain",
    ]);
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.contains("Rendered image for desk: 480x800"),
        "{stdout}"
    );
    assert_eq!(
        fs::read(sandbox.frame_slot().join("frame.bmp"))
            .unwrap()
            .len(),
        96_070
    );
}

#[test]
fn set_image_rejects_bad_files() {
    let (sandbox, _) = Sandbox::with_desk();
    let text = sandbox.data.path().join("notes.txt");
    fs::write(&text, "not an image").unwrap();
    let missing = sandbox.data.path().join("missing.png");

    for path in [&text, &missing] {
        let output = sandbox.run(&["set-image", path.to_str().unwrap()]);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).starts_with("error: cannot "));
    }
    assert!(!sandbox.frame_slot().join("frame.bmp").exists());
}

#[test]
fn serve_hands_out_frame() {
    let (sandbox, token) = Sandbox::with_desk();
    assert!(sandbox.set_command(PAYLOAD).status.success());
    let server = Server::start(&sandbox);

    let (status, body) = server.get("/d/desk/frame.bmp", Some(&token));
    assert_eq!(status, 200);
    assert_eq!(body, read(&sandbox.frame_slot().join("frame.bmp")));

    assert_eq!(server.get("/d/desk/frame.bmp", None).0, 401);
    assert_eq!(server.get("/d/desk/frame.bmp", Some("wrong")).0, 401);
    assert_eq!(server.get("/", Some(&token)).0, 404);
}

#[test]
fn status_follows_the_frame() {
    let (sandbox, token) = Sandbox::with_desk();
    let status = |sandbox: &Sandbox| {
        let output = sandbox.run(&["status"]);
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout).unwrap()
    };

    let empty = status(&sandbox);
    assert!(
        empty.starts_with("desk (xteink-x4-pro, panel ssd1677, portrait, primary)"),
        "{empty}"
    );
    assert!(empty.contains("the placeholder") && empty.contains("Last pull: never"));
    assert!(!empty.contains(&token));

    assert!(sandbox.set_command(PAYLOAD).status.success());
    let set = status(&sandbox);
    assert!(set.contains("Next sleep shows: command, 480x800"), "{set}");

    let server = Server::start(&sandbox);
    let (code, _) = server.get("/d/desk/frame.bmp", Some(&token));
    assert_eq!(code, 200);
    let pulled = status(&sandbox);
    assert!(pulled.contains(", frame "), "{pulled}");
    assert!(!pulled.contains("has not pulled"));
    let (code, _) = server.get("/d/desk/screen", Some(&token));
    assert_eq!(code, 200);
    let looked = status(&sandbox);
    assert!(looked.contains("Last screen: "), "{looked}");
    assert!(!looked.contains("has not pulled"), "{looked}");

    assert!(
        sandbox
            .set_command(&PAYLOAD.replace("Release review", "Standup"))
            .status
            .success()
    );
    server.get("/d/desk/screen", Some(&token));
    assert!(status(&sandbox).contains("has not pulled the current frame yet"));
    fs::write(sandbox.frame_slot().join("frame.json"), "{").unwrap();
    let damaged = status(&sandbox);
    assert!(damaged.contains("Damaged: "), "{damaged}");
    assert!(!damaged.contains("the placeholder"), "{damaged}");
    assert!(
        !sandbox
            .run(&["status", "--device", "nope"])
            .status
            .success()
    );
}

#[test]
fn playlist_commands() {
    let (sandbox, _) = Sandbox::with_desk();
    let ok = |args: &[&str]| {
        let output = sandbox.run(args);
        assert!(output.status.success(), "{args:?}: {output:?}");
        String::from_utf8(output.stdout).unwrap()
    };
    assert!(ok(&["playlist", "show"]).contains("No playlist is set."));
    assert!(!sandbox.run(&["playlist", "advance"]).status.success());

    let file = sandbox.payload_file(
        r#"{ "interval_seconds": 300, "entries": [
            { "layout": "focus", "payload": { "session": "Deep work", "target": "Ship it" } },
            { "layout": "command", "payload": { "feeds": [] } }
        ] }"#,
    );
    let set = ok(&["playlist", "set", file.to_str().unwrap()]);
    assert!(set.contains("2 entries, 300 seconds each"), "{set}");
    assert!(
        set.contains("> 1. focus") && set.contains("  2. command"),
        "{set}"
    );

    let advanced = ok(&["playlist", "advance"]);
    assert!(advanced.contains("> 2. command"), "{advanced}");
    let status = ok(&["status"]);
    assert!(status.contains("Next sleep shows: command"), "{status}");
    assert!(status.contains("Playlist: entry 2 of 2"), "{status}");

    assert!(ok(&["playlist", "clear"]).contains("Playlist removed"));
    assert!(!ok(&["status"]).contains("Playlist:"));

    let bad = sandbox.payload_file(r#"{ "interval_seconds": 5, "entries": [] }"#);
    assert!(
        !sandbox
            .run(&["playlist", "set", bad.to_str().unwrap()])
            .status
            .success()
    );
}

#[test]
fn deck_commands() {
    let (sandbox, token) = Sandbox::with_desk();
    let ok = |args: &[&str]| {
        let output = sandbox.run(args);
        assert!(output.status.success(), "{args:?}: {output:?}");
        String::from_utf8(output.stdout).unwrap()
    };
    assert!(ok(&["deck", "show"]).contains("No deck is set."));
    assert!(!ok(&["status"]).contains("Deck:"));

    let file = sandbox.payload_file(
        r#"{ "pages": [
            { "name": "Today", "layout": "command", "payload": { "feeds": [] } },
            { "layout": "focus", "payload": { "session": "Deep work", "target": "Ship it" } }
        ] }"#,
    );
    let set = ok(&["deck", "set", file.to_str().unwrap()]);
    assert!(
        set.contains("Deck for desk: 2 pages after its screen"),
        "{set}"
    );
    assert!(
        set.contains("2. TODAY (command)") && set.contains("3. focus"),
        "{set}"
    );
    assert_eq!(ok(&["deck", "show"]), set);
    assert!(ok(&["status"]).contains("Deck: 2 pages after its screen"));

    let server = Server::start(&sandbox);
    let (code, body) = server.get("/d/desk/screen?deck", Some(&token));
    assert_eq!((code, body.len()), (200, 2048));

    let bad = sandbox.payload_file(r#"{ "pages": [{ "layout": "image", "file_path": "a.png" }] }"#);
    let refused = sandbox.run(&["deck", "set", bad.to_str().unwrap()]);
    assert!(!refused.status.success());
    assert_eq!(ok(&["deck", "show"]), set);

    assert!(ok(&["deck", "clear"]).contains("Deck removed."));
    assert!(ok(&["deck", "clear"]).contains("No deck is set."));
}

#[test]
fn serve_reports_taken_port() {
    let (sandbox, _) = Sandbox::with_desk();
    let holder = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = holder.local_addr().unwrap().port().to_string();
    let output = sandbox.run(&["serve", "--port", &port]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("cannot listen on 127.0.0.1"));
}

#[test]
fn one_host_for_a_folder() {
    let (sandbox, _) = Sandbox::with_desk();
    let mut first = Server::start(&sandbox);
    let refused = sandbox.run(&["serve", "--port", "0"]);
    assert!(!refused.status.success());
    let reason = String::from_utf8_lossy(&refused.stderr);
    assert!(
        reason.contains("another inkslate serve already uses"),
        "{reason}"
    );

    first.child.kill().unwrap();
    first.child.wait().unwrap();
    Server::start(&sandbox);
}

//! Playlists: setting, advancing, the scheduler tick, and what a pull leaves alone.

mod common;

use std::fs;

use common::{Host, PNG_BASE64};

use inkslate_core::{DeviceId, hex};
use inkslate_render::{Layout, Output};
use inkslate_server::{Error, MAX_ENTRIES, PlaylistRequest};
use sha2::{Digest, Sha256};

impl Host {
    fn slot(&self, name: &str) -> std::path::PathBuf {
        self.data.root().join("frames").join("desk").join(name)
    }

    fn make_due(&self) {
        let path = self.slot("playlist.json");
        let mut state: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        state["next_at"] = "2020-01-01T00:00:00Z".into();
        fs::write(&path, serde_json::to_vec(&state).unwrap()).unwrap();
    }

    fn layout(&self) -> String {
        self.dock.status(None).unwrap().frame.unwrap().layout
    }
}

fn host() -> Host {
    Host::with(&[("desk", "xteink-x4-pro"), ("shelf", "xteink-x4-pro")])
}

fn request(json: &str) -> PlaylistRequest {
    serde_json::from_str(json).unwrap()
}

fn three_entries() -> PlaylistRequest {
    request(&format!(
        r#"{{
            "interval_seconds": 600,
            "entries": [
                {{ "layout": "focus", "payload": {{ "session": "Deep work", "target": "Write tests" }} }},
                {{ "layout": "image", "file_path": "art.png", "presentation": "captioned", "title": "Art" }},
                {{ "layout": "image", "image_base64": "{PNG_BASE64}", "media_type": "image/png", "show_stamp": true }}
            ]
        }}"#
    ))
}

#[test]
fn set_shows_the_first_entry() {
    let host = host();
    let playlist = host.dock.set_playlist(None, &three_entries()).unwrap();

    assert_eq!(playlist.index, 0);
    assert_eq!(playlist.entries, ["focus", "image", "image"]);
    assert_eq!(playlist.interval_seconds, 600);
    assert_eq!(playlist.frame.unwrap().layout, "focus");
    assert!(host.slot("playlist-2.img").exists(), "inline image is kept");
    assert_eq!(host.dock.playlist(None).unwrap().unwrap().index, 0);
}

#[test]
fn advance_wraps_around() {
    let host = host();
    host.dock.set_playlist(None, &three_entries()).unwrap();

    let second = host.dock.advance_playlist(None).unwrap();
    assert_eq!((second.index, host.layout().as_str()), (1, "image"));
    let third = host.dock.advance_playlist(None).unwrap();
    assert_eq!(third.index, 2);
    assert!(third.frame.unwrap().show_stamp);
    let first = host.dock.advance_playlist(None).unwrap();
    assert_eq!((first.index, host.layout().as_str()), (0, "focus"));
}

#[test]
fn stamp_stays_at_the_set_time() {
    let host = host();
    let set = host.dock.set_playlist(None, &three_entries()).unwrap();
    let set_at = set.frame.unwrap().data_updated_at;

    host.dock.advance_playlist(None).unwrap();
    host.dock.advance_playlist(None).unwrap();
    let back = host.dock.advance_playlist(None).unwrap().frame.unwrap();
    assert_eq!(back.data_updated_at, set_at);
}

#[test]
fn tick_moves_only_what_is_due() {
    let host = host();
    host.dock.set_playlist(None, &three_entries()).unwrap();
    assert!(host.dock.tick().unwrap().is_empty(), "not due yet");

    host.make_due();
    let ticks = host.dock.tick().unwrap();
    assert_eq!(ticks.len(), 1);
    assert_eq!(ticks[0].device_id.as_str(), "desk");
    assert_eq!(ticks[0].outcome.as_ref().unwrap().layout, "image");
    assert_eq!(host.dock.playlist(None).unwrap().unwrap().index, 1);

    assert!(
        host.dock.tick().unwrap().is_empty(),
        "moved once, not again"
    );
}

#[test]
fn broken_entry_does_not_stall() {
    let host = host();
    host.dock.set_playlist(None, &three_entries()).unwrap();
    fs::remove_file(host.data.media_dir().join("art.png")).unwrap();

    let error = host.dock.advance_playlist(None).unwrap_err();
    assert!(matches!(error, Error::Image(_)));
    assert_eq!(host.layout(), "focus", "the last good frame stays");

    let next = host.dock.advance_playlist(None).unwrap();
    assert_eq!(next.index, 2);
}

#[test]
fn bad_requests_change_nothing() {
    let host = host();
    host.dock.set_playlist(None, &three_entries()).unwrap();

    let focus = r#"{ "layout": "focus", "payload": { "session": "s", "target": "t" } }"#;
    let too_many = vec![focus; MAX_ENTRIES + 1].join(",");
    let cases = [
        format!(r#"{{ "interval_seconds": 59, "entries": [{focus}] }}"#),
        r#"{ "interval_seconds": 600, "entries": [] }"#.to_owned(),
        format!(r#"{{ "interval_seconds": 600, "entries": [{too_many}] }}"#),
        format!(
            r#"{{ "interval_seconds": 600, "entries": [{focus},
                {{ "layout": "image", "file_path": "../devices.json" }}] }}"#
        ),
    ];
    for json in cases {
        assert!(
            host.dock.set_playlist(None, &request(&json)).is_err(),
            "{json}"
        );
    }
    let kept = host.dock.playlist(None).unwrap().unwrap();
    assert_eq!(kept.entries, ["focus", "image", "image"]);
}

#[test]
fn malformed_entries_do_not_parse() {
    let cases = [
        r#"{ "layout": "nope", "payload": {} }"#,
        r#"{ "layout": "focus", "payload": { "session": "s", "target": "t" }, "mode": "mono1" }"#,
        r#"{ "layout": "image" }"#,
        r#"{ "layout": "image", "file_path": "a.png", "image_base64": "aGk=", "media_type": "image/png" }"#,
        r#"{ "layout": "image", "image_base64": "aGk=" }"#,
        r#"{ "layout": "image", "image_base64": "aGk=", "media_type": "image/gif" }"#,
        r#"{ "layout": "image", "file_path": "a.png", "url": "https://example.com/a.png" }"#,
    ];
    for entry in cases {
        let json = format!(r#"{{ "interval_seconds": 600, "entries": [{entry}] }}"#);
        assert!(
            serde_json::from_str::<PlaylistRequest>(&json).is_err(),
            "{entry}"
        );
    }
}

#[test]
fn direct_set_ends_the_playlist() {
    let host = host();
    host.dock.set_playlist(None, &three_entries()).unwrap();
    let bad: Layout =
        serde_json::from_str(r#"{"layout":"focus","payload":{"session":"s","target":"t","sessions":{"done":9,"total":4}}}"#).unwrap();
    assert!(host.dock.set_layout(None, bad, Output::default()).is_err());
    assert!(
        host.dock.playlist(None).unwrap().is_some(),
        "a failed set keeps it"
    );

    let focus: Layout = serde_json::from_str(
        r#"{"layout":"focus","payload":{"session":"Deep work","target":"Hold"}}"#,
    )
    .unwrap();
    host.dock
        .set_layout(None, focus, Output::default())
        .unwrap();
    assert!(host.dock.playlist(None).unwrap().is_none());
    assert!(!host.slot("playlist.json").exists());
    assert!(host.dock.tick().unwrap().is_empty());
    assert_eq!(host.layout(), "focus");

    let shelf = DeviceId::new("shelf").unwrap();
    host.dock
        .set_playlist(Some(&shelf), &three_entries())
        .unwrap();
    host.dock.set_chart(None).unwrap();
    assert!(
        host.dock.playlist(Some(&shelf)).unwrap().is_some(),
        "other readers keep theirs"
    );
}

#[test]
fn clear_keeps_the_frame() {
    let host = host();
    host.dock.set_playlist(None, &three_entries()).unwrap();

    assert!(host.dock.clear_playlist(None).unwrap());
    assert!(!host.dock.clear_playlist(None).unwrap());
    assert!(host.dock.playlist(None).unwrap().is_none());
    assert!(!host.slot("playlist-2.img").exists());
    assert_eq!(host.layout(), "focus");
    assert!(matches!(
        host.dock.advance_playlist(None).unwrap_err(),
        Error::Playlist(_)
    ));
}

#[test]
fn playlists_are_per_device() {
    let host = host();
    let shelf = DeviceId::new("shelf").unwrap();
    host.dock
        .set_playlist(Some(&shelf), &three_entries())
        .unwrap();

    assert!(host.dock.playlist(None).unwrap().is_none());
    assert_eq!(
        host.dock
            .status(Some(&shelf))
            .unwrap()
            .playlist
            .unwrap()
            .index,
        0
    );
    assert!(host.dock.status(None).unwrap().frame.is_none());
}

#[test]
fn concurrent_sets_leave_one_result() {
    let host = host();
    let direct = r#"{ "layout": "focus", "payload": { "session": "Direct", "target": "x" } }"#;
    std::thread::scope(|scope| {
        for index in 0..6 {
            let dock = &host.dock;
            scope.spawn(move || {
                if index % 2 == 0 {
                    dock.set_playlist(None, &three_entries()).unwrap();
                } else {
                    let layout: Layout = serde_json::from_str(direct).unwrap();
                    dock.set_layout(None, layout, Output::default()).unwrap();
                }
            });
        }
    });
    let status = host.dock.status(None).unwrap();
    let frame = fs::read(host.slot("frame.bmp")).unwrap();
    assert_eq!(status.frame.unwrap().hash, hex(&Sha256::digest(&frame)));
    let screen = fs::read_to_string(host.slot("screen.txt")).unwrap();
    assert_eq!(screen.contains("Direct"), status.playlist.is_none());
}

#[test]
fn damaged_playlist_reported() {
    let host = host();
    host.dock.set_playlist(None, &three_entries()).unwrap();
    fs::write(host.slot("playlist.json"), b"{}\n}").unwrap();

    let status = host.dock.status(None).unwrap();
    assert!(status.playlist.is_none());
    assert_eq!(status.frame.unwrap().layout, "focus");
    assert_eq!(status.problems.len(), 1);
    assert!(
        status.problems[0].contains("playlist.json"),
        "{:?}",
        status.problems
    );
}

#[test]
fn damaged_playlist_cleared() {
    let host = host();
    host.dock.set_playlist(None, &three_entries()).unwrap();
    fs::write(host.slot("playlist.json"), b"{").unwrap();

    assert!(host.dock.clear_playlist(None).unwrap());
    assert!(!host.slot("playlist.json").exists());
    assert!(!host.dock.clear_playlist(None).unwrap());
}

#[test]
fn damaged_metadata_keeps_the_playlist() {
    let host = host();
    host.dock.set_playlist(None, &three_entries()).unwrap();
    fs::write(host.slot("frame.json"), b"{").unwrap();

    let status = host.dock.status(None).unwrap();
    assert!(status.frame.is_none());
    assert_eq!(status.playlist.unwrap().entries.len(), 3);
    assert_eq!(status.problems.len(), 1, "{:?}", status.problems);
}

#[test]
fn no_playlist_reads_no_metadata() {
    let host = host();
    host.dock.set_chart(None).unwrap();
    fs::write(host.slot("frame.json"), b"{").unwrap();
    assert!(host.dock.playlist(None).unwrap().is_none());
}

#[test]
fn frame_for_a_changed_reader_refused() {
    let host = host();
    let desk = DeviceId::new("desk").unwrap();
    let lock = host.data.lock_slot(&desk).unwrap();
    let set = std::thread::scope(|scope| {
        let set = scope.spawn(|| host.dock.set_playlist(None, &three_entries()));
        // Longer than the render, so the change lands during the wait.
        std::thread::sleep(std::time::Duration::from_secs(2));
        let mut devices = host.dock.devices().unwrap();
        devices
            .set_gray_levels(&desk, Some([0, 50, 130, 255]))
            .unwrap();
        devices.save(&host.data.devices_file()).unwrap();
        drop(lock);
        set.join().unwrap()
    });
    assert!(set.unwrap_err().to_string().contains("changed"));
    assert!(host.dock.status(None).unwrap().frame.is_none());
}

#[test]
fn reads_wait_for_a_publish() {
    let host = host();
    let desk = DeviceId::new("desk").unwrap();
    host.dock.set_playlist(None, &three_entries()).unwrap();
    let mut meta = host.data.read_frame_meta(&desk).unwrap().unwrap();
    meta.hash = hex(&Sha256::digest(b"next frame"));

    let lock = host.data.lock_slot(&desk).unwrap();
    host.data.write_frame(&desk, b"next frame").unwrap();
    let (status, playlist) = std::thread::scope(|scope| {
        let status = scope.spawn(|| host.dock.status(None).unwrap());
        let playlist = scope.spawn(|| host.dock.playlist(None).unwrap().unwrap());
        // Long enough for both to read, if they did not wait.
        std::thread::sleep(std::time::Duration::from_millis(500));
        host.data.write_frame_meta(&meta).unwrap();
        drop(lock);
        (status.join().unwrap(), playlist.join().unwrap())
    });
    assert_eq!(status.problems, Vec::<String>::new());
    assert_eq!(status.frame.as_ref(), Some(&meta));
    assert_eq!(playlist.frame, Some(meta));
}

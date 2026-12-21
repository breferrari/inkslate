//! The frame a reader sleeps on while an approval waits, through the public API.

mod common;

use std::ops::Range;

use common::{RENDERER, count, plain_target};

use inkslate_core::{Approval, NewApproval, ProfileRegistry, Size};
use inkslate_render::{Canvas, encoded_len};

const SIZES: [Size; 4] = [
    Size::new(480, 800),
    Size::new(800, 480),
    Size::new(552, 768),
    Size::new(768, 552),
];

fn approval() -> Approval {
    let new = NewApproval {
        asker: "deploy-bot".into(),
        question: "Ship build 412 to production?".into(),
        context: "All checks passed on main".into(),
        facts: vec![
            ("Branch".into(), "main".into()),
            ("Checks".into(), "14 passed".into()),
            ("Files".into(), "3 changed".into()),
        ],
        changes: vec!["- retries: 3".into(), "+ retries: 5".into()],
        limit_secs: None,
    };
    Approval::new("9f2c41d07a3be518", new, 0).unwrap()
}

fn compose(approval: &Approval, size: Size) -> Canvas {
    RENDERER.compose_waiting(approval, "14:10", size)
}

fn ink(canvas: &Canvas, x: Range<u32>, y: Range<u32>) -> usize {
    count(canvas, x, y, |gray| gray == 0)
}

#[test]
fn every_size_encodes() {
    for size in SIZES {
        let target = plain_target(size);
        let frame = RENDERER.waiting(&approval(), "14:10", &target).unwrap();
        assert_eq!(frame.bmp.len(), encoded_len(size.width, size.height));
    }
}

#[test]
fn band_and_request_drawn() {
    for size in SIZES {
        let canvas = compose(&approval(), size);
        let band = ink(&canvas, 0..size.width, 0..40);
        assert!(band > (size.width as usize * 40) / 2, "{size:?}");
        let body = ink(&canvas, 0..size.width, 60..size.height);
        assert!(body > 2_000, "{size:?}");
    }
}

#[test]
fn instruction_always_drawn() {
    let words = |count: usize| "word ".repeat(count)[..count].trim().to_owned();
    let new = NewApproval {
        asker: words(24),
        question: words(80),
        context: words(96),
        facts: vec![(words(16), words(32)); 3],
        changes: vec![words(48); 3],
        limit_secs: None,
    };
    let largest = Approval::new("9f2c41d07a3be518", new, 0).unwrap();
    for profile in ProfileRegistry::builtin().unwrap().iter() {
        for size in [
            profile.orientations.portrait,
            profile.orientations.landscape,
        ] {
            let canvas = compose(&largest, size);
            let left = 0..size.width / 2;
            let rule = (0..size.height)
                .rev()
                .find(|&y| ink(&canvas, left.clone(), y..y + 1) > size.width as usize * 2 / 5)
                .unwrap();
            let under = ink(&canvas, left, rule + 1..size.height);
            assert!(under > 200, "{} {size}: {under}", profile.id);
        }
    }
}

#[test]
fn no_gray_fill() {
    for size in SIZES {
        let canvas = compose(&approval(), size);
        for level in [85, 170] {
            let filled = (0..size.height)
                .flat_map(|y| (0..size.width).map(move |x| (x, y)))
                .filter(|&(x, y)| canvas.gray_at(x, y) == Some(level))
                .count();
            assert!(filled < 500, "{size:?} has {filled} pixels of {level}");
        }
    }
}

#[test]
fn bare_request_drawn() {
    let new = NewApproval {
        asker: "deploy-bot".into(),
        question: "Ship it?".into(),
        ..NewApproval::default()
    };
    let bare = Approval::new("9f2c41d07a3be518", new, 0).unwrap();
    for size in SIZES {
        let full = compose(&approval(), size);
        let canvas = compose(&bare, size);
        let all = |canvas: &Canvas| ink(canvas, 0..size.width, 60..size.height);
        assert!(all(&canvas) > 1_000, "{size:?}");
        assert!(all(&canvas) < all(&full), "{size:?}");
    }
}

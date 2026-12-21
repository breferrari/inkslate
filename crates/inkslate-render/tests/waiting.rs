//! The frame a reader sleeps on while an approval waits, through the public API.

use inkslate_core::{Approval, EVEN_LEVELS, NewApproval, Size};
use inkslate_render::{Canvas, Renderer, Rotation, Target, encoded_len};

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
    Renderer::new()
        .unwrap()
        .compose_waiting(approval, "14:10", size)
}

fn ink(canvas: &Canvas, x: std::ops::Range<u32>, y: std::ops::Range<u32>) -> usize {
    y.flat_map(|y| x.clone().map(move |x| (x, y)))
        .filter(|&(x, y)| canvas.gray_at(x, y) == Some(0))
        .count()
}

#[test]
fn every_size_encodes() {
    let renderer = Renderer::new().unwrap();
    for size in SIZES {
        let target = Target {
            layout_size: size,
            served_size: size,
            rotation: Rotation::None,
            levels: EVEN_LEVELS,
        };
        let frame = renderer.waiting(&approval(), "14:10", &target).unwrap();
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

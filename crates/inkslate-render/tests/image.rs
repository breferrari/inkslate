//! Image decoding and the image frame, through the public API.

mod common;

use common::{RENDERER, histogram, plain_target};

use inkslate_core::{EVEN_LEVELS, GrayLevels, Size};
use inkslate_render::{
    Canvas, Dither, Error, Fit, ImageContent, Mode, Output, Picture, Presentation, Target,
    encoded_len_1bit,
};

const PNG: &[u8] = include_bytes!("../../../testdata/gradient-96x64.png");
const JPEG: &[u8] = include_bytes!("../../../testdata/gradient-96x64.jpg");
const BMP: &[u8] = include_bytes!("../../../testdata/bands-480x800.bmp");
const CHART: &[u8] = include_bytes!("../../../testdata/chart-480x800.bmp");

const PORTRAIT: Size = Size::new(480, 800);

fn content(presentation: Presentation) -> ImageContent {
    ImageContent {
        picture: Picture::decode(PNG).unwrap(),
        fit: Fit::Cover,
        presentation,
        title: Some("Alpine ridge".into()),
        caption: Some("Generated on the host".into()),
        stamp: None,
    }
}

fn compose(content: &ImageContent, size: Size) -> Canvas {
    RENDERER.compose_image(content, size)
}

fn target(levels: GrayLevels) -> Target {
    Target {
        levels,
        ..plain_target(PORTRAIT)
    }
}

fn mean(canvas: &Canvas, x: std::ops::Range<u32>, y: std::ops::Range<u32>) -> u32 {
    let area = (x.len() * y.len()) as u32;
    let sum: u32 = y
        .flat_map(|y| x.clone().map(move |x| (x, y)))
        .map(|(x, y)| u32::from(canvas.gray_at(x, y).unwrap()))
        .sum();
    sum / area
}

#[test]
fn decodes_each_format() {
    assert_eq!(Picture::decode(PNG).unwrap().size(), Size::new(96, 64));
    assert_eq!(Picture::decode(JPEG).unwrap().size(), Size::new(96, 64));
    assert_eq!(Picture::decode(BMP).unwrap().size(), PORTRAIT);
}

#[test]
fn camera_orientation_applied() {
    // An Exif block whose one entry, tag 0x0112, says to turn a quarter turn.
    let exif = b"\xFF\xE1\x00\x22Exif\0\0MM\0\x2A\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";
    let photo = [&JPEG[..2], exif, &JPEG[2..]].concat();
    assert_eq!(Picture::decode(&photo).unwrap().size(), Size::new(64, 96));
}

#[test]
fn rejects_what_is_not_an_image() {
    let truncated = &PNG[..PNG.len() / 2];
    for bytes in [&b"<svg></svg>"[..], b"", truncated] {
        assert!(matches!(Picture::decode(bytes), Err(Error::Decode(_))));
    }
}

#[test]
fn gallery_is_edge_to_edge() {
    let canvas = compose(&content(Presentation::Gallery), PORTRAIT);
    assert!(
        mean(&canvas, 0..40, 0..800) < 110,
        "dark side of the gradient"
    );
    assert!(mean(&canvas, 440..480, 0..800) > 150, "light side");
    let top = mean(&canvas, 200..280, 0..20);
    let bottom = mean(&canvas, 200..280, 780..800);
    assert!(top.abs_diff(bottom) < 4, "no chrome at top or bottom");
}

#[test]
fn gallery_stamp_is_opt_in() {
    let mut content = content(Presentation::Gallery);
    let plain = compose(&content, PORTRAIT);
    content.stamp = Some("Dec 20 · 14:32".into());
    let stamped = compose(&content, PORTRAIT);

    assert_eq!(stamped.gray_at(4, 795), Some(255), "paper tab");
    assert_ne!(plain.gray_at(4, 795), Some(255));
    assert_eq!(stamped.gray_at(470, 795), plain.gray_at(470, 795));
}

#[test]
fn captioned_has_a_strip() {
    let canvas = compose(&content(Presentation::Captioned), PORTRAIT);
    assert_eq!(mean(&canvas, 0..480, 746..749), 0, "rule above the strip");
    assert!(mean(&canvas, 0..480, 752..800) > 200, "strip is paper");
    assert!(mean(&canvas, 18..180, 760..790) < 250, "title is drawn");
    assert!(mean(&canvas, 0..40, 0..740) < 110, "image above");
}

#[test]
fn framed_has_margin_and_border() {
    let canvas = compose(&content(Presentation::Framed), PORTRAIT);
    assert_eq!(mean(&canvas, 0..480, 0..28), 255, "top margin");
    assert_eq!(mean(&canvas, 0..28, 0..800), 255, "left margin");
    assert_eq!(mean(&canvas, 28..452, 28..31), 0, "border");
    assert!(mean(&canvas, 420..448, 100..700) > 150, "image inside");
}

#[test]
fn contain_leaves_paper() {
    let mut content = content(Presentation::Gallery);
    content.fit = Fit::Contain;
    let canvas = compose(&content, PORTRAIT);
    assert_eq!(mean(&canvas, 0..480, 0..200), 255, "above the picture");
    assert_eq!(mean(&canvas, 0..480, 600..800), 255, "below the picture");
    assert!(
        mean(&canvas, 0..40, 300..500) < 110,
        "picture spans the width"
    );
}

#[test]
fn every_size_renders() {
    let sizes = [
        PORTRAIT,
        Size::new(800, 480),
        Size::new(552, 768),
        Size::new(200, 200),
    ];
    for size in sizes {
        for presentation in [
            Presentation::Gallery,
            Presentation::Framed,
            Presentation::Captioned,
        ] {
            let mut content = content(presentation);
            content.stamp = Some("Dec 20 · 14:32".into());
            let canvas = RENDERER.compose_image(&content, size);
            assert_eq!(canvas.size(), size);
        }
    }
}

#[test]
fn image_is_dithered_to_panel_levels() {
    let content = content(Presentation::Gallery);

    let even = RENDERER
        .render_image(&content, &target(EVEN_LEVELS), Output::default())
        .unwrap();
    let counts = histogram(&even.bmp);
    assert!(counts[1] > 40_000 && counts[2] > 40_000, "{counts:?}");

    let dark_panel: GrayLevels = [0, 43, 125, 255];
    let uc8279 = RENDERER
        .render_image(&content, &target(dark_panel), Output::default())
        .unwrap();
    let shifted = histogram(&uc8279.bmp);
    assert!(shifted[3] > counts[3], "more paper to offset darker grays");
    assert_ne!(even.bmp, uc8279.bmp);

    let diffused = RENDERER
        .render_image(
            &content,
            &target(EVEN_LEVELS),
            Output {
                dither: Dither::FloydSteinberg,
                ..Output::default()
            },
        )
        .unwrap();
    assert_ne!(even.bmp, diffused.bmp);
}

#[test]
fn chart_matches_testdata() {
    let chart = RENDERER.chart(&target(EVEN_LEVELS)).unwrap();
    assert!(
        chart.bmp == CHART,
        "testdata/chart-480x800.bmp is out of date"
    );
    assert_eq!(histogram(&chart.bmp), [96_000; 4]);
}

#[test]
fn mono_image_is_one_bit() {
    let output = Output {
        mode: Mode::Mono1,
        dither: Dither::FloydSteinberg,
    };
    let frame = RENDERER
        .render_image(
            &content(Presentation::Gallery),
            &target(EVEN_LEVELS),
            output,
        )
        .unwrap();
    assert_eq!(frame.mode, Mode::Mono1);
    assert_eq!(frame.bmp.len(), encoded_len_1bit(480, 800));
    let paper: u32 = frame.bmp[62..].iter().map(|byte| byte.count_ones()).sum();
    assert!(
        (100_000..300_000).contains(&paper),
        "a mix of ink and paper: {paper}"
    );
}

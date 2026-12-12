//! Public circle coverage, geometry and source-over regressions.

use super::*;

fn trace() -> tracing::subscriber::DefaultGuard {
    tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    )
}

#[test]
fn continuous_circle_matches_independent_fractional_coverage() {
    let _trace = trace();
    let arrange = tracing::info_span!("arrange").entered();
    let mut framebuffer = Framebuffer::new(5, 5).expect("surface");
    // Independent circle chord integration at the 16 row midpoints.
    // For each y, intersect [cx - h, cx + h] with the pixel interval,
    // h = sqrt((r - dy)(r + dy)). Round the mean length times 255.
    let expected = [
        [0, 0, 0, 0, 0],
        [0, 58, 113, 9, 0],
        [0, 239, 255, 112, 0],
        [0, 170, 240, 58, 0],
        [0, 0, 0, 0, 0],
    ];
    drop(arrange);
    tracing::info_span!("act").in_scope(|| {
        fill_circle(&mut framebuffer, [2.25, 2.75], 1.25, Color::BLUE);
    });
    let _assert = tracing::info_span!("assert").entered();
    let alpha = framebuffer
        .pixels()
        .iter()
        .map(|pixel| pixel.to_be_bytes()[0]);
    assert!(alpha.clone().eq(expected.into_iter().flatten()));
    // For this disk, 333/106 < pi < 355/113 implies
    // 0 < 1254/255 - pi*(5/4)^2 < 1/100 square pixel.
    assert_eq!(alpha.map(u32::from).sum::<u32>(), 1254);
}

#[test]
fn negative_center_preserves_the_visible_chords() {
    let _trace = trace();
    let mut frame =
        tracing::info_span!("arrange").in_scope(|| Framebuffer::new(2, 2).expect("surface"));
    // Translate the independently integrated disk by (-2.5, -2).
    // Its right edge is exactly x=1, so the second column stays clear.
    tracing::info_span!("act").in_scope(|| {
        fill_circle(&mut frame, [-0.25, 0.75], 1.25, Color::BLUE);
    });
    let _assert = tracing::info_span!("assert").entered();
    assert_eq!(frame.get_pixel(0, 0).a, 239);
    assert_eq!(frame.get_pixel(0, 1).a, 170);
    assert_eq!(frame.get_pixel(1, 0), Color::TRANSPARENT);
    assert_eq!(frame.get_pixel(1, 1), Color::TRANSPARENT);
}

#[test]
fn integer_circle_matches_existing_fully_rounded_square() {
    let _trace = trace();
    for color in [Color::BLUE, Color::rgba(200, 40, 90, 137)] {
        let arrange = tracing::info_span!("arrange").entered();
        let mut circle = Framebuffer::new(8, 8).expect("surface");
        let mut square = Framebuffer::new(8, 8).expect("surface");
        drop(arrange);
        let act = tracing::info_span!("act").entered();
        fill_circle(&mut circle, [3.0, 4.0], 2.0, color);
        let rect = Rect::new(1, 2, 4, 4);
        fill_rect(&mut square, rect, CornerRadius::clamped(2, rect), color);
        drop(act);
        let _assert = tracing::info_span!("assert").entered();
        assert_eq!(circle.pixels(), square.pixels());
    }
}

#[test]
fn fractional_circle_respects_clip_and_single_source_over_composite() {
    let _trace = trace();
    let arrange = tracing::info_span!("arrange").entered();
    let mut full = Framebuffer::new(8, 8).expect("surface");
    let mut clipped = Framebuffer::new(8, 8).expect("surface");
    let color = Color::rgba(200, 40, 90, 137);
    let region = Rect::new(2, 2, 3, 3);
    drop(arrange);
    let act = tracing::info_span!("act").entered();
    fill_circle(&mut full, [3.5, 3.5], 2.25, color);
    clipped.render_clipped(region, |frame| {
        fill_circle(frame, [3.5, 3.5], 2.25, color);
    });
    drop(act);
    let _assert = tracing::info_span!("assert").entered();
    assert_eq!(full.get_pixel(3, 3), color);
    for y in 0..8 {
        for x in 0..8 {
            let expected = if region.contains(x, y) {
                full.get_pixel(x, y)
            } else {
                Color::TRANSPARENT
            };
            assert_eq!(clipped.get_pixel(x, y), expected);
            assert!(full.get_pixel(x, y).a <= color.a);
        }
    }
}

#[test]
fn invalid_or_offscreen_circles_leave_storage_unchanged() {
    let _trace = trace();
    let arrange = tracing::info_span!("arrange").entered();
    let mut framebuffer = Framebuffer::new(2, 2).expect("surface");
    let before = framebuffer.pixels().to_vec();
    drop(arrange);
    for (center, radius) in [
        ([0.0; 2], 0.0),
        ([0.0; 2], -1.0),
        ([0.0; 2], f64::INFINITY),
        ([0.0; 2], f64::MAX),
        ([f64::NAN, 0.0], 1.0),
        ([f64::MAX; 2], 1.0),
        ([-10.0; 2], 1.0),
        ([10.0; 2], 1.0),
        ([f64::from(i32::MAX); 2], f64::from_bits(1)),
    ] {
        tracing::info_span!("act", ?center, radius)
            .in_scope(|| fill_circle(&mut framebuffer, center, radius, Color::BLUE));
        let _assert = tracing::info_span!("assert").entered();
        assert_eq!(framebuffer.pixels(), before);
    }
}

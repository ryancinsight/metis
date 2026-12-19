//! Raster and placement equivalence on clipped paths.
use metis_platform::{Color, Framebuffer, RasterLine, Rect, draw_line, palette};
use metis_ui_lang::{PlacementObstacle, PlacementRegion};
fn trace() -> tracing::subscriber::DefaultGuard {
    tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    )
}

#[test]
fn clipped_pixels_are_a_crop_of_the_full_ordered_line() {
    let _trace = trace();
    let (mut full, mut crop) = tracing::info_span!("arrange").in_scope(|| {
        (
            Framebuffer::new(15, 15).expect("complete path"),
            Framebuffer::new(5, 5).expect("inner frame"),
        )
    });
    // Every endpoint lies in the larger surface. Translate the central
    // square to the origin and compare the exact ordered raster phase.
    let points = (-5..=9).flat_map(|y| (-5..=9).map(move |x| (x, y)));
    let offset = |(x, y)| (x + 5, y + 5);
    for start in points.clone() {
        let _act = tracing::info_span!("act", ?start).entered();
        for end in points.clone() {
            full.clear(Color::TRANSPARENT);
            crop.clear(Color::TRANSPARENT);
            draw_line(&mut full, offset(start), offset(end), palette::BLUE);
            draw_line(&mut crop, start, end, palette::BLUE);
            let visible = RasterLine::clipped(start, end, Rect::new(0, 0, 5, 5));
            let _assert = tracing::info_span!("assert", ?end).entered();
            for y in 0..5 {
                for x in 0..5 {
                    let expected = full.get_pixel(x + 5, y + 5);
                    assert_eq!(
                        crop.get_pixel(x, y),
                        expected,
                        "{start:?} -> {end:?}, ({x},{y})"
                    );
                    assert_eq!(
                        visible.is_some_and(|path| path.intersects(Rect::new(x, y, 1, 1))),
                        expected == palette::BLUE,
                        "{start:?} -> {end:?}, ({x},{y})"
                    );
                }
            }
        }
    }
    // The nearest minor offset at x=0 is 2^31 - 1. Clipping an
    // almost-diagonal line must retain the phase across the midpoint.
    let extreme = RasterLine::clipped(
        (i32::MIN, i32::MIN + 1),
        (i32::MAX, i32::MAX),
        Rect::new(-2, -2, 5, 5),
    )
    .expect("crossing");
    assert_eq!(
        extreme.source_endpoints(),
        ((i32::MIN, i32::MIN + 1), (i32::MAX, i32::MAX))
    );
    assert_eq!(extreme.endpoints(), ((-2, -1), (2, 2)));
    assert!(extreme.intersects(Rect::new(-1, 0, 1, 1)));
    assert!(!extreme.intersects(Rect::new(-3, -2, 1, 1)));
    let region = PlacementRegion::new(
        Rect::new(0, 0, 1, 1),
        Rect::new(-4, -4, 9, 9),
        &[PlacementObstacle::Line(extreme)],
    )
    .expect("region surrounding clipped line");
    assert!(region.contains((-3, -2)));
    assert!(!region.contains((-1, 0)));
    assert_eq!(region.count().expect("five exclusions"), 81 - 5);
}

#[test]
fn clipped_anchors_match_full_path_against_nonunit_glyphs() {
    let _trace = trace();
    let frame = Rect::new(0, 0, 4, 3);
    let points = (-4..=7).flat_map(|y| (-4..=7).map(move |x| (x, y)));
    for start in points.clone() {
        let _arrange = tracing::info_span!("arrange", ?start).entered();
        for end in points.clone() {
            let Some(line) = RasterLine::clipped(start, end, frame) else {
                continue;
            };
            let original = RasterLine::new(start, end);
            for (w, h) in [(1, 1), (2, 1), (1, 2), (3, 2)] {
                let region = tracing::info_span!("act", ?end, w, h).in_scope(|| {
                    PlacementRegion::new(
                        Rect::new(0, 0, w, h),
                        frame,
                        &[PlacementObstacle::Line(line)],
                    )
                    .expect("region")
                });
                let _assert = tracing::info_span!("assert").entered();
                let mut count = 0;
                for y in 0..=3 - h {
                    for x in 0..=4 - w {
                        let clear = !original.intersects(Rect::new(x, y, w, h));
                        assert_eq!(
                            region.contains((x, y)),
                            clear,
                            "{start:?} -> {end:?}, ({x},{y},{w},{h})"
                        );
                        count += u64::from(clear);
                    }
                }
                assert_eq!(region.count().expect("cardinality"), count);
            }
        }
    }
}

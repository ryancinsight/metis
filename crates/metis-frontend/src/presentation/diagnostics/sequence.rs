//! A manufactured scene with exact coverage, presentation costs and source-over colors.
use super::{
    cost::{Cause, Cost, Meter},
    pixel::{Effect, Unsupported, trace_pixel},
    tracing_guard,
};
use crate::{
    document::TrackedDocument,
    presentation::{RenderCache, render::BACKDROP, repaint},
};
use metis_platform::{Color, Damage, Framebuffer, Rect, rasterizer::CornerRadius};
use metis_ui_lang::{
    DisplayCommand, DisplayList, Edit, ImagePlacement, ImageSampling, LayoutViewport, RasterImage,
    compute_layout, parse_markup,
};
use tracing::info_span;

const BASE: Color = Color::rgb(16, 32, 48);
const MID: Color = Color::rgba(224, 16, 64, 128);
const TOP: Color = Color::rgba(32, 208, 96, 85);
const EDIT: Color = Color::rgba(176, 48, 208, 170);
const SCENE: &str = "<a style='height:100%;background:#102030'>\
    <b id='layer' style='margin:1px 0 0 2px;width:3px;height:2px;background:#e0104080'>\
    <c id='tint' style='width:2px;height:1px;background:#20d06055'/></b></a>";

/// Opaque destination, straight channels. The denominator 255 is odd, so
/// nearest is unique and adding 127 before integer division rounds exactly.
fn over(src: Color, dst: Color) -> Color {
    assert_eq!(dst.a, 255);
    let a = u16::from(src.a);
    let channel = |s, d| {
        let weighted = u16::from(s) * a + u16::from(d) * (255 - a);
        u8::try_from((weighted + 127) / 255).expect("convex combination")
    };
    Color::rgb(
        channel(src.r, dst.r),
        channel(src.g, dst.g),
        channel(src.b, dst.b),
    )
}

#[test]
fn retained_sequence_matches_fresh_layout_and_exact_composites() {
    let _guard = tracing_guard();
    let (mut doc, mut cache, mut meter, mut surface) = info_span!("arrange").in_scope(|| {
        (
            TrackedDocument::new(parse_markup(SCENE).expect("markup")),
            RenderCache::default(),
            Meter::default(),
            Framebuffer::new(8, 5).expect("surface"),
        )
    });
    let mut painted = None;
    let mut plane = vec![0; 8 * 5 * 4];
    // Background, two fills and two hit rectangles. A cache hit still copies
    // all five commands. The extra reserved focus slot is not copied.
    let spine = 5 * size_of::<DisplayCommand>();
    for (step, (x, tint, cause, area)) in [
        (2, TOP, Cause::Initial, 40),
        (2, TOP, Cause::Unchanged, 0),
        (2, EDIT, Cause::Document, 2),
        (2, EDIT, Cause::Unchanged, 0),
        (3, EDIT, Cause::Document, 8),  // overlapping old/new 3×2 boxes
        (7, EDIT, Cause::Document, 10), // [3,10) clipped to [3,8)
        (7, TOP, Cause::Document, 1),   // only one visible column
    ]
    .into_iter()
    .enumerate()
    {
        let viewport = LayoutViewport::new(8, 5);
        let (next, damage, reading) = info_span!("act", step).in_scope(|| {
            let edits = [
                doc.restyle("layer", |style| style.margin.left = x),
                doc.restyle("tint", |style| style.background_color = Some(tint)),
            ];
            assert!(!edits.contains(&Edit::Missing));
            assert_eq!(edits.contains(&Edit::Changed), cause == Cause::Document);
            let next = cache.frame(&doc, viewport).expect("frame");
            let damage = painted.as_ref().map_or(Damage::Full, |last| {
                next.damage_since(last, Rect::new(0, 0, 8, 5))
            });
            let reading = meter.measure(&cache, 0, &surface, damage);
            repaint(&mut surface, &next, damage);
            surface
                .write_rgba8(&mut plane, 32, damage)
                .expect("present");
            (next, damage, reading)
        });
        info_span!("assert", step).in_scope(|| {
            assert_eq!(reading.cause, cause);
            assert_eq!(
                reading.cost,
                Cost {
                    builds: 1,
                    layouts: usize::from(cause != Cause::Unchanged),
                    command_bytes: spine,
                    copied_bytes: 4 * area,
                    dirty_pixels: area,
                }
            );
            assert_eq!(damage == Damage::Unchanged, area == 0);
            let mut fresh = Framebuffer::new(8, 5).expect("fresh");
            fresh.clear(BACKDROP);
            compute_layout(&doc, viewport)
                .expect("independent layout")
                .render_to(&mut fresh);
            check_composite(&next, &surface, &fresh, &plane, x, tint);
        });
        meter.record(&reading);
        painted = Some(next);
    }
    assert_eq!(
        meter.totals[&Cause::Document],
        Cost {
            builds: 4,
            layouts: 4,
            command_bytes: 4 * spine,
            copied_bytes: 84,
            dirty_pixels: 21,
        }
    );
    assert_eq!(
        meter.totals[&Cause::Unchanged],
        Cost {
            builds: 2,
            layouts: 0,
            command_bytes: 2 * spine,
            copied_bytes: 0,
            dirty_pixels: 0,
        }
    );
}

fn check_composite(
    next: &DisplayList,
    surface: &Framebuffer,
    fresh: &Framebuffer,
    plane: &[u8],
    x: i32,
    tint: Color,
) {
    let middle = over(MID, BASE);
    let top = over(tint, middle);
    for y in 0..5 {
        for col in 0..8 {
            let expected = if y == 1 && (x..x + 2).contains(&col) {
                top
            } else if (1..3).contains(&y) && (x..x + 3).contains(&col) {
                middle
            } else {
                BASE
            };
            let index = usize::try_from(y * 8 + col).expect("pixel") * 4;
            let actual = surface.get_pixel(col, y);
            assert_eq!(
                (actual, fresh.get_pixel(col, y)),
                (expected, expected),
                "({col},{y}) {:?}",
                trace_pixel(next, surface, (col, y), 8)
            );
            assert_eq!(
                &plane[index..index + 4],
                &[expected.r, expected.g, expected.b, 255],
                "presentation ({col},{y}) {:?}",
                trace_pixel(next, surface, (col, y), 8)
            );
        }
    }
    let trace = trace_pixel(next, surface, (x, 1), 3).expect("inside");
    let layers: Vec<_> = trace
        .entries
        .iter()
        .map(|e| (e.index, e.effect, e.before, e.source, e.after))
        .collect();
    assert_eq!(
        layers,
        [
            (0, Effect::Fill, BACKDROP, BASE, BASE),
            (1, Effect::Fill, BASE, MID, middle),
            (3, Effect::Fill, middle, tint, top),
        ]
    );
    assert_eq!(trace.result, top);
    assert_eq!(trace.omitted, 0);
    assert!(trace.unsupported.is_empty());
}

#[test]
fn trace_keeps_coverage_and_unsupported_effects_past_the_cutoff() {
    let _guard = tracing_guard();
    let (display, mut surface) = info_span!("arrange").in_scope(|| {
        let rect = Rect::new(0, 0, 5, 4);
        let markup = "<a style='height:100%;background-color:#102030;\
            background-image:linear-gradient(#e0104080,#e0104080)'/>";
        let doc = parse_markup(markup).expect("gradient");
        let mut list = compute_layout(&doc, LayoutViewport::new(5, 4)).expect("layout");
        list.append_border(rect, 1, CornerRadius::SQUARE, TOP)
            .expect("ring");
        list.append_line((0, 1), (4, 1), Color::TRANSPARENT)
            .expect("transparent");
        // The second opaque write is still a contributor, even when it
        // reproduces its destination exactly.
        for _ in 0..2 {
            list.append_line((1, 1), (3, 1), over(EDIT, BASE))
                .expect("line");
        }
        let mut surface = Framebuffer::new(5, 4).expect("surface");
        repaint(&mut surface, &list, Damage::Full);
        (list, surface)
    });
    for limit in 0..=5 {
        let trace = info_span!("act", limit)
            .in_scope(|| trace_pixel(&display, &surface, (2, 1), limit).expect("inside"));
        info_span!("assert").in_scope(|| {
            let gradient = Unsupported::Gradient;
            assert_eq!(trace.unsupported.get(&gradient), Some(&1));
            let expected = [
                (0, Effect::Fill),
                (1, Effect::Unsupported(gradient)),
                (4, Effect::Line),
                (5, Effect::Line),
            ];
            let actual: Vec<_> = trace.entries.iter().map(|e| (e.index, e.effect)).collect();
            assert_eq!(actual, expected[..limit.min(4)]);
            assert_eq!(trace.omitted, 4_usize.saturating_sub(limit));
            assert_eq!(trace.result, over(EDIT, BASE));
            assert_eq!(trace.result, surface.get_pixel(2, 1));
        });
    }
    let edge = trace_pixel(&display, &surface, (0, 1), 8).expect("edge");
    assert_eq!(edge.entries.last().expect("border").effect, Effect::Border);
    assert_eq!(edge.result, over(TOP, over(MID, BASE)));
    for point in [(-1, 0), (0, -1), (5, 0), (0, 4)] {
        assert!(trace_pixel(&display, &surface, point, 8).is_none());
    }
    surface.render_clipped(Rect::new(3, 1, 1, 1), |surface| {
        assert!(trace_pixel(&display, surface, (2, 1), 8).is_none());
        assert!(trace_pixel(&display, surface, (3, 1), 8).is_some());
    });
}

#[test]
fn hard_limit_keeps_late_effects_local_to_the_requested_pixel() {
    let _guard = tracing_guard();
    let (list, surface) = info_span!("arrange").in_scope(|| {
        let mut list = DisplayList::default();
        for _ in 0..17 {
            list.append_line((0, 0), (1, 0), BASE).expect("line");
        }
        let cells = Rect::new(0, 0, 2, 1);
        let image = RasterImage::new(2, 1, vec![Color::TRANSPARENT, TOP]).expect("cells");
        let placement =
            ImagePlacement::new(image, cells, cells, ImageSampling::Nearest).expect("identity");
        list.append_image(placement).expect("image");
        let mut surface = Framebuffer::new(3, 1).expect("surface");
        repaint(&mut surface, &list, Damage::Full);
        (list, surface)
    });
    for (x, entries, omitted, images, result) in [
        (0, 16, 1, None, BASE),
        (1, 16, 2, Some(1), over(TOP, BASE)),
        (2, 0, 0, None, BACKDROP),
    ] {
        let trace = info_span!("act", x)
            .in_scope(|| trace_pixel(&list, &surface, (x, 0), usize::MAX).expect("inside"));
        info_span!("assert").in_scope(|| {
            assert_eq!((trace.entries.len(), trace.omitted), (entries, omitted));
            assert_eq!(trace.unsupported.get(&Unsupported::Image).copied(), images);
            assert_eq!(trace.unsupported.len(), usize::from(images.is_some()));
            assert_eq!(trace.result, result);
            assert_eq!(trace.result, surface.get_pixel(x, 0));
        });
    }
}

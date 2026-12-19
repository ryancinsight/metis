//! Value-semantic tests for bounded polyline strokes.

use super::*;
use crate::framebuffer::palette;

#[test]
fn stroke_width_is_positive_and_caps_have_distinct_extent() {
    assert!(StrokeWidth::new(0).is_err());
    let width = StrokeWidth::new(3).expect("positive stroke width");
    let mut butt = Framebuffer::new(8, 5).expect("stroke surface");
    draw_polyline(
        &mut butt,
        &[(2, 2), (4, 2)],
        width,
        LineCap::Butt,
        LineJoin::Bevel,
        palette::RED,
    );
    assert_eq!(butt.get_pixel(1, 2), Color::TRANSPARENT);
    assert_eq!(butt.get_pixel(2, 1), palette::RED);
    let mut square = Framebuffer::new(8, 5).expect("stroke surface");
    draw_polyline(
        &mut square,
        &[(2, 2), (4, 2)],
        width,
        LineCap::Square,
        LineJoin::Bevel,
        palette::RED,
    );
    assert_eq!(square.get_pixel(1, 2), palette::RED);
    assert_eq!(square.get_pixel(0, 2), Color::TRANSPARENT);
}

#[test]
fn overlapping_polyline_segments_blend_each_pixel_once() {
    let mut framebuffer = Framebuffer::new(5, 5).expect("stroke surface");
    framebuffer.clear(Color::WHITE);
    let color = Color::rgba(0, 0, 255, 128);
    draw_polyline(
        &mut framebuffer,
        &[(1, 2), (3, 2), (3, 4)],
        StrokeWidth::new(1).expect("positive stroke width"),
        LineCap::Butt,
        LineJoin::Bevel,
        color,
    );
    assert_eq!(framebuffer.get_pixel(3, 2), Color::rgba(127, 127, 255, 255));
}

#[test]
fn join_styles_control_the_outer_corner() {
    let width = StrokeWidth::new(4).expect("positive stroke width");
    let render = |join| {
        let mut framebuffer = Framebuffer::new(16, 12).expect("stroke surface");
        draw_polyline(
            &mut framebuffer,
            &[(2, 8), (6, 2), (10, 8)],
            width,
            LineCap::Butt,
            join,
            palette::RED,
        );
        framebuffer
    };
    let miter = render(LineJoin::Miter);
    let bevel = render(LineJoin::Bevel);
    let round = render(LineJoin::Round);
    assert_eq!(miter.get_pixel(5, 0), palette::RED);
    assert_eq!(bevel.get_pixel(5, 0), Color::TRANSPARENT);
    assert_eq!(round.get_pixel(6, 0), palette::RED);
    assert_eq!(round.get_pixel(5, 0), Color::TRANSPARENT);
}

#[test]
fn extreme_coordinates_and_width_stay_inside_the_surface_bound() {
    let mut framebuffer = Framebuffer::new(2, 2).expect("stroke surface");
    draw_polyline(
        &mut framebuffer,
        &[(i32::MIN, i32::MIN), (i32::MAX, i32::MAX)],
        StrokeWidth::new(u32::MAX).expect("positive stroke width"),
        LineCap::Square,
        LineJoin::Miter,
        palette::GREEN,
    );
    assert_eq!(framebuffer.pixels(), &[0xff38_a169; 4]);
}

#[test]
fn repeated_consecutive_vertices_match_deduplicated_path() {
    let width = StrokeWidth::new(5).expect("positive stroke width");
    let render = |points: &[(i32, i32)], cap: LineCap, join: LineJoin| {
        let mut framebuffer = Framebuffer::new(56, 48).expect("stroke surface");
        draw_polyline(&mut framebuffer, points, width, cap, join, palette::RED);
        framebuffer
    };
    let caps = [LineCap::Butt, LineCap::Round, LineCap::Square];
    let joins = [LineJoin::Miter, LineJoin::Bevel, LineJoin::Round];

    let corner_canonical = [(10, 34), (24, 12), (44, 30)];
    let corner_dup = [(10, 34), (24, 12), (24, 12), (44, 30)];
    let corner_triple = [(10, 34), (24, 12), (24, 12), (24, 12), (44, 30)];
    for cap in caps {
        for join in joins {
            let expected = render(&corner_canonical, cap, join);
            assert_eq!(
                render(&corner_dup, cap, join).pixels(),
                expected.pixels(),
                "repeated corner vertex altered pixels for {cap:?}/{join:?}"
            );
            assert_eq!(
                render(&corner_triple, cap, join).pixels(),
                expected.pixels(),
                "tripled corner vertex altered pixels for {cap:?}/{join:?}"
            );
        }
    }

    // Diagonal segment: duplicate start or end must preserve cap orientation along A->B.
    let seg_canonical = [(10, 10), (40, 25)];
    let seg_dup_end = [(10, 10), (40, 25), (40, 25)];
    let seg_dup_start = [(10, 10), (10, 10), (40, 25)];
    for cap in caps {
        let expected = render(&seg_canonical, cap, LineJoin::Bevel);
        assert_eq!(
            render(&seg_dup_end, cap, LineJoin::Bevel).pixels(),
            expected.pixels(),
            "repeated end vertex altered pixels for {cap:?}"
        );
        assert_eq!(
            render(&seg_dup_start, cap, LineJoin::Bevel).pixels(),
            expected.pixels(),
            "repeated start vertex altered pixels for {cap:?}"
        );
    }

    // All-identical path collapses to a single-point marker.
    for cap in caps {
        let expected = render(&[(20, 20)], cap, LineJoin::Bevel);
        assert_eq!(
            render(&[(20, 20), (20, 20), (20, 20)], cap, LineJoin::Bevel).pixels(),
            expected.pixels(),
            "all-duplicate path altered marker pixels for {cap:?}"
        );
    }

    // Direct polyline_contains callers also ignore consecutive duplicates.
    let geometry = StrokeGeometry {
        radius: 2.5,
        radius_squared: 6.25,
        cap: LineCap::Square,
        join: LineJoin::Miter,
    };
    for y in 0..48 {
        for x in 0..56 {
            let (fx, fy) = (f64::from(x), f64::from(y));
            assert_eq!(
                polyline_contains(fx, fy, &corner_dup, geometry),
                polyline_contains(fx, fy, &corner_canonical, geometry)
            );
            assert_eq!(
                polyline_contains(fx, fy, &seg_dup_end, geometry),
                polyline_contains(fx, fy, &seg_canonical, geometry)
            );
        }
    }
}

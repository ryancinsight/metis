//! Exercise CSS direction and stop boundaries through the public rasterizer.

use super::*;
use crate::framebuffer::palette;
use crate::rasterizer::trace;

#[test]
fn diagonal_ramps_preserve_pixel_center_ties() {
    let _trace = trace();
    check_diagonals(None);
}

#[test]
fn diagonal_hard_edges_resolve_coincident_stops_and_neighbors() {
    let _trace = trace();
    for threshold in [0.5_f64, 0.5_f64.next_down(), 0.5_f64.next_up()] {
        check_diagonals(Some(threshold));
    }
}

fn check_diagonals(edge: Option<f64>) {
    let black = Color::rgb(0, 0, 0);
    let stops = match edge {
        Some(_) => vec![
            stop(black, None),
            stop(black, edge),
            stop(Color::WHITE, edge),
            stop(Color::WHITE, None),
        ],
        None => vec![stop(black, None), stop(Color::WHITE, None)],
    };
    for (angle, east, south) in [
        (45.0, true, false),
        (135.0, true, true),
        (225.0, false, true),
        (315.0, false, false),
    ] {
        for degrees in [angle, angle - 360.0, angle + 720.0] {
            // Full runs, tails, clipped origins and non-dyadic fractions.
            // In particular, 49 * round(1/98) falls below the midpoint.
            for rect in [
                Rect::new(0, 0, 8, 8),
                Rect::new(2, 1, 17, 15),
                Rect::new(0, 0, 49, 49),
                Rect::new(0, 0, 11, 11),
                Rect::new(-4, -2, 13, 3),
                Rect::new(-(1 << 30), -(1 << 30), i32::MAX, i32::MAX),
            ] {
                let (mut fb, ramp) = tracing::info_span!("arrange", degrees, ?rect, ?edge)
                    .in_scope(|| (surface(20, 17, palette::RED), gradient(degrees, &stops)));
                tracing::info_span!("act")
                    .in_scope(|| fill_gradient(&mut fb, rect, CornerRadius::SQUARE, &ramp));
                let _assert = tracing::info_span!("assert").entered();
                for row in 0..17 {
                    for column in 0..20 {
                        let (x, y) = (column - rect.x, row - rect.y);
                        let actual = fb.get_pixel(column, row);
                        if !(0..rect.width).contains(&x) || !(0..rect.height).contains(&y) {
                            assert_eq!(actual, palette::RED);
                            continue;
                        }
                        // Manhattan distance from the starting corner in
                        // pixel units. Each center contributes two halves.
                        let dx = if east { x } else { rect.width - 1 - x };
                        let dy = if south { y } else { rect.height - 1 - y };
                        let n = i64::from(dx) + i64::from(dy) + 1;
                        let d = i64::from(rect.width) + i64::from(rect.height);
                        // A nonzero distance from half is at least 1/(2d),
                        // larger than one ulp for every integral Rect.
                        let level = match edge {
                            Some(threshold) if 2 * n < d || (2 * n == d && threshold > 0.5) => 0,
                            Some(_) => 255,
                            None => u8::try_from((255 * n + d / 2) / d).expect("gray"),
                        };
                        assert_eq!(
                            actual,
                            Color::rgb(level, level, level),
                            "{degrees}° ({x},{y}), {edge:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn diagonal_translucent_edge_preserves_the_same_side_in_the_scalar_path() {
    let _trace = trace();
    let (mut fb, ramp) = tracing::info_span!("arrange").in_scope(|| {
        let black = Color::rgba(0, 0, 0, 128);
        let white = Color::rgba(255, 255, 255, 128);
        let stops = [
            stop(black, None),
            stop(black, Some(0.5)),
            stop(white, Some(0.5)),
            stop(white, None),
        ];
        (
            surface(17, 17, Color::rgb(0, 0, 0)),
            gradient(-315.0, &stops),
        )
    });
    tracing::info_span!("act").in_scope(|| {
        fill_gradient(
            &mut fb,
            Rect::new(0, 0, 17, 17),
            CornerRadius::SQUARE,
            &ramp,
        );
    });
    let _assert = tracing::info_span!("assert").entered();
    for y in 0..17 {
        for x in 0..17 {
            let channel = if x >= y { 128 } else { 0 };
            assert_eq!(fb.get_pixel(x, y), Color::rgb(channel, channel, channel));
        }
    }
}

#[test]
fn diagonal_reduction_preserves_the_side_of_a_neighboring_axis() {
    let _trace = trace();
    let black = Color::rgb(0, 0, 0);
    let white = Color::WHITE;
    let stops = [
        stop(black, None),
        stop(black, Some(0.5)),
        stop(white, Some(0.5)),
        stop(white, None),
    ];
    // The center always lies exactly on the hard edge, independently
    // of the angle or the rounding of its direction components.
    for angle in 0..360 {
        let mut fb = tracing::info_span!("arrange").in_scope(|| surface(3, 3, palette::RED));
        let ramp = gradient(f64::from(angle), &stops);
        tracing::info_span!("act").in_scope(|| {
            fill_gradient(&mut fb, Rect::new(0, 0, 3, 3), CornerRadius::SQUARE, &ramp);
        });
        tracing::info_span!("assert")
            .in_scope(|| assert_eq!(fb.get_pixel(1, 1), white, "{angle}°"));
    }
    for (degrees, top, bottom) in [
        ((-90.0_f64).next_up(), white, black),
        (-90.0, white, white),
        ((-90.0_f64).next_down(), black, white),
    ] {
        let (mut fb, ramp) = tracing::info_span!("arrange", degrees)
            .in_scope(|| (surface(1, 3, palette::RED), gradient(degrees, &stops)));
        tracing::info_span!("act").in_scope(|| {
            fill_gradient(&mut fb, Rect::new(0, 0, 1, 3), CornerRadius::SQUARE, &ramp);
        });
        let _assert = tracing::info_span!("assert").entered();
        assert_eq!(fb.get_pixel(0, 0), top);
        assert_eq!(fb.get_pixel(0, 2), bottom);
    }
}

#[test]
fn diagonal_and_axis_projection_share_exact_half_pixel_distances() {
    let _trace = trace();
    for (angle, x, y) in [(270.0, 3, 0), (90.0, 11, 0), (0.0, 0, 3), (180.0, 0, 11)] {
        let (mut fb, ramp) = tracing::info_span!("arrange").in_scope(|| {
            let pair = [stop(Color::rgb(0, 0, 0), None), stop(Color::WHITE, None)];
            (surface(15, 15, palette::RED), gradient(angle, &pair))
        });
        tracing::info_span!("act").in_scope(|| {
            fill_gradient(
                &mut fb,
                Rect::new(0, 0, 15, 15),
                CornerRadius::SQUARE,
                &ramp,
            );
        });
        // 255 * (11.5 / 15) = 195.5, rounded half up.
        tracing::info_span!("assert")
            .in_scope(|| assert_eq!(fb.get_pixel(x, y), Color::rgb(196, 196, 196)));
    }
}

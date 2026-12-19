//! Contract tests through public markup, layout and rendering entry points.
use metis_platform::framebuffer::{Color, Framebuffer, Rect};
use metis_platform::rasterizer::{LineCap, LineJoin, StrokeWidth, draw_polyline};
use metis_platform::{DeviceRect, TexelRect};
use metis_ui_lang::{
    AffineTransform, DisplayCommand, DomNode, Easing, ImagePlacement, ImageSampling,
    ImageTransform, LayoutViewport, RasterImage, Transition, TransitionProperty, compute_layout,
    parse_markup,
};
use std::{sync::Arc, time::Duration};

fn trace() -> tracing::subscriber::DefaultGuard {
    tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    )
}

#[test]
fn nearest_centres_agree_with_source_cell_intervals() {
    let _trace = trace();
    for width in 1_u8..=64 {
        let source = tracing::info_span!("arrange", width).in_scope(|| {
            let colors = (0..width).map(|x| Color::rgb(x, 0, 0)).collect::<Vec<_>>();
            Arc::new(RasterImage::new(width.into(), 1, colors).expect("scanline"))
        });
        for dest in 1..=64 {
            let placement = ImagePlacement::new(
                source.clone(),
                TexelRect::new(Rect::new(0, 0, width.into(), 1)),
                DeviceRect::new(Rect::new(0, 0, dest, 1)),
                ImageSampling::Nearest,
            )
            .expect("placement");
            for transform in [
                ImageTransform::Identity,
                ImageTransform::Affine(AffineTransform::identity()),
            ] {
                let row = tracing::info_span!("act", dest, ?transform).in_scope(|| {
                    let mut row = Framebuffer::new(64, 1).expect("output");
                    placement
                        .clone()
                        .with_transform(transform)
                        .render_to(&mut row);
                    row
                });
                // A mapped centre belongs to the half-open interval of its
                // selected source cell. Cross products avoid any division.
                tracing::info_span!("assert").in_scope(|| {
                    for x in 0..dest {
                        let cell = i32::from(row.get_pixel(x, 0).r);
                        let centre = (2 * x + 1) * i32::from(width);
                        assert!(
                            (2 * dest * cell..2 * dest * (cell + 1)).contains(&centre),
                            "{width} -> {dest} at {x} selected {cell} under {transform:?}"
                        );
                    }
                });
            }
        }
    }
}

#[test]
fn translucent_colors_weight_visible_contributions_before_quantization() {
    let _trace = trace();
    for property in [TransitionProperty::Color, TransitionProperty::BorderColor] {
        let transition = tracing::info_span!("arrange").in_scope(|| {
            Transition::new(
                property,
                std::time::Duration::from_millis(100),
                Easing::Linear,
            )
            .expect("linear transition")
        });
        for (a, b, expected) in [
            (0, 255, Color::rgba(0, 0, 255, 128)),
            (255, 0, Color::rgba(255, 0, 0, 128)),
            (0, 0, Color::TRANSPARENT),
            (64, 128, Color::rgba(85, 0, 170, 96)),
            (255, 255, Color::rgba(128, 0, 128, 255)),
        ] {
            let from = Color::rgba(255, 0, 0, a);
            let to = Color::rgba(0, 0, 255, b);
            let samples = tracing::info_span!("act", a, b).in_scope(|| {
                [0, 50, 100].map(|ms| transition.sample(from, to, Duration::from_millis(ms)))
            });
            tracing::info_span!("assert").in_scope(|| assert_eq!(samples, [from, expected, to]));
        }
    }
}

#[test]
fn backtracking_round_stroke_preserves_the_exterior_half_disc() {
    let _trace = trace();
    for join in [LineJoin::Round, LineJoin::Miter, LineJoin::Bevel] {
        let mut target =
            tracing::info_span!("arrange").in_scope(|| Framebuffer::new(16, 11).expect("surface"));
        tracing::info_span!("act", ?join).in_scope(|| {
            draw_polyline(
                &mut target,
                &[(1, 5), (10, 5), (1, 5)],
                StrokeWidth::new(6).expect("width"),
                LineCap::Butt,
                join,
                Color::RED,
            );
        });
        tracing::info_span!("assert").in_scope(|| {
            for x in 11..16 {
                for y in 0..11 {
                    let inside =
                        join == LineJoin::Round && (x - 10) * (x - 10) + (y - 5) * (y - 5) <= 9;
                    assert_eq!(
                        target.get_pixel(x, y),
                        if inside {
                            Color::RED
                        } else {
                            Color::TRANSPARENT
                        }
                    );
                }
            }
        });
    }
}

fn boxes(markup: &str) -> Vec<Rect> {
    let tree = tracing::info_span!("arrange").in_scope(|| parse_markup(markup).expect("markup"));
    let display = tracing::info_span!("act")
        .in_scope(|| compute_layout(&tree, LayoutViewport::new(100, 100)).expect("layout"));
    display
        .commands()
        .iter()
        .filter_map(|command| match command {
            DisplayCommand::FillRect { rect, color, .. } if *color == Color::rgb(0, 0, 255) => {
                Some(*rect)
            }
            _ => None,
        })
        .collect()
}

#[test]
fn overflowing_children_keep_signed_alignment_offsets() {
    let _trace = trace();
    for (justify, offset) in [
        ("center", -10),
        ("flex-end", -20),
        ("flex-start", 0),
        ("space-between", 0),
        ("space-around", -10),
        ("space-evenly", -10),
    ] {
        let rects = boxes(&format!(
            r#"<card id="root" style="width: 20px; height: 40px; justify-content: {justify}; align-items: center;">
          <card id="a" style="width: 30px; height: 30px; background-color: #0000ff;"></card>
          <card id="b" style="width: 30px; height: 30px; background-color: #0000ff;"></card>
        </card>"#
        ));
        tracing::info_span!("assert", justify).in_scope(|| {
            assert_eq!(
                rects,
                [
                    Rect::new(-5, offset, 30, 30),
                    Rect::new(-5, 30 + offset, 30, 30)
                ]
            );
        });
    }
}

#[test]
fn markup_collapses_css_whitespace_without_losing_nonbreaking_spaces() {
    let _trace = trace();
    let markup = tracing::info_span!("arrange")
        .in_scope(|| "<card id=\"root\"> \tA\r\n B\nC   D\tE\u{a0}F\u{a0} </card>");
    let doc = tracing::info_span!("act").in_scope(|| parse_markup(markup).expect("document"));
    let _assert = tracing::info_span!("assert").entered();
    let [DomNode::Text(text)] = doc.root.children.as_slice() else {
        panic!("single text node")
    };
    assert_eq!(text, "A B C D E\u{a0}F\u{a0}");
}

#[test]
fn margins_occupy_both_axes_and_are_excluded_from_growth() {
    let _trace = trace();
    for (direction, grow, expected) in [
        (
            "column",
            false,
            [Rect::new(5, 2, 30, 10), Rect::new(5, 23, 30, 10)],
        ),
        (
            "row",
            false,
            [Rect::new(5, 2, 30, 10), Rect::new(44, 2, 30, 10)],
        ),
        (
            "row",
            true,
            [Rect::new(5, 2, 41, 10), Rect::new(55, 2, 42, 10)],
        ),
    ] {
        // Borders consume 60px, margins 16 and gap 1. The 23 remaining
        // pixels split as floor(23/2) and the exact remainder.
        let g = i32::from(grow);
        let rects = boxes(&format!(
            r#"<card style="flex-direction:{direction};gap:1px">
            <a style="margin:2px 3px 8px 5px;width:30px;height:10px;flex-grow:{g};background:#0000ff"/>
            <b style="margin:2px 3px 8px 5px;width:30px;height:10px;flex-grow:{g};background:#0000ff"/>
        </card>"#
        ));
        tracing::info_span!("assert").in_scope(|| assert_eq!(rects, expected));
    }
    let auto =
        boxes("<p style='background:#0000ff'><c style='margin:2px 3px 8px 5px;height:10px'/></p>");
    assert_eq!(auto, [Rect::new(0, 0, 100, 20)]);
}

#[test]
fn percent_siblings_tile_the_parent_and_integer_results_are_exact() {
    let _trace = trace();
    let tiles = boxes(
        "<p style='flex-direction:row'><a style='width:47%;height:5px;background:#0000ff'/><b style='width:53%;height:5px;background:#0000ff'/></p>",
    );
    assert_eq!(tiles, [Rect::new(0, 0, 47, 5), Rect::new(47, 0, 53, 5)]);
    for p in 1..=100 {
        let doc = tracing::info_span!("arrange", p).in_scope(|| {
            parse_markup(&format!(
                "<box id='p' style='width:{p}%;min-height:{p}%;height:0px'/>"
            ))
            .expect("percentage")
        });
        let _act = tracing::info_span!("act", p).entered();
        for extent in (1..=2000).chain([16_777_217, 1_000_000_000]) {
            let layout = compute_layout(&doc, LayoutViewport::new(extent, extent)).expect("size");
            let rect = layout.element_rect("p").expect("box");
            let expected = i32::try_from(i64::from(extent) * i64::from(p) / 100).expect("fits");
            assert_eq!(
                (rect.width, rect.height),
                (expected, expected),
                "{p}% of {extent}"
            );
        }
    }
}

#[test]
fn fractional_percent_neighbors_and_overflow_are_not_snapped() {
    use metis_ui_lang::style::Size;
    let _trace = trace();
    let mut doc =
        tracing::info_span!("arrange").in_scope(|| parse_markup("<a id='a'/>").expect("node"));
    let fraction = 53.0_f32 / 100.0;
    for (scale, expected) in [
        (fraction.next_down(), Some(52)),
        (fraction, Some(53)),
        (fraction.next_up(), Some(53)),
        (f32::from_bits(1), Some(0)),
        (0.125, Some(12)),
        (1.5, Some(150)),
        (f32::MAX, None),
    ] {
        doc.root.computed_style.width = Size::Percent(scale);
        let result = tracing::info_span!("act", scale)
            .in_scope(|| compute_layout(&doc, LayoutViewport::new(100, 1)));
        let _assert = tracing::info_span!("assert").entered();
        if let Some(width) = expected {
            assert_eq!(
                result
                    .expect("valid extent")
                    .element_rect("a")
                    .expect("box")
                    .width,
                width
            );
        } else {
            assert_eq!(
                result.expect_err("unrepresentable extent").code,
                metis_core::ErrorCode::LayoutOverflow
            );
        }
    }
}

fn triplet(easing: Easing, ms: u32, at: u64, from: Color, to: Color) -> [Color; 3] {
    let transition = tracing::info_span!("arrange", ?easing, ms, at).in_scope(|| {
        Transition::new(
            TransitionProperty::Color,
            std::time::Duration::from_millis(u64::from(ms)),
            easing,
        )
        .expect("bounded")
    });
    tracing::info_span!("act").in_scope(|| {
        [at - 1, at, at + 1].map(|ns| transition.sample(from, to, Duration::from_nanos(ns)))
    })
}

#[test]
fn transition_linear_rounds_exact_time_ties_once() {
    let _trace = trace();
    let black = Color::rgb(0, 0, 0);
    // 255/10 = 25.5 and 11 * 15/22 = 7.5. The second ratio is
    // inexact even if both operands are converted directly from nanos.
    for (ms, at, end, below) in [(100, 10_000_000, 255, 25), (22, 15_000_000, 11, 7)] {
        let target = Color::rgb(end, end, end);
        let up = triplet(Easing::Linear, ms, at, black, target);
        let down = triplet(
            Easing::Linear,
            ms,
            u64::from(ms) * 1_000_000 - at,
            target,
            black,
        );
        let _assert = tracing::info_span!("assert").entered();
        let expected = [below, below + 1, below + 1].map(|x| Color::rgb(x, x, x));
        assert_eq!(up, expected);
        assert_eq!(down, [expected[2], expected[1], expected[0]]);
    }
}

#[test]
fn transition_unrounded_alpha_preserves_a_channel_tie() {
    let _trace = trace();
    let from = Color::rgba(0, 0, 0, 109);
    let to = Color::rgba(182, 0, 0, 255);
    // Midpoint red = 182 * 255 / (109 + 255) = 127.5.
    let samples = triplet(Easing::Linear, 2000, 1_000_000_000, from, to);
    let _assert = tracing::info_span!("assert").entered();
    assert_eq!(samples, [127, 128, 128].map(|r| Color::rgba(r, 0, 0, 182)));
}

#[test]
fn transition_ease_in_out_has_exact_midpoint() {
    let _trace = trace();
    let samples = triplet(
        Easing::EaseInOut,
        100,
        50_000_000,
        Color::rgb(0, 0, 0),
        Color::rgb(255, 255, 255),
    );
    let _assert = tracing::info_span!("assert").entered();
    assert_eq!(samples, [127, 128, 128].map(|c| Color::rgb(c, c, c)));
    assert_eq!(Easing::EaseInOut.progress(0.5).to_bits(), 0.5_f64.to_bits());
}

#[test]
fn transition_linear_bytes_own_their_half_open_rounding_cells() {
    let _trace = trace();
    let transition = tracing::info_span!("arrange").in_scope(|| {
        Transition::new(
            TransitionProperty::BorderColor,
            std::time::Duration::from_secs(2),
            Easing::Linear,
        )
        .expect("maximum")
    });
    assert_eq!(transition.duration(), Duration::from_secs(2));
    assert_eq!(transition.duration_millis(), 2000);
    // A reported byte k owns [k-1/2,k+1/2). Check the cell with
    // signed cross-products, independently of the sampler's rounding.
    let check = |byte: u8, p: i128, q: i128| {
        let residual = 2 * (p - i128::from(byte) * q);
        assert!(
            (-q..q).contains(&residual),
            "{byte} outside the cell for {p}/{q}"
        );
    };
    let total = 2_000_000_000_i128;
    for ns in [
        1_u64,
        200_000_000,
        999_999_999,
        1_000_000_000,
        1_000_000_001,
        1_999_999_999,
    ] {
        let elapsed = Duration::from_nanos(ns);
        let start = total - i128::from(ns);
        let end = i128::from(ns);
        let samples = tracing::info_span!("act", ns).in_scope(|| {
            (0..=255)
                .flat_map(|a| {
                    (0..=255).map(move |b| {
                        let result = transition.sample(
                            Color::rgba(0, 255, 113, a),
                            Color::rgba(255, 0, 113, b),
                            elapsed,
                        );
                        (a, b, result)
                    })
                })
                .collect::<Vec<_>>()
        });
        let _assert = tracing::info_span!("assert", ns).entered();
        for (a, b, out) in samples {
            let mass = start * i128::from(a) + end * i128::from(b);
            check(out.a, mass, total);
            if mass == 0 {
                assert_eq!(out, Color::TRANSPARENT);
            } else {
                check(out.r, 255 * end * i128::from(b), mass);
                check(out.g, 255 * start * i128::from(a), mass);
                assert_eq!(out.b, 113);
            }
        }
    }
}

#[test]
fn transition_cubic_pivot_rounding_survives_duration_conversion() {
    let _trace = trace();
    // Evaluate x(u), y(u) at u = 1/2 for the first two curves and
    // u = 1/4 for the last two. The corresponding y values are
    // 1/2, 43/80, 5/32 and 5/32, all giving a half-byte tie here.
    for (curve, ms, at, end, below) in [
        (Easing::EaseIn, 1200, 789_000_000, 255, 127),
        (Easing::Ease, 235, 73_437_500, 40, 21),
        (Easing::EaseInOut, 9, 2_469_375, 16, 2),
        (Easing::EaseOut, 14, 1_360_625, 16, 2),
    ] {
        let samples = triplet(
            curve,
            ms,
            at,
            Color::rgb(0, 0, 0),
            Color::rgb(end, end, end),
        );
        let _assert = tracing::info_span!("assert", ?curve).entered();
        assert_eq!(
            samples,
            [below, below + 1, below + 1].map(|v| Color::rgb(v, v, v))
        );
    }
}

#[path = "presentation/affine.rs"]
mod affine;

#[path = "presentation/virtual_list.rs"]
mod virtual_list;

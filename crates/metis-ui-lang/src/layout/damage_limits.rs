//! Coordinate extremes in real display lists and clipped repaint.
use super::*;
use crate::{Easing, Transition, TransitionProperty};
use metis_platform::Color;
use metis_platform::framebuffer::Framebuffer;
use metis_platform::rasterizer::{CornerRadius, LineCap, LineJoin, StrokeWidth};
use metis_platform::typeface::{TextSize, TextStyle};

fn trace() -> tracing::subscriber::DefaultGuard {
    tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    )
}

const ORIGIN: Rect = Rect::new(0, 0, 1, 1);
const SURFACE: Rect = Rect::new(0, 0, 3, 2);

#[test]
fn damage_spans_on_both_axes_preserve_the_last_representable_union() {
    let _trace = trace();
    for horizontal in [true, false] {
        for start in [2 - i32::MAX, 1 - i32::MAX, -i32::MAX, i32::MIN] {
            let (x, y) = if horizontal { (start, 0) } else { (0, start) };
            let far = tracing::info_span!("arrange").in_scope(|| Rect::new(x, y, 1, 1));
            let span = 1 - i64::from(start);
            let expected = i32::try_from(span).map_or(Damage::Full, |length| {
                Damage::Region(if horizontal {
                    Rect::new(x, 0, length, 1)
                } else {
                    Rect::new(0, y, 1, length)
                })
            });
            for (a, b) in [(ORIGIN, far), (far, ORIGIN)] {
                let got = tracing::info_span!("act")
                    .in_scope(|| Damage::Region(a).merge(Damage::Region(b)));
                tracing::info_span!("assert").in_scope(|| assert_eq!(got, expected));
            }
        }
    }
}

fn compare_repaints(a: DisplayCommand, b: DisplayCommand) {
    let (before, after) = tracing::info_span!("arrange").in_scope(|| {
        (
            DisplayList::from_commands(vec![a]),
            DisplayList::from_commands(vec![b]),
        )
    });
    let paint = |list: &DisplayList, fb: &mut Framebuffer| {
        fb.clear(Color::WHITE);
        list.render_to(fb);
    };
    for (old, new) in [(&before, &after), (&after, &before)] {
        let mut actual = Framebuffer::new(3, 2).expect("frame");
        let mut oracle = Framebuffer::new(3, 2).expect("frame");
        paint(old, &mut actual);
        paint(new, &mut oracle);
        assert_ne!(actual.pixels(), oracle.pixels());
        tracing::info_span!("act").in_scope(|| match new.damage_since(old, SURFACE) {
            Damage::Full => paint(new, &mut actual),
            Damage::Region(region) => actual.render_clipped(region, |fb| paint(new, fb)),
            Damage::Unchanged => panic!("changed pixel omitted"),
        });
        tracing::info_span!("assert").in_scope(|| assert_eq!(actual.pixels(), oracle.pixels()));
    }
}

#[test]
fn damage_from_moving_across_the_signed_range_matches_full_rendering() {
    let _trace = trace();
    let fill = |rect| DisplayCommand::FillRect {
        rect,
        color: Color::BLACK,
        radius: CornerRadius::SQUARE,
    };
    for far in [Rect::new(i32::MIN, 0, 1, 1), Rect::new(0, i32::MIN, 1, 1)] {
        compare_repaints(fill(far), fill(ORIGIN));
    }
}

#[test]
fn damage_from_an_extreme_line_matches_full_rendering() {
    let _trace = trace();
    let line = |color| DisplayCommand::DrawLine {
        start: (i32::MIN, 1),
        end: (i32::MAX, 1),
        color,
    };
    compare_repaints(line(Color::BLACK), line(Color::WHITE));
    let path = |color| DisplayCommand::DrawPolyline {
        points: [(1, i32::MIN), (1, i32::MAX)].into(),
        width: StrokeWidth::new(2).expect("two pixels"),
        cap: LineCap::Round,
        join: LineJoin::Round,
        color,
    };
    compare_repaints(path(Color::BLACK), path(Color::WHITE));
}

#[test]
fn damage_from_recolor_covers_the_visible_border() {
    let _trace = trace();
    let property = TransitionProperty::BorderColor;
    let mut list = tracing::info_span!("arrange").in_scope(|| {
        let mut list = DisplayList::default();
        let t = Transition::new(
            property,
            std::time::Duration::from_millis(100),
            Easing::Linear,
        )
        .expect("transition");
        let parent = list.begin_element(Some("box"), Some(t)).expect("element");
        for rect in [Rect::new(i32::MIN, 0, 1, 1), ORIGIN] {
            list.push(DisplayCommand::DrawBorder {
                rect,
                width: 1,
                radius: CornerRadius::SQUARE,
                color: Color::BLACK,
            })
            .expect("border");
        }
        list.end_element(parent);
        list
    });
    let id = list.element_index("box").expect("owner");
    let area = tracing::info_span!("act")
        .in_scope(|| list.recolor(id, property, Color::WHITE))
        .expect("damage");
    tracing::info_span!("assert").in_scope(|| {
        assert!(area.covers(ORIGIN));
        assert_eq!(list.recolor(id, property, Color::WHITE), None);
    });
}

#[test]
fn damage_text_padding_clamps_after_expansion() {
    let _trace = trace();
    let style = tracing::info_span!("arrange")
        .in_scope(|| TextStyle::new(Color::BLACK, TextSize::new(17.5).expect("14px at 125%")));
    let base = style.extent(0, 0, "W").expect("ink");
    for origin in [i32::MIN, i32::MIN + 1, i32::MAX - 1, i32::MAX] {
        let translate = |v: i32| origin.saturating_add(v);
        let (x, y) = (translate(base.x), translate(base.y));
        let width = translate(base.x + base.width) - x;
        let height = translate(base.y + base.height) - y;
        let got = tracing::info_span!("act", origin).in_scope(|| style.extent(origin, origin, "W"));
        tracing::info_span!("assert")
            .in_scope(|| assert_eq!(got, Some(Rect::new(x, y, width, height))));
    }
}

#[test]
fn damage_layout_preserves_fractional_text_and_rejects_excess_scale() {
    use crate::{LayoutViewport, compute_layout, parse_markup};
    use metis_platform::DisplayScale;
    let _trace = trace();
    let doc = tracing::info_span!("arrange")
        .in_scope(|| parse_markup("<text style='font-size:8px'>W</text>").expect("text"));
    for milli in [1, 1042, 127_999, 128_000, 128_001, u32::MAX] {
        let scale = DisplayScale::from_milli(milli).expect("positive scale");
        let layout = tracing::info_span!("act", milli)
            .in_scope(|| compute_layout(&doc, LayoutViewport::with_scale(2048, 2048, scale)));
        tracing::info_span!("assert").in_scope(|| {
            if milli > 128_000 {
                assert_eq!(
                    layout.expect_err("above 1024 pixels").code,
                    metis_core::ErrorCode::LayoutOverflow
                );
            } else {
                let list = layout.expect("representable text");
                let size = list
                    .commands()
                    .iter()
                    .find_map(|c| match c {
                        DisplayCommand::DrawText { style, .. } => Some(style.size.pixels()),
                        _ => None,
                    })
                    .expect("glyph run");
                // 8 * milli / 1000 reduces to milli / 125.
                assert_eq!(size.to_bits(), (f64::from(milli) / 125.0).to_bits());
            }
        });
    }
}

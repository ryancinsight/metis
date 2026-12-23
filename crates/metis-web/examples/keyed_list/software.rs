//! Real host input, raster and listener evidence against full model traversal.
use super::scenario::Scenario;
use metis_core::input::Key;
use metis_platform::{
    Color, Framebuffer, Rect, fill_rect,
    native::{ModifierState, WindowEvent},
    rasterizer::CornerRadius,
    typeface::{TextSize, TextStyle, draw_text},
};
use std::collections::BTreeSet;
use tracing::info_span;

const WIDTH: i32 = 160;

fn paint(target: &mut Framebuffer, rect: Rect, text: &str, selected: bool, last: bool) {
    let height = rect.height - if last { 0 } else { 4 };
    let bounds = Rect { height, ..rect };
    let color = if selected {
        Color::rgb(182, 216, 255)
    } else {
        Color::rgb(230, 240, 249)
    };
    fill_rect(target, bounds, CornerRadius::SQUARE, color);
    let style = TextStyle::new(Color::BLACK, TextSize::new(14.).expect("valid size"));
    target.render_clipped(bounds, |surface| {
        draw_text(surface, 12, rect.y + 3, text, style);
    });
}

fn surface() -> Framebuffer {
    let mut fb = Framebuffer::new(160, 520).expect("surface");
    fb.clear(Color::WHITE);
    fb
}

fn compare(
    s: &mut Scenario<String>,
    previous: &mut BTreeSet<usize>,
    expected_offset: i32,
    selected: Option<usize>,
) {
    assert_eq!(
        s.list.offset(),
        u64::try_from(expected_offset).expect("offset")
    );
    assert_eq!(s.list.selected(), selected.as_ref());
    let height = i32::try_from(s.list.height()).expect("example height");
    let count = s.model.row_count();
    let mut expected = Vec::new();
    let mut reference = surface();
    let mut y = -expected_offset;
    let mut prefix = 0;
    reference.render_clipped(Rect::new(0, 0, WIDTH, height), |fb| {
        for i in 0..count {
            let (key, h) = s.model.row_data(i).expect("source row");
            let extent = i32::try_from(h).expect("small row");
            if y + extent <= 0 {
                prefix += u64::from(h);
            }
            if height > 0 && y + extent > 0 && y < height {
                expected.push((key, i, i64::from(y), h));
                paint(
                    fb,
                    Rect::new(0, y, WIDTH, extent),
                    &format!("Row {key}"),
                    Some(key) == selected,
                    i + 1 == count,
                );
            }
            y += extent;
        }
    });
    let total = u64::try_from(y + expected_offset).expect("total");
    let current = expected.iter().map(|r| r.0).collect::<BTreeSet<_>>();
    let builds = s.builds + current.difference(previous).count();
    let mut actual = surface();
    let frame = s.frame(|k| Ok(format!("Row {k}"))).expect("mount");
    assert_eq!(frame.row_count(), count);
    assert_eq!(frame.total_extent(), total);
    assert_eq!(frame.before(), prefix);
    assert_eq!(
        frame.after(),
        total - prefix - expected.iter().map(|r| u64::from(r.3)).sum::<u64>()
    );
    assert_eq!(
        frame
            .rows()
            .map(|r| (*r.key, r.index, r.top, r.extent))
            .collect::<Vec<_>>(),
        expected
    );
    frame
        .paint(&mut actual, |target, row, rect| {
            paint(
                target,
                rect,
                &row.binding.node,
                row.selected,
                row.index + 1 == count,
            );
        })
        .expect("bounded viewport");
    assert_eq!(s.builds, builds);
    assert_eq!(s.revision.subscriber_count(), current.len());
    assert!(
        s.listeners
            .borrow()
            .iter()
            .copied()
            .eq(current.iter().copied())
    );
    assert_eq!(
        actual
            .pixels()
            .iter()
            .zip(reference.pixels())
            .position(|(a, b)| a != b),
        None,
        "first differing pixel"
    );
    *previous = current;
}

fn key_event(key: Key) -> WindowEvent {
    WindowEvent::KeyDown {
        virtual_key: key.windows_virtual_key().expect("native key"),
        repeated: false,
        modifiers: ModifierState::NONE,
    }
}

#[test]
fn mixed_height_rows_follow_real_input_and_structural_edits() {
    let _trace = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    let _test = info_span!("software_list").entered();
    let mut previous = BTreeSet::new();
    let mut s = info_span!("arrange").in_scope(|| Scenario::new(20_000));
    let mut scans = 20_000;
    let anchor = Some(18_000);
    let other = Some(18_002);
    for (action, offset, selection) in [
        ("initial", 0, None),
        ("jump", 1_065_600, None),
        ("wheel", 1_065_613, None),
        ("down", 1_065_613, anchor),
        ("prepend", 1_065_666, anchor),
        ("reorder", 1_065_666, anchor),
        ("resize", 1_065_666, anchor),
        ("measure", 1_065_685, anchor),
        ("shrink", 1_065_681, anchor),
        ("remove", 1_065_672, None),
        ("down", 1_065_672, other),
        ("end", 1_183_729, other),
        ("page_up", 1_183_418, other),
        ("page_down", 1_183_729, other),
        ("home", 0, other),
        ("collapse", 0, other),
        ("empty", 0, None),
    ] {
        info_span!("act", action).in_scope(|| {
            let event = match action {
                "initial" => return,
                "wheel" => WindowEvent::PointerWheel {
                    x: 1,
                    y: 1,
                    delta_x: 0,
                    delta_y: -13,
                    modifiers: ModifierState::NONE,
                },
                "down" => key_event(Key::ArrowDown),
                "end" => key_event(Key::End),
                "home" => key_event(Key::Home),
                "page_up" => key_event(Key::PageUp),
                "page_down" => key_event(Key::PageDown),
                _ => {
                    s.edit(action);
                    if matches!(action, "prepend" | "reorder" | "remove") {
                        scans += s.model.row_count();
                    }
                    return;
                }
            };
            assert!(s.list.input(&event));
        });
        info_span!("assert", action, scans).in_scope(|| {
            compare(&mut s, &mut previous, offset, selection);
            assert_eq!(s.scans, scans);
        });
    }
}

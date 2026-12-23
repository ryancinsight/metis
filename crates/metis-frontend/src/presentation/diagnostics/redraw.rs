//! Differential replay of a changing document against a new layout and
//! independently specified layers. See ADR 0051 and issue #715.
use super::{
    cost::Cause,
    pixel::{MAX_ENTRIES, trace_pixel},
    reference::{draw, over},
    retained::Retained,
    tracing_guard,
};
use crate::{document::TrackedDocument, presentation::render::BACKDROP};
use metis_platform::{Color, Damage, Rect};
use metis_ui_lang::{Display, Edit, LayoutViewport, Size, compute_layout, parse_markup};
use tracing::info_span;

const VIEW: LayoutViewport = LayoutViewport::new(10, 7);
// The zero-height slot lets red and blue share a flow origin. Raising red
// to a popover anchored at the pin leaves both boxes exactly where they were.
const MARKUP: &str = "<scene>\
    <pin id='pin' style='width:1px;height:1px;margin:0 0 0 2px'/>\
    <slot id='slot' style='height:0px'>\
      <box id='red' style='width:5px;height:4px;margin:0 0 0 2px;background:#e0104080'/>\
    </slot>\
    <box id='blue' style='width:4px;height:3px;margin:0 0 0 4px;background:#2060e055'/>\
    <box id='green' style='display:none;width:3px;height:2px;margin:1px 0 0 0;background:#30c050'/>\
    </scene>";

#[derive(Clone, Copy)]
struct Layer {
    id: &'static str,
    rect: Rect,
    color: Color,
}

const RED: Layer = Layer {
    id: "red",
    rect: Rect::new(2, 1, 5, 4),
    color: Color::rgba(224, 16, 64, 128),
};
const BLUE: Layer = Layer {
    id: "blue",
    rect: Rect::new(4, 1, 4, 3),
    color: Color::rgba(32, 96, 224, 85),
};

#[test]
fn incremental_frames_follow_layout_stacking_clipping_and_removal() -> Result<(), String> {
    let _guard = tracing_guard();
    let mut scene = info_span!("arrange").in_scope(Scene::new);
    let region = |x, y, w, h| Damage::Region(Rect::new(x, y, w, h));
    scene.check("initial", &[RED, BLUE], Damage::Full)?;
    scene.check("repeat", &[RED, BLUE], Damage::Unchanged)?;

    // The additional row above the two boxes reflows both descendants.
    assert_eq!(
        scene.doc.restyle("pin", |s| s.height = Size::Px(2)),
        Edit::Changed
    );
    let red = Layer {
        rect: Rect::new(2, 2, 5, 4),
        ..RED
    };
    let blue = Layer {
        rect: Rect::new(4, 2, 4, 3),
        ..BLUE
    };
    scene.check("reflow", &[red, blue], region(2, 1, 6, 5))?;

    assert_eq!(
        scene.doc.set_attribute("red", "popover-anchor", "pin"),
        Edit::Changed
    );
    scene.check("raise red", &[blue, red], region(2, 2, 6, 4))?;
    // A transparent layer still owns its rectangle. The formerly obscured
    // part of blue must reappear without removing any commands.
    for alpha in [0, 1, 254, 255, 128] {
        let color = Color::rgba(224, 16, 64, alpha);
        assert_eq!(
            scene
                .doc
                .restyle("red", |s| s.background_color = Some(color)),
            Edit::Changed
        );
        scene.check(
            "opacity",
            &[blue, Layer { color, ..red }],
            Damage::Region(red.rect),
        )?;
    }

    // Old and new extents both matter, including the off-surface interval.
    for (x, y, damage) in [
        (7, 5, region(4, 2, 7, 6)),
        (10, 7, region(7, 5, 7, 5)),
        (11, 8, region(10, 7, 5, 4)),
        (6, 2, region(6, 2, 9, 9)),
        (-2, -1, region(-2, -1, 12, 6)),
        (4, 2, region(-2, -1, 10, 6)),
    ] {
        assert_eq!(
            scene.doc.restyle("blue", |s| {
                s.margin.left = x;
                s.margin.top = y - 2;
            }),
            Edit::Changed
        );
        let moved = Layer {
            rect: Rect::new(x, y, 4, 3),
            ..blue
        };
        scene.check("move", &[moved, red], damage)?;
    }

    // Replace a visible sibling at equal command count. Its old pixels
    // must clear even where the new sibling never draws.
    assert_eq!(
        scene.doc.restyle("blue", |s| s.display = Display::None),
        Edit::Changed
    );
    assert_eq!(
        scene.doc.restyle("green", |s| s.display = Display::Flex),
        Edit::Changed
    );
    let green = Layer {
        id: "green",
        rect: Rect::new(0, 3, 3, 2),
        color: Color::rgb(48, 192, 80),
    };
    scene.check("replace blue", &[green, red], region(0, 2, 8, 3))?;

    // Replacing the slot's children detaches the popover from the DOM.
    // A shorter list takes the full-repaint branch of ADR 0051.
    assert_eq!(scene.doc.set_text("slot", ""), Edit::Changed);
    assert!(scene.doc.find_element_by_id("red").is_none());
    scene.check("remove red", &[green], Damage::Full)?;
    assert_eq!(
        scene.doc.restyle("green", |s| s.display = Display::None),
        Edit::Changed
    );
    scene.check("hide last fill", &[], Damage::Full)?;
    scene.check("empty repeat", &[], Damage::Unchanged)?;
    Ok(())
}

#[test]
fn first_difference_includes_frame_coordinate_and_contributors() {
    let _guard = tracing_guard();
    let mut scene = info_span!("arrange").in_scope(Scene::new);
    scene
        .check("initial", &[RED, BLUE], Damage::Full)
        .expect("initial frame");
    // An unchanged frame can't repair either corruption. The earlier
    // coordinate is in the presented bytes only, on the overlap.
    let message = info_span!("act").in_scope(|| {
        scene.retained.surface.set_pixel(0, 2, Color::BLACK);
        scene.retained.plane[offset(4, 1)] ^= 1;
        scene
            .check("repeat", &[RED, BLUE], Damage::Unchanged)
            .expect_err("corrupt frame")
    });
    info_span!("assert").in_scope(|| {
        assert!(message.contains("frame 1 (repeat) at (4,1)"), "{message}");
        assert!(message.contains("index: 2, effect: Fill"), "{message}");
        assert!(message.contains("index: 4, effect: Fill"), "{message}");
    });
}

struct Scene {
    doc: TrackedDocument,
    retained: Retained,
    frame: usize,
}

impl Scene {
    fn new() -> Self {
        Self {
            doc: TrackedDocument::new(parse_markup(MARKUP).expect("scene markup")),
            retained: Retained::new(VIEW),
            frame: 0,
        }
    }

    fn check(&mut self, edit: &str, layers: &[Layer], expected: Damage) -> Result<(), String> {
        let frame = self.frame;
        let reading = info_span!("act", frame, edit).in_scope(|| self.retained.present(&self.doc));
        info_span!("assert", frame, edit).in_scope(|| {
            self.compare(edit, layers)?;
            assert_eq!(reading.damage, expected, "frame {frame} ({edit})");
            let cause = match (frame, expected) {
                (0, _) => Cause::Initial,
                (_, Damage::Unchanged) => Cause::Unchanged,
                _ => Cause::Document,
            };
            assert_eq!(reading.cause, cause);
            assert_eq!(reading.cost.builds, 1);
            assert_eq!(reading.cost.layouts, usize::from(cause != Cause::Unchanged));
            // Count the clipped area by enumerating integer pixel centers,
            // independent of the renderer's clipping and the meter's spans.
            let area = (0..VIEW.height())
                .map(|y| {
                    (0..VIEW.width())
                        .filter(|&x| match expected {
                            Damage::Full => true,
                            Damage::Unchanged => false,
                            Damage::Region(rect) => contains(rect, x, y),
                        })
                        .count()
                })
                .sum::<usize>();
            assert_eq!(reading.cost.dirty_pixels, area);
            assert_eq!(reading.cost.copied_bytes, 4 * area);
            self.frame += 1;
            Ok(())
        })
    }

    fn compare(&self, edit: &str, layers: &[Layer]) -> Result<(), String> {
        let list = compute_layout(self.doc.document(), VIEW).expect("fresh layout");
        let fresh = draw(&list, VIEW);
        let painted = self.retained.display();
        for y in 0..VIEW.height() {
            for x in 0..VIEW.width() {
                let expected = layers
                    .iter()
                    .filter(|l| contains(l.rect, x, y))
                    .fold(BACKDROP, |dst, l| over(l.color, dst));
                let actual = self.retained.surface.get_pixel(x, y);
                let reference = fresh.get_pixel(x, y);
                let offset = offset(x, y);
                let bytes = &self.retained.plane[offset..offset + 4];
                if actual != reference
                    || reference != expected
                    || bytes != [expected.r, expected.g, expected.b, expected.a]
                {
                    let retained_trace =
                        trace_pixel(painted, &self.retained.surface, (x, y), MAX_ENTRIES);
                    let fresh_trace = trace_pixel(&list, &fresh, (x, y), MAX_ENTRIES);
                    return Err(format!(
                        "frame {} ({edit}) at ({x},{y}) retained {actual:?}, presented {bytes:?}, fresh {reference:?}, expected {expected:?}, retained trace {retained_trace:?}, fresh trace {fresh_trace:?}",
                        self.frame
                    ));
                }
            }
        }
        for id in ["red", "blue", "green"] {
            let expected = layers.iter().find(|l| l.id == id).map(|l| l.rect);
            assert_eq!(
                painted.element_rect(id),
                expected,
                "frame {} {id}",
                self.frame
            );
            assert_eq!(list.element_rect(id), expected, "frame {} {id}", self.frame);
        }
        Ok(())
    }
}

// Half-open device boxes. This fixture uses small signed coordinates only.
fn contains(rect: Rect, x: i32, y: i32) -> bool {
    (rect.x..rect.x + rect.width).contains(&x) && (rect.y..rect.y + rect.height).contains(&y)
}

fn offset(x: i32, y: i32) -> usize {
    4 * usize::try_from(y * VIEW.width() + x).expect("pixel")
}

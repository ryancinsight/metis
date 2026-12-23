//! A virtual row can be repainted under an existing damage clip.
use metis_platform::{Color, Framebuffer, Rect};
use tracing::info_span;
#[test]
fn nested_paint_intersects_both_clips_and_restores_the_parent_on_unwind() {
    let _tracing = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    let _case = info_span!("nested_clip").entered();
    for outer in [
        Rect::new(1, 1, 3, 2),
        Rect::new(3, 1, 0, 3),
        Rect::new(-1, -1, 3, 5),
    ] {
        for inner in [
            Rect::new(2, 0, 4, 3),
            Rect::new(4, 3, 1, 1),
            Rect::new(-1, -2, 8, 8),
        ] {
            for unwind in [false, true] {
                let (mut fb, parent) =
                    info_span!("arrange", ?outer, ?inner, unwind).in_scope(|| {
                        let fb = Framebuffer::new(5, 4).expect("small framebuffer");
                        let full = fb.clip();
                        (fb, full)
                    });
                let (before, after) = info_span!("act").in_scope(|| {
                    fb.render_clipped(outer, |target| {
                        let before = target.clip();
                        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            target.render_clipped(inner, |child| {
                                child.clear(Color::WHITE);
                                assert!(!unwind, "exercise restoration");
                            });
                        }));
                        assert_eq!(result.is_err(), unwind);
                        (before, target.clip())
                    })
                });
                info_span!("assert").in_scope(|| {
                    for y in 0..4 {
                        for x in 0..5 {
                            let expected = if outer.contains(x, y) && inner.contains(x, y) {
                                Color::WHITE
                            } else {
                                Color::TRANSPARENT
                            };
                            assert_eq!(fb.get_pixel(x, y), expected, "{x},{y}");
                        }
                    }
                    assert_eq!(before, after);
                    assert_eq!(fb.clip(), parent);
                });
            }
        }
    }
}

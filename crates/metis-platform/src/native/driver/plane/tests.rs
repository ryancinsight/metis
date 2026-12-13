//! Exact coverage, independent of whether an application reports complete damage.

use super::{Damage, Framebuffer, Plane};
use crate::{Color, Rect};
use tracing::info_span;

#[test]
fn clipped_damage_preserves_all_other_bytes_and_invalid_resize_preserves_the_plane() {
    let _trace = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    let (mut plane, frame) = info_span!("arrange").in_scope(|| {
        let mut frame = Framebuffer::new(3, 2).expect("non-square");
        frame.clear(Color::rgba(1, 2, 3, 4));
        let plane = Plane::new(&frame).expect("initial frame");
        frame.clear(Color::rgba(5, 6, 7, 8));
        (plane, frame)
    });
    for damage in [
        Damage::Region(Rect::new(-1, 1, 3, i32::MAX)),
        Damage::Unchanged,
    ] {
        info_span!("act", ?damage)
            .in_scope(|| plane.update(&frame, damage))
            .expect("presentation");
        let _assert = info_span!("assert").entered();
        // [-1, 2) x [1, 1 + MAX) intersects at the first two pixels of the second row.
        assert_eq!(
            plane.view().rgba,
            [
                1, 2, 3, 4, 1, 2, 3, 4, 1, 2, 3, 4, 5, 6, 7, 8, 5, 6, 7, 8, 1, 2, 3, 4,
            ]
        );
        assert_eq!(plane.view().damage, damage);
    }
    let previous = plane.view().rgba.to_vec();
    let resized = Framebuffer::new(2, 3).expect("transposed frame");
    for damage in [Damage::Region(Rect::new(0, 0, 2, 3)), Damage::Unchanged] {
        let rejected = info_span!("act", ?damage).in_scope(|| plane.update(&resized, damage));
        let _assert = info_span!("assert").entered();
        assert_eq!(
            rejected.expect_err("full frame required").kind(),
            std::io::ErrorKind::InvalidData
        );
        assert_eq!((plane.view().width, plane.view().height), (3, 2));
        assert_eq!(plane.view().rgba, previous);
    }
}

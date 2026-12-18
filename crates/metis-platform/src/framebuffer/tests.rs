use super::*;

#[test]
fn hex_handles_unicode_and_expands_short_channels() {
    for value in ["#a€aa", "#€aaa", "#💥aaaa", "#１２３", "#gggggg"] {
        assert_eq!(Color::from_hex(value), None);
    }
    assert_eq!(
        Color::from_hex("#f08c"),
        Some(Color::rgba(255, 0, 136, 204))
    );
    assert_eq!(
        Color::from_hex("#12345678"),
        Some(Color::rgba(18, 52, 86, 120))
    );
}

#[test]
fn clip_within_compares_the_writable_region_not_the_surface() {
    let mut fb = Framebuffer::new(10, 8).expect("small surface");
    assert!(fb.clip_within(Rect::new(0, 0, 10, 8)));
    assert!(fb.clip_within(Rect::new(-3, -3, 99, 99)));
    assert!(!fb.clip_within(Rect::new(0, 0, 9, 8)), "last column");
    assert!(!fb.clip_within(Rect::new(0, 1, 10, 7)), "first row");
    assert!(!fb.clip_within(Rect::new(1, 0, 10, 8)), "first column");
    assert!(!fb.clip_within(Rect::new(0, 0, 10, 7)), "last row");
    fb.render_clipped(Rect::new(2, 2, 4, 3), |narrowed| {
        assert!(narrowed.clip_within(Rect::new(2, 2, 4, 3)));
        assert!(narrowed.clip_within(Rect::new(1, 1, 6, 5)));
        assert!(!narrowed.clip_within(Rect::new(3, 2, 3, 3)));
        assert!(!narrowed.clip_within(Rect::new(2, 2, 4, 2)));
    });
    fb.render_clipped(Rect::new(20, 20, 4, 4), |outside| {
        assert!(outside.clip().is_empty());
        assert!(outside.clip_within(Rect::new(0, 0, 0, 0)));
    });
}

#[test]
fn only_full_alpha_replaces_its_destination() {
    assert!(Color::RED.is_opaque());
    assert!(!Color::rgba(1, 2, 3, 254).is_opaque());
    assert!(!Color::TRANSPARENT.is_opaque());
}

#[test]
fn allocation_rejects_unbounded_or_empty_surfaces() {
    for (width, height) in [(0, 1), (1, 0), (u32::MAX, u32::MAX), (4097, 4096)] {
        assert_eq!(
            Framebuffer::new(width, height)
                .expect_err("invalid dimensions")
                .code,
            ErrorCode::SurfaceAllocationError
        );
    }
}

#[test]
fn alpha_over_transparent_preserves_straight_color() {
    let mut fb = Framebuffer::new(2, 2).expect("small surface");
    fb.blend_pixel(0, 0, Color::rgba(200, 80, 10, 128));
    assert_eq!(fb.get_pixel(0, 0), Color::rgba(200, 80, 10, 128));
    fb.set_pixel(1, 0, Color::WHITE);
    fb.blend_pixel(1, 0, Color::rgba(0, 0, 0, 128));
    assert_eq!(fb.get_pixel(1, 0), Color::rgb(127, 127, 127));
    fb.set_pixel(1, 1, Color::rgba(0, 100, 0, 128));
    fb.blend_pixel(1, 1, Color::rgba(200, 0, 0, 128));
    // Alpha numerator 48896; channel numerators 6528000 and 1625600.
    assert_eq!(fb.get_pixel(1, 1), Color::rgba(134, 33, 0, 192));
    fb.set_pixel(i32::MAX, i32::MIN, Color::RED);
    assert_eq!(fb.get_pixel(0, 1), Color::TRANSPARENT);
    assert!(Rect::new(i32::MAX - 1, 0, 10, 1).contains(i32::MAX, 0));
}

//! The memo returns what a fresh render would: a thread's cache is its own,
//! so a scene drawn on a new thread is the oracle for the same scene drawn
//! after unrelated shadows on this one.

use super::{RENDERS, ShadowMask};
use crate::framebuffer::{Color, Framebuffer, Rect};
use crate::memo::Footprint;
use crate::rasterizer::{BoxShadow, CornerRadius, draw_box_shadow};
use std::mem::size_of;

fn surface() -> Framebuffer {
    let mut fb = Framebuffer::new(160, 120).expect("test surface");
    fb.clear(Color::rgb(236, 240, 244));
    fb
}

fn shadow(offset: (i32, i32), blur: u32, alpha: u8) -> BoxShadow {
    BoxShadow::new(offset.0, offset.1, blur, Color::rgba(15, 23, 42, alpha)).expect("bounded blur")
}

/// Shadows that differ in every keyed field from the first one.
fn scenes() -> Vec<(Rect, i32, BoxShadow)> {
    let base = Rect::new(30, 20, 80, 50);
    vec![
        (base, 12, shadow((0, 4), 16, 40)),
        (base, 12, shadow((0, 4), 16, 200)),
        (base, 12, shadow((3, -2), 16, 40)),
        (base, 12, shadow((0, 4), 6, 40)),
        (base, 4, shadow((0, 4), 16, 40)),
        (Rect::new(31, 20, 80, 50), 12, shadow((0, 4), 16, 40)),
        (Rect::new(30, 20, 81, 50), 12, shadow((0, 4), 16, 40)),
    ]
}

fn draw(scene: &[(Rect, i32, BoxShadow)]) -> Framebuffer {
    let mut fb = surface();
    for &(rect, radius, described) in scene {
        draw_box_shadow(
            &mut fb,
            rect,
            CornerRadius::clamped(radius, rect),
            described,
        );
    }
    fb
}

fn fresh(scene: Vec<(Rect, i32, BoxShadow)>) -> Framebuffer {
    std::thread::spawn(move || draw(&scene))
        .join()
        .expect("fresh thread")
}

#[test]
fn every_keyed_field_selects_its_own_mask() {
    let scenes = scenes();
    // Populate this thread's cache with every scene, then draw each again.
    draw(&scenes);
    for scene in &scenes {
        let cached = draw(std::slice::from_ref(scene));
        assert_eq!(cached.pixels(), fresh(vec![*scene]).pixels(), "{scene:?}");
    }
}

#[test]
fn a_repeated_shadow_renders_once() {
    let scene = [(Rect::new(10, 10, 60, 40), 8, shadow((0, 2), 10, 31))];
    let before = RENDERS.get();
    let first = draw(&scene);
    let second = draw(&scene);
    assert_eq!(RENDERS.get() - before, 1);
    assert_eq!(first.pixels(), second.pixels());
}

#[test]
fn a_clipped_hit_matches_the_full_shadow_inside_the_clip() {
    let scene = [(Rect::new(40, 30, 70, 40), 10, shadow((0, 4), 12, 90))];
    let full = draw(&scene);
    let region = Rect::new(20, 50, 90, 30);
    let mut clipped = surface();
    clipped.render_clipped(region, |fb| {
        for &(rect, radius, described) in &scene {
            draw_box_shadow(fb, rect, CornerRadius::clamped(radius, rect), described);
        }
    });
    let blank = surface();
    for y in 0..120_i32 {
        for x in 0..160_i32 {
            let inside = (region.x..region.x + region.width).contains(&x)
                && (region.y..region.y + region.height).contains(&y);
            let expected = if inside {
                full.get_pixel(x, y)
            } else {
                blank.get_pixel(x, y)
            };
            assert_eq!(clipped.get_pixel(x, y), expected, "({x}, {y})");
        }
    }
}

#[test]
fn a_shadow_outside_the_clip_is_not_rendered() {
    let before = RENDERS.get();
    let mut fb = surface();
    fb.render_clipped(Rect::new(0, 0, 10, 10), |fb| {
        let rect = Rect::new(100, 80, 30, 20);
        draw_box_shadow(
            fb,
            rect,
            CornerRadius::clamped(4, rect),
            shadow((0, 2), 4, 60),
        );
    });
    assert_eq!(RENDERS.get(), before);
    assert_eq!(fb.pixels(), surface().pixels());
}

#[test]
fn a_mask_retains_only_the_pixels_outside_the_border_box() {
    // A square-cornered box inside the surface covers exactly its own area.
    let rect = Rect::new(60, 60, 760, 225);
    let described = shadow((0, 0), 10, 120);
    let mask = ShadowMask::render(
        (900, 400),
        rect,
        CornerRadius::clamped(0, rect),
        described,
        &mut super::FieldScratch::default(),
    )
    .expect("the shadow is on the surface");
    let extent = mask.width * mask.rows.len();
    let hole = usize::try_from(rect.width * rect.height).expect("positive area");
    assert_eq!(mask.alphas.len(), extent - hole);
    assert!(
        mask.footprint() <= extent - hole + 16 * mask.rows.len() + size_of::<ShadowMask>(),
        "{} bytes for {extent} pixels",
        mask.footprint()
    );
}

#[test]
fn a_card_larger_than_a_generation_renders_once() {
    // Its extent is over 4 MiB, but the blur ring around it is a fraction.
    let scene = [(Rect::new(100, 100, 2400, 1800), 24, shadow((0, 8), 10, 60))];
    let draw_large = || {
        let mut fb = Framebuffer::new(2700, 2100).expect("large surface");
        fb.clear(Color::rgb(236, 240, 244));
        for &(rect, radius, described) in &scene {
            draw_box_shadow(
                &mut fb,
                rect,
                CornerRadius::clamped(radius, rect),
                described,
            );
        }
        fb
    };
    let before = RENDERS.get();
    let first = draw_large();
    let second = draw_large();
    assert_eq!(RENDERS.get() - before, 1);
    assert_eq!(first.pixels(), second.pixels());
}

#[test]
fn release_shadow_cache_frees_masks_and_scratch_and_misses_reuse_scratch() {
    let mut fb = surface();
    super::super::release_shadow_cache();

    let first = Rect::new(40, 20, 60, 40);
    let second = Rect::new(45, 20, 60, 40);
    let blurred = shadow((0, 4), 16, 60);
    draw_box_shadow(&mut fb, first, CornerRadius::clamped(8, first), blurred);
    let (ptr_after_first, cap_after_first) = super::super::SHADOWS.with_borrow(|state| {
        (
            state.scratch.profiles_ptr(),
            state.scratch.profiles_capacity(),
        )
    });
    assert!(cap_after_first > 0);
    draw_box_shadow(&mut fb, second, CornerRadius::clamped(8, second), blurred);
    let (ptr_after_second, cap_after_second) = super::super::SHADOWS.with_borrow(|state| {
        (
            state.scratch.profiles_ptr(),
            state.scratch.profiles_capacity(),
        )
    });
    assert_eq!(
        ptr_after_first, ptr_after_second,
        "repeated misses reuse FieldScratch"
    );
    assert_eq!(cap_after_first, cap_after_second);

    let before_release = RENDERS.get();
    super::super::SHADOWS.with_borrow(|state| {
        assert!(state.masks.retained_bytes() > 0);
        assert!(state.masks.capacity() > 0);
    });
    super::super::release_shadow_cache();
    super::super::SHADOWS.with_borrow(|state| {
        assert_eq!(state.masks.retained_bytes(), 0);
        assert_eq!(state.masks.capacity(), 0);
        assert_eq!(state.scratch.retained_bytes(), 0);
    });
    draw_box_shadow(&mut fb, first, CornerRadius::clamped(8, first), blurred);
    assert_eq!(RENDERS.get() - before_release, 1);

    let mut large_fb = Framebuffer::new(1100, 1100).expect("large test surface");
    large_fb.clear(Color::WHITE);
    let large = Rect::new(200, 200, 600, 600);
    draw_box_shadow(
        &mut large_fb,
        large,
        CornerRadius::clamped(250, large),
        shadow((0, 0), BoxShadow::MAX_BLUR, 80),
    );
    let retained = super::super::SHADOWS.with_borrow(|state| state.scratch.retained_bytes());
    assert!(
        retained <= super::FieldScratch::retained_bound(),
        "oversized blur left {retained} scratch bytes"
    );
    super::super::release_shadow_cache();
}

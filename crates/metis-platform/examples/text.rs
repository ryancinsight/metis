//! Standalone default-feature consumer for the platform registry release.
use metis_platform::typeface::{GlyphWeight, TextSize, TextStyle, draw_text};
use metis_platform::{Color, Framebuffer, Rect};

fn main() {
    let mut regular = None;
    for weight in [GlyphWeight::Regular, GlyphWeight::Bold] {
        let ink = Color::rgb(21, 97, 173);
        let style =
            TextStyle::new(ink, TextSize::new(24.0).expect("valid em size")).with_weight(weight);
        let mut full = Framebuffer::new(128, 48).expect("small framebuffer");
        let mut part = Framebuffer::new(128, 48).expect("small framebuffer");
        draw_text(&mut full, 5, 4, "Métis", style);
        let cut = Rect::new(12, 8, 28, 14);
        part.render_clipped(cut, |fb| draw_text(fb, 5, 4, "Métis", style));

        let mut inside = 0;
        let mut outside = 0;
        for y in 0..48 {
            for x in 0..128 {
                let pixel = full.get_pixel(x, y);
                let clipped = part.get_pixel(x, y);
                if (12..40).contains(&x) && (8..22).contains(&y) {
                    assert_eq!(clipped, pixel);
                    inside += usize::from(pixel == ink);
                } else {
                    assert_eq!(clipped, Color::TRANSPARENT);
                    outside += usize::from(pixel == ink);
                }
            }
        }
        assert!(inside > 0 && outside > 0);
        if let Some(previous) = regular.as_deref() {
            assert_ne!(full.pixels(), previous);
        }
        regular = Some(full.pixels().to_vec());
    }
}

//! Compare the public text renderer with integer areas from the embedded fonts.
use metis_platform::{
    Color, Framebuffer, Rect,
    typeface::{GlyphWeight, TextSize, TextStyle, draw_text},
};
use tracing::info_span;

// Atkinson Hyperlegible U+007C (glyph 136) is one rectangle. In both fonts,
// head gives 1000 units/em, hhea gives ascender 950, and glyf spans y=-161..668
// above the baseline. Each test supplies x limits from glyf and advance from hmtx.
#[test]
fn regular_bars_round_exact_half_pixels_up() {
    verify_bars(GlyphWeight::Regular, [76, 157, 233]);
}

#[test]
fn bold_bars_round_exact_half_pixels_up() {
    verify_bars(GlyphWeight::Bold, [44, 190, 234]);
}

fn verify_bars(weight: GlyphWeight, [left, right, advance]: [i32; 3]) {
    let _trace = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    let full = Rect::new(0, 0, 68, 155);
    // Binary scales make every outline coordinate exact. Exercise both pens,
    // negative origins, a damage clip cutting both stems and a smaller em.
    for (units, dx, dy, clip) in [
        (8, 0, 0, full),
        (8, -12, -38, full),
        (8, 1, 1, Rect::new(15, 42, 28, 79)),
        (32, 0, 0, full),
    ] {
        let _case = info_span!("bars", ?weight, units, dx, dy, ?clip).entered();
        let (mut fb, style) = info_span!("arrange").in_scope(|| {
            let size = TextSize::new(1000.0 / f64::from(units)).expect("valid em");
            let style = TextStyle::new(Color::rgb(18, 70, 130), size).with_weight(weight);
            (Framebuffer::new(68, 155).expect("bar surface"), style)
        });
        info_span!("act").in_scope(|| {
            fb.render_clipped(clip, |target| draw_text(target, dx, dy, "||", style));
        });
        info_span!("assert").in_scope(|| {
            let overlap =
                |i: i32, lo: i32, hi: i32| (hi.min((i + 1) * units) - lo.max(i * units)).max(0);
            for y in 0..full.height {
                let height = overlap(y - dy, 950 - 668, 950 + 161);
                for x in 0..full.width {
                    // No pixel intersects both stems, so their areas add.
                    let width = overlap(x - dx, left, right)
                        + overlap(x - dx, advance + left, advance + right);
                    let area = width * height;
                    let square = units * units;
                    let alpha = u8::try_from((255 * area + square / 2) / square)
                        .expect("one pixel at most");
                    let expected = if alpha > 0 && clip.contains(x, y) {
                        Color::rgba(18, 70, 130, alpha)
                    } else {
                        Color::TRANSPARENT
                    };
                    assert_eq!(fb.get_pixel(x, y), expected, "{weight:?} at ({x},{y})");
                }
            }
        });
    }
}

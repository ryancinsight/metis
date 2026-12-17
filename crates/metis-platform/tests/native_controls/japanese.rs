//! Mixed text measurement, raster and pointer tests through public entry points.
use super::{Control, NativeDriver, Panel, WindowEvent, center, info_span, reset, trace};
use metis_platform::{
    Color, Framebuffer,
    typeface::{GlyphWeight, TextSize, TextStyle, draw_text},
};

#[test]
fn mixed_text_uses_weighted_primary_and_full_and_half_width_fallback() {
    let _trace = trace();
    // Independent hmtx and unitsPerEm values from fontTools 4.69.1.
    for (weight, latin) in [(GlyphWeight::Regular, 626.), (GlyphWeight::Bold, 690.)] {
        for size in [13., 16., 37.5] {
            let style = info_span!("arrange", ?weight, size).in_scope(|| {
                TextStyle::new(Color::BLACK, TextSize::new(size).expect("valid size"))
                    .with_weight(weight)
            });
            let (mixed, partial, line) = info_span!("act").in_scope(|| {
                (
                    style.advance("A東京\nｱ"),
                    style.advance("大阪"),
                    style.line_height(),
                )
            });
            info_span!("assert").in_scope(|| {
                let scale = size / 1000.;
                assert_eq!(mixed.to_bits(), ((latin + 2500.) * scale).to_bits());
                assert_eq!(partial.to_bits(), (2000. * scale).to_bits());
                assert_eq!(line.to_bits(), (1240. * scale).to_bits());
            });
        }
    }
}

fn render(style: TextStyle, text: &str, x: i32, y: i32) -> Framebuffer {
    let mut fb = Framebuffer::new(128, 48).expect("frame");
    fb.clear(Color::WHITE);
    draw_text(&mut fb, x, y, text, style);
    fb
}

#[test]
fn mixed_run_clipping_and_weight_preserve_visible_ink() {
    let _trace = trace();
    let mut regular = None;
    for weight in [GlyphWeight::Regular, GlyphWeight::Bold] {
        let style = info_span!("arrange", ?weight).in_scope(|| {
            TextStyle::new(Color::BLACK, TextSize::new(21.5).expect("valid size"))
                .with_weight(weight)
        });
        let text = "A東京ｱ";
        let (full, shifted, missing, again) = info_span!("act").in_scope(|| {
            (
                render(style, text, 5, 7),
                render(style, text, -17, -4),
                render(style, "A\u{10ffff}\u{10ffff}\u{10ffff}", 5, 7),
                render(style, text, 5, 7),
            )
        });
        info_span!("assert").in_scope(|| {
            let extent = style.extent(5, 7, text).expect("bounds");
            assert_ne!(full.pixels(), missing.pixels());
            assert_eq!(full.pixels(), again.pixels());
            let mut ink = 0;
            for y in 0..48 {
                for x in 0..128 {
                    let color = full.get_pixel(x, y);
                    if color != Color::WHITE {
                        assert!(extent.contains(x, y));
                    }
                    if x >= 22 && y >= 11 {
                        ink += usize::from(color != Color::WHITE);
                        assert_eq!(shifted.get_pixel(x - 22, y - 11), color, "{x},{y}");
                    }
                }
            }
            assert!(ink > 0);
            if let Some(prev) = &regular {
                assert_ne!(full.pixels(), prev);
            }
        });
        regular = Some(full.pixels().to_vec());
    }
}

#[test]
fn field_pointer_ties_use_full_em_boundaries_at_both_scales() {
    let _trace = trace();
    for (dpi, em) in [(96, 16), (144, 24)] {
        let mut driver = info_span!("arrange", dpi).in_scope(|| {
            let panel = Panel::new(
                640,
                380,
                "Input",
                [Control::text_input(1, "City", "東京")],
                reset,
            )
            .expect("panel");
            NativeDriver::new(panel).expect("initial frame")
        });
        driver
            .dispatch(&[WindowEvent::DpiChanged { dpi }])
            .expect("scale");
        let b = driver.application().controls().bounds(1).expect("bounds");
        // The inset is two layout units, one em. The exact midpoint belongs
        // to the following caret. UTF-8 advances by three bytes per Han scalar.
        for (dx, byte) in [
            (em / 2 - 1, 0),
            (em / 2, 3),
            (3 * em / 2 - 1, 3),
            (3 * em / 2, 6),
        ] {
            info_span!("act", dx).in_scope(|| {
                driver
                    .click(b.x + em + dx, center(b).1)
                    .expect("field click");
            });
            info_span!("assert").in_scope(|| {
                assert_eq!(
                    driver.application().controls().text_selection(1),
                    Some(byte..byte)
                );
                assert_eq!(driver.application().controls().text(1), Some("東京"));
            });
        }
    }
}

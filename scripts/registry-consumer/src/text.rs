//! Exact coverage oracle from the two bundled Atkinson Hyperlegible fonts.
use metis_platform::{
    Color, Framebuffer, Rect,
    typeface::{GlyphWeight, TextSize, TextStyle, draw_text},
};
use metis_ui_lang::{ComputedStyle, LayoutViewport, compute_layout, parse_markup};

// The sfnt head and hhea tables give 1000 units/em and an ascender of 950.
// U+007C maps to glyph 136. The four on-curve points in its glyf record
// form a rectangle. Both weights have y = -161..668 (design units, y up).
// These are the two x intervals and hmtx advances read directly from the files.
// At 125 px/em or 31.25 px/em every design unit is a binary fraction.
fn metrics(weight: GlyphWeight) -> (i32, i32, i32) {
    match weight {
        GlyphWeight::Regular => (76, 157, 233),
        GlyphWeight::Bold => (44, 190, 234),
    }
}

// Intersect a unit pixel with a bar using integer coordinates in font units.
// The denominator is the full pixel area. Opaque ink rounds half up to a byte.
pub fn bar_alpha(x: i32, y: i32, units: i32, pen: i32, weight: GlyphWeight) -> u8 {
    let (left, right, _) = metrics(weight);
    let overlap =
        |i: i32, low: i32, high: i32| ((units * (i + 1)).min(high) - (units * i).max(low)).max(0);
    let area = overlap(x, pen + left, pen + right) * overlap(y, 950 - 668, 950 + 161);
    let full = units * units;
    u8::try_from((area * 255 + full / 2) / full).expect("coverage byte")
}

fn bars(weight: GlyphWeight, css: &str) -> usize {
    let markup = format!(
        "<label id='bars' style='width:68px;height:155px;color:#124682;font-size:125px;font-weight:{css}'>||</label>"
    );
    let doc = parse_markup(&markup).expect("label");
    assert!(compute_layout(&doc, LayoutViewport::new(-1, 155)).is_err());
    let display = compute_layout(&doc, LayoutViewport::new(68, 155)).expect("label layout");
    assert_eq!(display.element_rect("bars"), Some(Rect::new(0, 0, 68, 155)));
    let mut surface = Framebuffer::new(68, 155).expect("label surface");
    display.render_to(&mut surface);
    let mut direct = Framebuffer::new(68, 155).expect("direct surface");
    let style = TextStyle::new(
        Color::rgb(0x12, 0x46, 0x82),
        TextSize::new(125.).expect("size"),
    )
    .with_weight(weight);
    let (_, _, advance) = metrics(weight);
    assert_eq!(style.advance("||"), f64::from(2 * advance) / 8.);
    assert_eq!(style.line_height(), 155.);
    draw_text(&mut direct, 0, 0, "||", style);
    let mut checked = 0;
    for y in 0..155 {
        for x in 0..68 {
            // The two bars are disjoint, including their antialiased edges.
            let alpha = bar_alpha(x, y, 8, 0, weight) + bar_alpha(x, y, 8, advance, weight);
            let expected = if alpha == 0 {
                Color::TRANSPARENT
            } else {
                Color::rgba(0x12, 0x46, 0x82, alpha)
            };
            assert_eq!(
                surface.get_pixel(x, y),
                expected,
                "markup {weight:?} at ({x},{y})"
            );
            assert_eq!(
                direct.get_pixel(x, y),
                expected,
                "drawing {weight:?} at ({x},{y})"
            );
            checked += 2;
        }
    }
    checked
}

// The matching M PLUS fullwidth glyphs each advance exactly one em.
// Compare the two independently positioned cells to exclude a shared missing box.
fn cities(weight: GlyphWeight) -> usize {
    let style = TextStyle::new(Color::BLACK, TextSize::new(32.).expect("size")).with_weight(weight);
    let render = |name: &str| {
        assert_eq!(style.advance(name), 64.);
        let mut surface = Framebuffer::new(64, 40).expect("city surface");
        draw_text(&mut surface, 0, 0, name, style);
        surface
    };
    let tokyo = render("東京");
    let osaka = render("大阪");
    let mut differences = [0; 2];
    for (cell, count) in differences.iter_mut().enumerate() {
        let mut ink = [false; 2];
        for y in 0..40 {
            let start = i32::try_from(cell).expect("cell index") * 32;
            for x in start..start + 32 {
                let a = tokyo.get_pixel(x, y);
                let b = osaka.get_pixel(x, y);
                ink[0] |= a.a > 0;
                ink[1] |= b.a > 0;
                *count += usize::from(a != b);
            }
        }
        assert_eq!(ink, [true, true]);
        assert!(*count > 0, "collapsed city glyph in cell {cell}");
    }
    differences.iter().sum()
}

pub fn check() {
    for px in [f64::NAN, f64::INFINITY, -1., 0., TextSize::MAX.next_up()] {
        assert!(TextSize::new(px).is_none());
    }
    assert_eq!(
        TextSize::new(TextSize::MAX).map(TextSize::pixels),
        Some(TextSize::MAX)
    );
    assert!(ComputedStyle::parse("overflow:scroll").is_err());
    assert!(parse_markup("<label>bad</screen>").is_err());
    for (weight, css) in [
        (GlyphWeight::Regular, "normal"),
        (GlyphWeight::Bold, "bold"),
    ] {
        let _case = tracing::info_span!("text", ?weight).entered();
        let pixels = bars(weight, css);
        let differences = cities(weight);
        assert_eq!(pixels, 2 * 68 * 155);
        tracing::info!(
            pixels,
            differences,
            "bar coverage and fallback cells verified"
        );
    }
}

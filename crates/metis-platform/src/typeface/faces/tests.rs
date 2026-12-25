//! Independent M PLUS 1p 1.062 references from fontTools 4.69.1.
//! The Windows BMP cmap gives glyph IDs. `AreaPen` integrates quadratic
//! outlines analytically. Multiplying by 12 gives exact integers here.

use crate::typeface::tests::{darkness, rasterized_area};
use crate::typeface::{
    GlyphId, GlyphWeight, TextSize, TextStyle, draw_text,
    faces::{Cascade, FaceId},
    glyph_cache::GlyphKey,
};
use crate::{Color, Framebuffer};
use tracing::info_span;

fn trace() -> tracing::subscriber::DefaultGuard {
    tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    )
}

#[test]
fn japanese_reference_ids_advances_and_outline_areas_reach_the_frame() {
    let _trace = trace();
    for (weight, twelfths) in [
        (
            GlyphWeight::Regular,
            [3_958_596, 3_217_991, 2_128_620, 4_139_783],
        ),
        (
            GlyphWeight::Bold,
            [5_969_892, 5_148_069, 3_467_051, 6_445_301],
        ),
    ] {
        for ((ch, index), area) in [('東', 5007), ('京', 3113), ('大', 3906), ('阪', 7701)]
            .into_iter()
            .zip(twelfths)
        {
            let _case = info_span!("glyph", ?weight, ?ch, index).entered();
            let (style, mut fb) = info_span!("arrange").in_scope(|| {
                let style = TextStyle::new(Color::BLACK, TextSize::new(37.5).expect("size"))
                    .with_weight(weight);
                let mut fb = Framebuffer::new(56, 56).expect("frame");
                fb.clear(Color::WHITE);
                (style, fb)
            });
            let selected = info_span!("act").in_scope(|| {
                draw_text(&mut fb, 5, 4, ch.encode_utf8(&mut [0; 4]), style);
                Cascade::new(weight).resolve(ch)
            });
            info_span!("assert").in_scope(|| {
                assert_eq!(selected.source, FaceId::MPlus(weight));
                assert_eq!(selected.id.index(), index);
                assert_eq!(selected.advance(), 1000);
                let scale = style.size.pixels() / 1000.;
                let (flat_area, perimeter) = rasterized_area(
                    selected.face,
                    selected.id,
                    style.size.pixels(),
                    (5., 950_f64.mul_add(scale, 4.)),
                );
                let expected = f64::from(area) / 12. * scale * scale;
                // These eight outlines have one winding sign and no
                // overlap. Signed area is not a general fill oracle for
                // the fallback family (see the point test for 赤).
                // Each chord moves the curve by <= 1/256 px. Bound the
                // area loss by displacement times perimeter.
                assert!((flat_area - expected).abs() <= perimeter / 256.);
                // Vertical midpoint quadrature shifts either endpoint of
                // each ink interval by at most half a sample. Integrating
                // the count of endpoints along x gives the total absolute
                // horizontal edge projection, at most the perimeter.
                // One alpha rounding per pixel contributes <= 1/510 px².
                let rows = f64::from(crate::typeface::raster::NONZERO_SUBROWS);
                let [x0, y0, x1, y1] = selected
                    .face
                    .glyph_bounds(selected.id)
                    .expect("valid offsets")
                    .expect("ink");
                let span = |start: i16, end: i16, offset: f64| {
                    f64::from(end).mul_add(scale, offset).ceil()
                        - f64::from(start).mul_add(scale, offset).floor()
                };
                let cells = span(x0, x1, 5.) * span(-y1, -y0, 950_f64.mul_add(scale, 4.));
                let bound = perimeter / 256. + perimeter / (2. * rows) + cells / 510.;
                let actual = darkness(&fb);
                assert!(
                    (actual - expected).abs() <= bound,
                    "{ch} {actual} vs {expected} ± {bound}"
                );
            });
        }
    }
}

#[test]
fn every_selected_fallback_fits_the_primary_metrics_and_decodes() {
    let _trace = trace();
    for weight in [GlyphWeight::Regular, GlyphWeight::Bold] {
        let run = info_span!("arrange", ?weight).in_scope(|| Cascade::new(weight));
        let count = info_span!("act").in_scope(|| {
            let mut count = 0;
            let mut outline = crate::typeface::raster::Outline::default();
            let transform = crate::typeface::glyf::Transform::device(1., 0., 0.);
            for ch in '\0'..='\u{ffff}' {
                let chosen = run.resolve(ch);
                let primary = weight.face().glyph(ch);
                if chosen.source == FaceId::Atkinson(weight) {
                    assert_eq!(chosen.id, primary, "{ch:?}");
                    continue;
                }
                assert_eq!(primary, GlyphId::NOTDEF);
                assert_ne!(chosen.id, GlyphId::NOTDEF);
                assert_eq!(chosen.face.units_per_em(), weight.face().units_per_em());
                if !('א'..='ת').contains(&ch) {
                    assert!(matches!(chosen.advance(), 500 | 1000));
                }
                count += 1;
                outline.clear();
                chosen
                    .face
                    .outline(chosen.id, &transform, &mut outline)
                    .expect("valid outline");
                let Some([left, low, right, high]) =
                    chosen.face.glyph_bounds(chosen.id).expect("bounds")
                else {
                    assert_eq!(ch, '\u{3000}');
                    continue;
                };
                assert!(left >= weight.face().min_x() && right <= weight.face().max_x());
                assert!(low >= weight.face().min_y() && high <= weight.face().max_y());
                let bounds = outline.bounds().expect("visible glyph");
                assert!(
                    bounds.left >= i32::from(left) && bounds.right <= i32::from(right),
                    "{ch:?} header {left},{low},{right},{high} bounds {bounds:?}"
                );
                assert!(
                    bounds.top >= -i32::from(high) && bounds.bottom <= -i32::from(low),
                    "{ch:?} header {left},{low},{right},{high} bounds {bounds:?}"
                );
            }
            count
        });
        info_span!("assert").in_scope(|| {
            assert_eq!(count, 5497 + 27);
            let missing = run.resolve('😀');
            assert_eq!(missing.source, FaceId::Atkinson(weight));
            assert_eq!(missing.id, GlyphId::NOTDEF);
            let key = |source| GlyphKey::new(source, GlyphId(15), 0.016, 3., 16., 255);
            assert_ne!(key(FaceId::Atkinson(weight)), key(FaceId::MPlus(weight)));
        });
    }
}

#[test]
fn hebrew_letters_have_distinct_ink_and_their_own_horizontal_metrics() {
    let _trace = trace();
    // Independent Windows BMP cmap and hmtx readings, in Unicode order.
    for (weight, widths) in [
        (
            GlyphWeight::Regular,
            [
                563, 553, 528, 533, 612, 362, 422, 612, 583, 352, 478, 507, 492, 612, 620, 362,
                422, 632, 575, 557, 562, 533, 552, 632, 473, 635, 622,
            ],
        ),
        (
            GlyphWeight::Bold,
            [
                595, 575, 560, 555, 641, 391, 446, 641, 615, 381, 505, 541, 526, 641, 653, 391,
                446, 651, 583, 581, 586, 565, 576, 651, 500, 663, 651,
            ],
        ),
    ] {
        let _span = info_span!("letters", ?weight).entered();
        let style = info_span!("arrange").in_scope(|| {
            TextStyle::new(Color::BLACK, TextSize::new(32.).expect("size")).with_weight(weight)
        });
        let paint = |ch: char| {
            let mut fb = Framebuffer::new(48, 48).expect("frame");
            fb.clear(Color::WHITE);
            draw_text(&mut fb, 4, 4, ch.encode_utf8(&mut [0; 4]), style);
            fb.pixels().to_vec()
        };
        let mut seen = std::collections::HashSet::from([paint('😀'), paint(' ')]);
        for (i, (ch, width)) in ('א'..='ת').zip(widths).enumerate() {
            let (pixels, advance) = info_span!("act", ?ch)
                .in_scope(|| (paint(ch), style.advance(ch.encode_utf8(&mut [0; 4]))));
            info_span!("assert", ?ch).in_scope(|| {
                assert!(seen.insert(pixels), "{ch} repeats missing or earlier glyph");
                assert_eq!(
                    advance.to_bits(),
                    (f64::from(width) * (32.0_f64 / 1000.)).to_bits()
                );
                let chosen = Cascade::new(weight).resolve(ch);
                assert_eq!(chosen.source, FaceId::MPlus(weight));
                assert_eq!(usize::from(chosen.id.index()), 1220 + i);
            });
        }
    }
}

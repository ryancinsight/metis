use super::{
    AffineTransform, Color, Framebuffer, ImagePlacement, ImageSampling, ImageTransform,
    RasterImage, Rect, trace,
};
use metis_platform::{DeviceRect, TexelRect};

fn accepted(result: metis_core::error::Result<AffineTransform>, expected: [f64; 6]) {
    let mapping = result.expect("representable inverse");
    assert_eq!(
        mapping.coefficients().map(f64::to_bits),
        expected.map(f64::to_bits)
    );
}

fn rejected(result: metis_core::error::Result<AffineTransform>) {
    let error = result.expect_err("non-finite inverse");
    assert_eq!(error.code, metis_core::error::ErrorCode::RenderFailure);
}

#[test]
fn affine_rank_rejects_exactly_dependent_rows() {
    let _trace = trace();
    // Each column has the same bottom/top ratio, exactly a signed power of two.
    let cases = tracing::info_span!("arrange").in_scope(|| {
        [
            [0.1, 0.1, 0.1, 0.1],
            [0.1, -0.2, 0.7, -1.4],
            [1.1, 2.2, -0.3, -0.6],
            [0.1 * 2.0_f64.powi(500), 0.2, 0.7, 1.4 * 2.0_f64.powi(-500)],
            [-0.0, 0.0, 1.0, -2.0],
        ]
    });
    for [a, b, c, d] in cases {
        let result = tracing::info_span!("act", a, b, c, d)
            .in_scope(|| AffineTransform::new(a, b, c, d, 0.0, 0.0));
        tracing::info_span!("assert").in_scope(|| {
            let error = result.expect_err("rank one");
            assert_eq!(error.code, metis_core::error::ErrorCode::RenderFailure);
        });
    }
}

#[test]
fn affine_rank_retains_adjacent_invertible_transforms() {
    let _trace = trace();
    let scale = 1.1_f64;
    let image = tracing::info_span!("arrange").in_scope(|| {
        RasterImage::new(2, 1, vec![Color::RED, Color::BLUE]).expect("distinct texels")
    });
    for d in [scale.next_down(), scale.next_up()] {
        for (tx, ty) in [(0.0, 0.0), (-0.25, -0.25 - (d - scale) / 4.0)] {
            let pixel = tracing::info_span!("act", d).in_scope(|| {
                let mapping = AffineTransform::new(scale, scale, scale, d, tx, ty)
                    .expect("nonzero determinant on either side");
                let placement = ImagePlacement::new(
                    image.clone(),
                    TexelRect::new(Rect::new(0, 0, 2, 1)),
                    DeviceRect::new(Rect::new(0, 0, 1, 1)),
                    ImageSampling::Nearest,
                )
                .expect("full crop")
                .with_transform(ImageTransform::Affine(mapping));
                let mut surface = Framebuffer::new(1, 1).expect("destination");
                placement.render_to(&mut surface);
                surface.get_pixel(0, 0)
            });
            // (d - scale)y = tx - ty, so y is exactly 0 or 1/4. Either way
            // x = (0.5 - tx) / scale - y lies strictly between 0 and 1/2.
            // Rounding both translated centres first would lose the 1/4.
            tracing::info_span!("assert").in_scope(|| assert_eq!(pixel, Color::RED));
        }
    }
}

#[test]
fn affine_rank_checks_diagonal_inverse_range() {
    let _trace = trace();
    let powers =
        tracing::info_span!("arrange").in_scope(|| [2.0_f64.powi(-600), 2.0_f64.powi(600)]);
    for s in powers {
        let result =
            tracing::info_span!("act").in_scope(|| AffineTransform::new(s, 0.0, 0.0, s, 0.5, 0.5));
        tracing::info_span!("assert").in_scope(|| accepted(result, [s, 0.0, 0.0, s, 0.5, 0.5]));
    }
    for (s, t) in [(2.0_f64.powi(-1023), 2.0), (f64::from_bits(1), 0.0)] {
        let result =
            tracing::info_span!("act").in_scope(|| AffineTransform::new(s, 0.0, 0.0, 1.0, t, 0.0));
        tracing::info_span!("assert").in_scope(|| rejected(result));
    }
}

#[test]
fn affine_rank_keeps_representable_solutions_at_extreme_scales() {
    let _trace = trace();
    let large = 2.0_f64.powi(600);
    let small = 1.0 / large;
    let cases = tracing::info_span!("arrange").in_scope(|| {
        [
            // Both the inverse linear part and the translation are finite, even
            // though subtracting unscaled determinant products is out of range.
            [large, large, -large, large, 0.5, 0.5],
            [small, small, -small, small, 0.5, 0.5],
            // The linear determinant fits. The numerator of inverse ty does not.
            [large, 1.0, 0.0, 1.0, 0.0, large],
            // Avoid losing the small coefficients while normalizing the large one.
            [large, small, large, -small, 0.0, 0.0],
            [large, 0.0, 1.0, small, 0.0, 0.0],
        ]
    });
    for [a, b, c, d, tx, ty] in cases {
        let result = tracing::info_span!("act", a, b, c, d, tx, ty)
            .in_scope(|| AffineTransform::new(a, b, c, d, tx, ty));
        tracing::info_span!("assert").in_scope(|| accepted(result, [a, b, c, d, tx, ty]));
    }
}

#[test]
fn affine_rank_preserves_an_unchanged_axis_at_exact_texel_ties() {
    let _trace = trace();
    let image = tracing::info_span!("arrange").in_scope(|| {
        let pixels = (0..22).map(|i| Color::rgb(i, 0, 0)).collect();
        RasterImage::new(22, 1, pixels).expect("horizontal indices")
    });
    let surface = tracing::info_span!("act").in_scope(|| {
        let mapping = AffineTransform::new(1.0, 0.0, 0.0, 2.0, 0.0, 0.0).expect("double height");
        let placement = ImagePlacement::new(
            image,
            TexelRect::new(Rect::new(0, 0, 22, 1)),
            DeviceRect::new(Rect::new(0, 0, 11, 1)),
            ImageSampling::Nearest,
        )
        .expect("horizontal crop")
        .with_transform(ImageTransform::Affine(mapping));
        let mut surface = Framebuffer::new(11, 1).expect("destination");
        placement.render_to(&mut surface);
        surface
    });
    tracing::info_span!("assert").in_scope(|| {
        for x in 0..11 {
            // The destination centre hits source coordinate (x + 1/2)*22/11.
            assert_eq!(i32::from(surface.get_pixel(x, 0).r), 2 * x + 1);
        }
    });
}

#[test]
fn affine_rank_keeps_the_pixel_centre_at_the_top_edge() {
    let _trace = trace();
    let image = tracing::info_span!("arrange").in_scope(|| {
        RasterImage::new(2, 1, vec![Color::RED, Color::BLUE]).expect("distinct texels")
    });
    for d in [1.0_f64.next_down(), 1.0_f64.next_up()] {
        let surface = tracing::info_span!("act").in_scope(|| {
            let mapping = AffineTransform::new(3.0, 1.0, 3.0, d, 0.0, 0.0).expect("full rank");
            let placement = ImagePlacement::new(
                image.clone(),
                TexelRect::new(Rect::new(0, 0, 2, 1)),
                DeviceRect::new(Rect::new(0, 0, 1, 3)),
                ImageSampling::Nearest,
            )
            .expect("full crop")
            .with_transform(ImageTransform::Affine(mapping));
            let mut surface = Framebuffer::new(1, 3).expect("destination");
            placement.render_to(&mut surface);
            surface
        });
        // At (1/2, 1/6), three times the second equation minus the first
        // forces source y = 0. Only the first pixel lands in the image.
        tracing::info_span!("assert").in_scope(|| {
            assert_eq!(surface.get_pixel(0, 0), Color::RED);
            assert_ne!(surface.get_pixel(0, 1), Color::RED);
        });
    }
}

#[test]
fn affine_rank_preserves_mixed_scale_inverse_translation() {
    let _trace = trace();
    let scale = tracing::info_span!("arrange").in_scope(|| 2.0_f64.powi(600));
    // a*ty = 2^1200 overflows in isolation, but the determinant is
    // 2^400 - 2^-600. All six inverse coefficients have magnitude < 2^801.
    let result = tracing::info_span!("act").in_scope(|| {
        AffineTransform::new(scale, scale.recip(), 1.0, 2.0_f64.powi(-200), 0.0, scale)
    });
    tracing::info_span!("assert").in_scope(|| {
        accepted(
            result,
            [scale, scale.recip(), 1.0, 2.0_f64.powi(-200), 0.0, scale],
        );
    });
}

#[test]
fn affine_rank_preserves_a_shared_rational_edge() {
    let _trace = trace();
    let image = tracing::info_span!("arrange").in_scope(|| {
        RasterImage::new(2, 1, vec![Color::RED, Color::BLUE]).expect("distinct texels")
    });
    for d in [9.0_f64.next_down(), 9.0_f64.next_up()] {
        let surface = tracing::info_span!("act").in_scope(|| {
            let mapping = AffineTransform::new(5.0, 9.0, 5.0, d, 0.0, 0.0).expect("full rank");
            let placement = ImagePlacement::new(
                image.clone(),
                TexelRect::new(Rect::new(0, 0, 2, 1)),
                DeviceRect::new(Rect::new(0, 0, 3, 5)),
                ImageSampling::Nearest,
            )
            .expect("full crop")
            .with_transform(ImageTransform::Affine(mapping));
            let mut surface = Framebuffer::new(3, 5).expect("destination");
            placement.render_to(&mut surface);
            surface
        });
        // 5*(3/10) = 9*(1/6) exactly, hence source (1/30, 0).
        tracing::info_span!("assert").in_scope(|| assert_eq!(surface.get_pixel(0, 1), Color::RED));
    }
}

#[test]
fn affine_rank_subnormal_shear_selects_opposite_sides_of_a_tie() {
    let _trace = trace();
    let image = tracing::info_span!("arrange").in_scope(|| {
        RasterImage::new(2, 1, vec![Color::RED, Color::BLUE]).expect("distinct texels")
    });
    // On the central column the exact horizontal coordinate is 1/2 - shear*y.
    // At the first centre the correction is smaller than any subnormal.
    let step = f64::from_bits(1);
    for (shear, expected) in [(step, Color::RED), (0.0, Color::BLUE), (-step, Color::BLUE)] {
        let surface = tracing::info_span!("act", shear).in_scope(|| {
            let mapping =
                AffineTransform::new(1.0, 0.0, shear, 1.0, 0.0, 0.0).expect("unit determinant");
            let placement = ImagePlacement::new(
                image.clone(),
                TexelRect::new(Rect::new(0, 0, 2, 1)),
                DeviceRect::new(Rect::new(0, 0, 3, 5)),
                ImageSampling::Nearest,
            )
            .expect("full crop")
            .with_transform(ImageTransform::Affine(mapping));
            let mut surface = Framebuffer::new(3, 5).expect("destination");
            placement.render_to(&mut surface);
            surface
        });
        tracing::info_span!("assert").in_scope(|| {
            for y in 0..5 {
                assert_eq!(surface.get_pixel(0, y), Color::RED);
                assert_eq!(surface.get_pixel(1, y), expected);
                assert_eq!(surface.get_pixel(2, y), Color::BLUE);
            }
        });
    }
}

#[test]
fn affine_rank_clipped_reversed_shears_match_cell_inequalities() {
    let _trace = trace();
    let image = tracing::info_span!("arrange").in_scope(|| {
        let pixels = (0..5)
            .flat_map(|j| (0..7).map(move |i| Color::rgb(i, j, 191)))
            .collect();
        RasterImage::new(7, 5, pixels).expect("indexed source")
    });
    for k in -3..=3 {
        // x' = 1 - x + k*y/2, y' = y. The negative determinant reverses
        // horizontal steps. Clip two columns and one row off the leading edge.
        let surface = tracing::info_span!("act", k).in_scope(|| {
            let mapping = AffineTransform::new(-1.0, 0.0, f64::from(k) / 2.0, 1.0, 1.0, 0.0)
                .expect("reflection");
            let placement = ImagePlacement::new(
                image.clone(),
                TexelRect::new(Rect::new(1, 1, 5, 3)),
                DeviceRect::new(Rect::new(-2, -1, 13, 11)),
                ImageSampling::Nearest,
            )
            .expect("subregion")
            .with_transform(ImageTransform::Affine(mapping));
            let mut surface = Framebuffer::new(11, 10).expect("destination");
            surface.clear(Color::BLUE);
            placement.render_to(&mut surface);
            surface
        });
        tracing::info_span!("assert").in_scope(|| {
            for j in 0..10 {
                for i in 0..11 {
                    let y = 2 * (j + 1) + 1;
                    let x = 2 * (i + 2) + 1;
                    // Compare against each projected source edge in units 1/(4WH).
                    let unit = 4 * 13 * 11;
                    let u = unit - 22 * x + k * 13 * y;
                    let cell = (0..5).find(|s| s * unit <= 5 * u && 5 * u < (s + 1) * unit);
                    let expected = cell.map_or(Color::BLUE, |s| {
                        image.pixels()
                            [usize::try_from(7 * (1 + 3 * y / 22) + 1 + s).expect("source")]
                    });
                    assert_eq!(surface.get_pixel(i, j), expected, "k={k} at ({i},{j})");
                }
            }
        });
    }
}

#[test]
fn affine_rank_inverse_translation_obeys_the_overflow_midpoint() {
    let _trace = trace();
    let half_ulp = tracing::info_span!("arrange").in_scope(|| 2.0_f64.powi(970));
    for (s, valid) in [
        (half_ulp.next_down(), true),
        (half_ulp, false),
        (half_ulp.next_up(), false),
    ] {
        // Exact inverse translation is -(MAX + s). At a tie the next
        // power of two has an even significand and exceeds the finite range.
        let result = tracing::info_span!("act", s)
            .in_scope(|| AffineTransform::new(1.0, 0.0, -s, 1.0, f64::MAX, 1.0));
        tracing::info_span!("assert").in_scope(|| {
            if valid {
                accepted(result, [1.0, 0.0, -s, 1.0, f64::MAX, 1.0]);
            } else {
                rejected(result);
            }
        });
    }
}

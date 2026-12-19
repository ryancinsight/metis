//! Straight-alpha source-over compositing onto packed ARGB pixels.
//!
//! Iris owns the law ([`Color::over`] and [`Color::over_opaque`]); the span
//! and lane kernels here evaluate it over packed `0xAARRGGBB` words and are
//! held to it by the tests below.

use super::Color;

/// Alpha denominator when the destination is opaque: `255 * 255`.
const OPAQUE_ALPHA: u32 = 255 * 255;

/// Source-over terms that depend only on the source color.
///
/// Compositing a span shares one set of these terms, so the per-source
/// multiplications leave the pixel loop while the arithmetic and its rounding
/// stay identical to compositing each pixel on its own.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SourceOver {
    color: Color,
    alpha: u32,
    inverse_alpha: u32,
    numerators: [u32; 3],
}

impl SourceOver {
    /// Precomputes the terms for one straight RGBA source color.
    pub(crate) fn new(src: Color) -> Self {
        let alpha = u32::from(src.a);
        let scaled = alpha * 255;
        Self {
            color: src,
            alpha,
            inverse_alpha: 255 - alpha,
            numerators: [
                u32::from(src.r) * scaled,
                u32::from(src.g) * scaled,
                u32::from(src.b) * scaled,
            ],
        }
    }

    /// The source `color` with its opacity scaled by an antialiasing
    /// `coverage` as [`Color::with_coverage`] rounds it.
    #[inline]
    pub(crate) fn covering(color: Color, coverage: f64) -> Self {
        Self::new(color.with_coverage(coverage))
    }

    /// Reports a source that leaves the destination unchanged.
    pub(crate) const fn is_transparent(self) -> bool {
        self.alpha == 0
    }

    /// Reports a source that replaces the destination outright.
    pub(crate) const fn is_opaque(self) -> bool {
        self.alpha == 255
    }

    /// The packed replacement value for an opaque source.
    pub(crate) const fn packed(self) -> u32 {
        self.color.to_argb32()
    }

    /// Composites this non-transparent source over one packed destination
    /// pixel, giving exactly [`Color::over`].
    ///
    /// This is a host kernel of Iris's law, not a second definition: the
    /// per-source products are precomputed once per span, and calling
    /// [`Color::over`] per pixel measured 7–8% slower over translucent
    /// destinations even with Iris 0.2.6 inlining it. The reference test
    /// holds both arms to [`Color::over`] for every source alpha.
    ///
    /// The caller skips transparent sources (a transparent source over a
    /// transparent pixel would divide by zero here, where [`Color::over`]
    /// returns the destination).
    #[inline]
    pub(crate) fn apply(self, dst: u32) -> u32 {
        debug_assert!(
            !self.is_transparent(),
            "invariant: callers skip transparent sources"
        );
        if dst >> 24 == 0xFF {
            return self.over_opaque(dst);
        }
        let dst = Color::from_argb32(dst);
        let dest_weight = u32::from(dst.a) * self.inverse_alpha;
        let alpha = self.alpha * 255 + dest_weight;
        let channel = |numerator: u32, dest: u8| {
            normalized_channel((numerator + u32::from(dest) * dest_weight + alpha / 2) / alpha)
        };
        Color::rgba(
            channel(self.numerators[0], dst.r),
            channel(self.numerators[1], dst.g),
            channel(self.numerators[2], dst.b),
            normalized_channel((alpha + 127) / 255),
        )
        .to_argb32()
    }

    /// Composites this source over every pixel of `span`, each of which must
    /// be opaque, giving each exactly [`Self::over_opaque`]'s result.
    ///
    /// With `t = s·α + d·(255 − α)`, `over_opaque` computes
    /// `(255·t + 32512) / 65025`. Writing `t = 255·q + k`, both that and
    /// `(t + 127) / 255` equal `q + [k ≥ 128]`. The second form keeps every
    /// intermediate within `u16`, so the loop vectorizes to 16-bit lanes. The
    /// alpha lane uses `t = 255 · 255`, which gives 255.
    #[inline]
    pub(crate) fn over_opaque_span(self, span: &mut [u32]) {
        debug_assert!(
            span.iter().all(|pixel| pixel >> 24 == 0xFF),
            "invariant: the destination span is opaque"
        );
        let src = self.color;
        let alpha = u16::from(src.a);
        let weight = 255 - alpha;
        // Little-endian lanes of `0xAARRGGBB`: blue, green, red, alpha.
        let add = [
            u16::from(src.b) * alpha,
            u16::from(src.g) * alpha,
            u16::from(src.r) * alpha,
            255 * 255,
        ];
        let scale = [weight, weight, weight, 0];
        for pixel in span {
            let lanes = pixel.to_le_bytes();
            *pixel = u32::from_le_bytes([
                opaque_lane(add[0], scale[0], lanes[0]),
                opaque_lane(add[1], scale[1], lanes[1]),
                opaque_lane(add[2], scale[2], lanes[2]),
                opaque_lane(add[3], scale[3], lanes[3]),
            ]);
        }
    }

    /// Composites over a destination known to be opaque.
    ///
    /// The alpha denominator is then the constant `255 * 255`, which the
    /// compiler reduces to a multiply and shift, and the channels stay in
    /// the packed word: with `sa` the source alpha, a channel numerator is at
    /// most `255 * sa * 255 + 255 * (255 - sa) * 255 = 255 * OPAQUE_ALPHA`,
    /// so each rounded quotient is at most 255 and fits its byte without a
    /// checked conversion. That keeps the loop free of panicking branches, so
    /// a span over an opaque surface compiles to straight-line code.
    #[inline]
    pub(crate) fn over_opaque(self, dst: u32) -> u32 {
        let dest_weight = self.inverse_alpha * 255;
        let channel = |numerator: u32, shift: u32| {
            let destination = (dst >> shift) & 0xFF;
            ((numerator + destination * dest_weight + OPAQUE_ALPHA / 2) / OPAQUE_ALPHA) << shift
        };
        0xFF00_0000
            | channel(self.numerators[0], 16)
            | channel(self.numerators[1], 8)
            | channel(self.numerators[2], 0)
    }
}

/// `color` at `alpha` composited over the opaque pixel `dst`: exactly what
/// [`SourceOver::over_opaque`] gives for that source, in the `u16` lanes of
/// [`SourceOver::over_opaque_span`]. Alpha zero returns `dst`, since
/// `(255·d + 127) / 255 = d`.
#[inline]
fn over_opaque_at(color: Color, alpha: u8, dst: u32) -> u32 {
    let alpha = u16::from(alpha);
    let weight = 255 - alpha;
    let lanes = dst.to_le_bytes();
    // Little-endian lanes of `0xAARRGGBB`: blue, green, red, alpha.
    u32::from_le_bytes([
        opaque_lane(u16::from(color.b).wrapping_mul(alpha), weight, lanes[0]),
        opaque_lane(u16::from(color.g).wrapping_mul(alpha), weight, lanes[1]),
        opaque_lane(u16::from(color.r).wrapping_mul(alpha), weight, lanes[2]),
        opaque_lane(255 * 255, 0, lanes[3]),
    ])
}

impl super::Framebuffer {
    /// Composites `color` at per-pixel `alphas`, the first at column `left`
    /// of row `y`, which the caller has clipped to the clip rectangle.
    ///
    /// Each pixel receives exactly what a one-pixel span of `color` at its
    /// alpha gives it, and alpha zero leaves it unchanged. A row lying wholly
    /// on opaque pixels blends in the `u16` lanes.
    pub(crate) fn composite_alpha_row(&mut self, y: u32, left: u32, alphas: &[u8], color: Color) {
        let length = u32::try_from(alphas.len()).unwrap_or(u32::MAX);
        let span = self.row_span_mut(y, left, left.saturating_add(length));
        debug_assert_eq!(
            span.len(),
            alphas.len(),
            "invariant: the caller clips the row"
        );
        if span.iter().all(|pixel| pixel >> 24 == 0xFF) {
            for (pixel, &alpha) in span.iter_mut().zip(alphas) {
                *pixel = over_opaque_at(color, alpha, *pixel);
            }
            return;
        }
        for (pixel, &alpha) in span.iter_mut().zip(alphas) {
            if alpha > 0 {
                *pixel = SourceOver::new(color.with_alpha(alpha)).apply(*pixel);
            }
        }
    }
}

/// One byte lane of [`SourceOver::over_opaque_span`]: `(add + d·scale + 127) / 255`.
///
/// `add + d·scale` is at most `255 · 255`, so the sum plus 127 is at most
/// 65152 and never wraps, and the quotient is a byte. The operations are
/// written wrapping because this crate's release profile keeps overflow
/// checks, whose per-lane branches would stop the loop vectorizing.
#[inline]
fn opaque_lane(add: u16, scale: u16, destination: u8) -> u8 {
    let sum = add
        .wrapping_add(u16::from(destination).wrapping_mul(scale))
        .wrapping_add(127);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the quotient of at most 65152 by 255 is at most 255"
    )]
    let value = (sum / 255) as u8;
    value
}

fn normalized_channel(value: u32) -> u8 {
    u8::try_from(value).expect("invariant: normalized composite channel is at most 255")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covering_rounds_exactly_as_the_library_does() {
        let reference = |alpha: u8, coverage: f64| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "the saturating cast is the behavior under comparison"
            )]
            let rounded = (f64::from(alpha) * coverage.clamp(0.0, 1.0)).round() as u8;
            rounded
        };
        let mut coverages = vec![0.0, 1.0, -0.25, 1.75, f64::NAN, f64::INFINITY];
        coverages.extend((0..=4096).map(|step| f64::from(step) / 4096.0));
        for alpha in 0..=255_u8 {
            // Coverages whose product lands on, just below and just above a
            // half: the boundary the fraction comparison must resolve.
            for whole in 0..u16::from(alpha) {
                let half = (f64::from(whole) + 0.5) / f64::from(alpha);
                coverages.extend([half, half.next_down(), half.next_up()]);
            }
            for &coverage in &coverages {
                let color = Color::rgba(9, 99, 199, alpha);
                assert_eq!(
                    Color::from_argb32(SourceOver::covering(color, coverage).packed()).a,
                    reference(alpha, coverage),
                    "alpha {alpha} coverage {coverage:e}"
                );
            }
            coverages.truncate(4103);
        }
    }

    /// Every source alpha, source channels at the rounding extremes, and every
    /// destination byte in each channel, over spans long enough to take the
    /// vector body and short enough to take every tail length.
    #[test]
    fn an_opaque_span_matches_the_definition_for_every_byte() {
        let channels = [0, 1, 17, 127, 128, 200, 254, 255];
        let destination = |d: u8| Color::rgba(d, 255 - d, d / 2, 255);
        for source_alpha in 1..=255_u8 {
            for &value in &channels {
                let src = Color::rgba(value, 255 - value, value / 3, source_alpha);
                let source = SourceOver::new(src);
                let mut span: Vec<u32> = (0..=255).map(|d| destination(d).to_argb32()).collect();
                source.over_opaque_span(&mut span);
                for (d, &pixel) in (0..=255_u8).zip(&span) {
                    assert_eq!(
                        Color::from_argb32(pixel),
                        src.over_opaque(destination(d)),
                        "{src:?} over {:?}",
                        destination(d)
                    );
                }
            }
        }
        let source = SourceOver::new(Color::rgba(49, 130, 206, 128));
        for length in 0..=33_u8 {
            let mut span: Vec<u32> = (0..length)
                .map(|d| destination(d * 7).to_argb32())
                .collect();
            source.over_opaque_span(&mut span);
            let expected: Vec<u32> = (0..length)
                .map(|d| source.over_opaque(destination(d * 7).to_argb32()))
                .collect();
            assert_eq!(span, expected, "span of {length}");
        }
    }

    /// An alpha row gives every pixel what a one-pixel source at that alpha
    /// gives it, over opaque and translucent rows alike.
    #[test]
    fn an_alpha_row_matches_one_pixel_sources() {
        let destination = |index: usize, alpha: u8| {
            let byte = u8::try_from(index * 37 % 256).expect("reduced modulo 256");
            Color::rgba(byte, 255 - byte, byte / 2, alpha)
        };
        let alphas: Vec<u8> = (0..=255).collect();
        for destination_alpha in [255, 200, 0] {
            for color in [Color::rgba(15, 23, 42, 40), Color::rgba(250, 128, 3, 255)] {
                let mut row = super::super::Framebuffer::new(256, 1).expect("test row");
                for (index, pixel) in row.pixels.iter_mut().enumerate() {
                    *pixel = destination(index, destination_alpha).to_argb32();
                }
                row.composite_alpha_row(0, 0, &alphas, color);
                for (index, (&pixel, &alpha)) in row.pixels.iter().zip(&alphas).enumerate() {
                    let before = destination(index, destination_alpha).to_argb32();
                    let expected = color
                        .with_alpha(alpha)
                        .over(Color::from_argb32(before))
                        .to_argb32();
                    assert_eq!(pixel, expected, "alpha {alpha} over {destination_alpha}");
                }
            }
        }
    }

    #[test]
    fn source_over_matches_its_definition_for_every_source_alpha() {
        let channels = [0, 1, 17, 127, 128, 200, 254, 255];
        let destination_alphas = [0, 1, 64, 127, 128, 203, 254, 255];
        for source_alpha in 1..=255_u8 {
            for &value in &channels {
                let src = Color::rgba(value, 255 - value, value / 2, source_alpha);
                let source = SourceOver::new(src);
                for &dest_alpha in &destination_alphas {
                    for &dest in &channels {
                        let dst = Color::rgba(dest, dest / 3, 255 - dest, dest_alpha);
                        assert_eq!(
                            Color::from_argb32(source.apply(dst.to_argb32())),
                            src.over(dst),
                            "{src:?} over {dst:?}"
                        );
                    }
                }
            }
        }
    }
}

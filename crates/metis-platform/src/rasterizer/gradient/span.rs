//! Rows of an opaque gradient whose line is not vertical.
//!
//! Along a row the fraction is monotone in the column: it is two correctly
//! rounded fused multiply-adds, each monotone in its addend, and the column
//! enters only as an addend's term. Division by the positive projection
//! span also preserves this order. The stop interval a fraction falls in is
//! monotone in the fraction because positions are nondecreasing. So when the
//! first and last pixel of a run of columns fall in the same interval, every
//! pixel between them does too, and the run interpolates without searching
//! the stops. Each pixel still takes exactly the color
//! [`LinearGradient::color_at_fraction`] gives it. The kernel runs under
//! Hermes' instruction-set dispatch, recorded in
//! `docs/adr/0053-runtime-isa-dispatch-for-raster-kernels.md`.

use hermes_simd::{LaneKernel, Simd, SimdArch, SimdKernel, vectorize};
use iris::color::quantize_half_up;

use super::super::paint::Paint;
use super::{LinearGradient, PlacedGradient, ResolvedStop};
use crate::framebuffer::SourceOver;

/// Columns tested as one run: wide enough to amortize the two interval
/// lookups at its ends, narrow enough that a stop boundary costs few pixels
/// of the per-pixel fallback.
const RUN: usize = 8;

/// Column offsets within a run, exact in `f64`.
const OFFSETS: [f64; RUN] = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];

/// Where a fraction falls relative to the stops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Interval {
    /// At or before the first stop: its color.
    Before,
    /// Between the stop before `rest[index]` and `rest[index]`.
    Between(usize),
    /// At or after the last stop: its color.
    After,
}

impl LinearGradient {
    /// The interval [`Self::color_at_fraction`] interpolates `fraction` in.
    fn interval(&self, fraction: f64) -> Interval {
        if fraction <= self.first.position {
            return Interval::Before;
        }
        self.rest
            .iter()
            .position(|to| fraction < to.position)
            .map_or(Interval::After, Interval::Between)
    }

    /// The stops bounding [`Interval::Between`]`(index)`.
    fn bounds(&self, index: usize) -> (&ResolvedStop, &ResolvedStop) {
        let from = index
            .checked_sub(1)
            .map_or(&self.first, |previous| &self.rest[previous]);
        (from, &self.rest[index])
    }
}

/// One row of an opaque gradient, run inside the widest instruction set the
/// host supports.
///
/// Every operation is correctly rounded on every instruction set, so the
/// choice changes speed, never pixels. Where fused multiply-add is an
/// instruction the interpolating runs vectorize; on the baseline x86-64 target
/// each `mul_add` is a library call.
struct OpaqueRow<'row, 'gradient> {
    placed: &'row PlacedGradient<'gradient>,
    pixels: &'row mut [u32],
    row: u32,
    left: u32,
}

impl LaneKernel<f64> for OpaqueRow<'_, '_> {
    type Output = ();

    #[expect(
        clippy::inline_always,
        reason = "`vectorize` reaches its target-feature scope only by inlining `call` (`LaneKernel` docs)"
    )]
    #[inline(always)]
    fn call<A: SimdArch + SimdKernel<f64>>(self, _simd: Simd<f64, A>) {
        self.placed.opaque_row(self.pixels, self.row, self.left);
    }
}

impl PlacedGradient<'_> {
    /// Writes the opaque gradient over `pixels`, the columns of `row` from
    /// `left`.
    pub(super) fn fill_opaque_row(&self, pixels: &mut [u32], row: u32, left: u32) {
        vectorize(OpaqueRow {
            placed: self,
            pixels,
            row,
            left,
        });
    }

    /// [`Self::fill_opaque_row`]'s body, inlined into each instruction set's
    /// scope.
    #[expect(
        clippy::inline_always,
        reason = "outlined, the row compiles at baseline codegen (measured in ADR 0053)"
    )]
    #[inline(always)]
    fn opaque_row(&self, pixels: &mut [u32], row: u32, left: u32) {
        let (runs, tail) = pixels.as_chunks_mut::<RUN>();
        let mut column = left;
        let run = u32::try_from(RUN).expect("invariant: a run is eight columns");
        // Monotonicity also applies across runs. If both extremes of
        // the full runs belong to one interval, search only once per row.
        let interval = |column| self.gradient.interval(self.fraction(column, row));
        if runs.len() > 1 {
            let count = u32::try_from(runs.len()).expect("framebuffer width fits u32");
            if let Interval::Between(index) = interval(left)
                && interval(left + count * run - 1) == Interval::Between(index)
            {
                for pixels in runs {
                    self.interpolate(pixels, row, column, index);
                    column += run;
                }
                self.fill_each(tail, row, column);
                return;
            }
        }
        for pixels in runs {
            let first = interval(column);
            let last = interval(column + (run - 1));
            match first {
                Interval::Between(index) if first == last => {
                    self.interpolate(pixels, row, column, index);
                }
                Interval::Before | Interval::After if first == last => {
                    pixels.fill(self.packed_at(column, row));
                }
                _ => self.fill_each(pixels, row, column),
            }
            column += run;
        }
        self.fill_each(tail, row, column);
    }

    /// Interpolates one run lying wholly in [`Interval::Between`]`(index)`.
    ///
    /// The same operations as [`LinearGradient::color_at_fraction`] on the
    /// color channels; alpha is 255 at both stops, so it interpolates to 255
    /// and the straight color is the premultiplied one.
    #[expect(
        clippy::inline_always,
        reason = "outlined, the run compiles at baseline codegen (measured in ADR 0053)"
    )]
    #[inline(always)]
    fn interpolate(&self, pixels: &mut [u32; RUN], row: u32, column: u32, index: usize) {
        let (from, to) = self.gradient.bounds(index);
        let [red, green, blue, _] = from.premultiplied;
        let [end_red, end_green, end_blue, _] = to.premultiplied;
        let (span_red, span_green, span_blue) = (end_red - red, end_green - green, end_blue - blue);
        let (row, column) = (f64::from(row), f64::from(column));
        // One pass per quantity over all lanes, so each loop is a vector op.
        let mut weights = [0.0; RUN];
        for (weight, offset) in weights.iter_mut().zip(OFFSETS) {
            let fraction = self.project(column + offset, row);
            *weight = (fraction - from.position) * from.inverse_span;
        }
        let mut packed = [0xff00_0000_u32; RUN];
        for (shift, span, start) in [
            (16, span_red, red),
            (8, span_green, green),
            (0, span_blue, blue),
        ] {
            for (pixel, weight) in packed.iter_mut().zip(weights) {
                *pixel |= u32::from(quantize_half_up(span.mul_add(weight, start))) << shift;
            }
        }
        *pixels = packed;
    }

    fn fill_each(&self, pixels: &mut [u32], row: u32, left: u32) {
        for (column, pixel) in (left..).zip(pixels) {
            *pixel = self.packed_at(column, row);
        }
    }

    fn packed_at(&self, column: u32, row: u32) -> u32 {
        SourceOver::new(self.color_at(column, row)).packed()
    }
}

#[cfg(test)]
#[path = "span_tests.rs"]
mod tests;

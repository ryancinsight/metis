//! Exact inverse of a finite binary affine transform.
//!
//! Cramer's rule over a common dyadic denominator preserves rank even
//! when both products round to the same value. Keep that denominator
//! through pixel-centre conversion and round only at the texel boundary.
mod scan;

use super::{AffineTransform, transform_error};
use metis_core::error::Result;
use metis_platform::Rect;
use num_bigint::{BigInt, Sign};
use scan::Axis;

pub(in crate::image) struct Inverse {
    rows: [[BigInt; 3]; 2],
    denominator: BigInt,
}

/// Decode a finite binary64 as signed significand times a power of two.
/// The subnormal exponent field shares the first normal's exponent but
/// has no implicit leading one. Strip exact powers of two before widening.
fn dyadic(value: f64) -> (i64, i32) {
    let bits = value.to_bits();
    let exponent = i32::try_from((bits >> 52) & 0x7ff).expect("eleven bits");
    let fraction = bits & ((1 << 52) - 1);
    let magnitude = fraction | (u64::from(exponent != 0) << 52);
    if magnitude == 0 {
        return (0, 0);
    }
    let shift = magnitude.trailing_zeros();
    let odd = i64::try_from(magnitude >> shift).expect("53-bit significand");
    let signed = if value.is_sign_negative() { -odd } else { odd };
    (
        signed,
        exponent.max(1) - 1023 - 52 + i32::try_from(shift).expect("at most 52"),
    )
}

impl Inverse {
    pub(super) fn new(transform: AffineTransform) -> Self {
        let values = transform.coefficients().map(dyadic);
        // Include 1 for the homogeneous coordinate. A coefficient spans
        // at most 2098 bits after alignment (1023 down to -1074).
        let base = values.iter().fold(0, |e, &(_, p)| e.min(p));
        let unit = BigInt::from(1) << -base;
        let [a, b, c, d, tx, ty] = values.map(|(m, p)| BigInt::from(m) << (p - base));
        let mut denominator = &a * &d - &b * &c;
        let mut rows = [
            [&d * &unit, -(&c * &unit), &c * &ty - &d * &tx],
            [-(&b * &unit), &a * &unit, &b * &tx - &a * &ty],
        ];
        if denominator.sign() == Sign::Minus {
            denominator = -denominator;
            rows = rows.map(|row| row.map(|n| -n));
        }
        Self { rows, denominator }
    }

    pub(super) fn validate(&self) -> Result<()> {
        if self.denominator.sign() == Sign::NoSign {
            return Err(transform_error("Affine transform linear part is singular"));
        }
        // The nearest-even overflow midpoint is MAX + 1/2 ulp(MAX).
        // The tie rounds up to 2^1024. Compare the six exact ratios before
        // division so neither a determinant nor a translation can overflow.
        let d = self.denominator.magnitude();
        let limit = (d << 1024_usize) - (d << 970_usize);
        if self.rows.iter().flatten().any(|n| n.magnitude() >= &limit) {
            return Err(transform_error("Affine transform inverse is not finite"));
        }
        Ok(())
    }

    pub(in crate::image) fn visit(
        self,
        source: Rect,
        destination: Rect,
        clip: (i64, i64, i64, i64),
        pixel: impl FnMut(i64, i64, i64, i64),
    ) {
        let (left, top, _, _) = clip;
        let width = destination.width;
        let height = destination.height;
        let x = left - i64::from(destination.x);
        let y = top - i64::from(destination.y);
        // (i+1/2)/W and (j+1/2)/H share denominator 2WH. Even 2WH
        // fits a signed 64-bit integer for positive i32 dimensions.
        let area = 2 * i64::from(width) * i64::from(height);
        let denominator = self.denominator * area;
        let [horizontal, vertical] = self.rows;
        let prepare = |[a, b, c]: [BigInt; 3], extent| {
            let p = a * height;
            let q = b * width;
            let first = &p * (2 * x + 1) + &q * (2 * y + 1) + c * area;
            Axis::new([first, p << 1, q << 1], &denominator, extent)
        };
        let axes = [
            prepare(horizontal, source.width),
            prepare(vertical, source.height),
        ];
        if let [Some(x), Some(y)] = axes.each_ref().map(Axis::compact) {
            scan::visit([x, y], clip, pixel);
        } else {
            scan::visit(axes, clip, pixel);
        }
    }
}

//! Decimal editing with one rounding, at the binary64 capture boundary.

use crate::presentation::format::NUMBER_GLYPHS;

// A draft has at most 24 ASCII digits. Its integral coefficient is below
// 10^24, and a unit at scale 38 still fits beside it in a 128-bit integer.
// With scale >=39 at least one byte is punctuation, so x < 10^23 / 10^39
// = 10^-16 < 2^-53, half the distance from 1 to its next binary64 number.
const _: () = assert!(NUMBER_GLYPHS <= 24);

pub(super) fn step(draft: &str, up: bool) -> Option<f64> {
    if draft.is_empty() {
        return Some(if up { 1.0 } else { 0.0 });
    }
    let value = draft.parse::<f64>().ok().filter(|v| v.is_finite())?;
    if value < 0.0 {
        return up.then_some(0.0);
    }
    if value == 0.0 {
        return up.then_some(1.0);
    }
    // Use the actual written digits. Rounding the draft first would turn
    // 1.0000000000000001 - 1 into zero instead of 1e-16.
    let (digits, exponent) = draft.split_once(['e', 'E']).unwrap_or((draft, "0"));
    let fractional = digits.split_once('.').map_or(0, |(_, part)| part.len());
    let scale = i32::try_from(fractional)
        .ok()?
        .checked_sub(exponent.parse().ok()?)?;
    let coefficient = digits.replace('.', "").parse::<u128>().ok()?;
    let Some(power) = 10_u128.checked_pow(scale.unsigned_abs()) else {
        return (scale > 0).then_some(if up { 1.0 } else { 0.0 });
    };
    let (amount, unit) = if scale < 0 {
        (coefficient.checked_mul(power)?, 1)
    } else {
        (coefficient, power)
    };

    let next = if up {
        amount.checked_add(unit)?
    } else {
        amount.saturating_sub(unit)
    };
    // Refuse to skip a unit above the consecutive integer range of the
    // capture type. Division avoids multiplying a large unit by the bound.
    let limit = 1_u128 << f64::MANTISSA_DIGITS;
    let largest = amount.max(next);
    if largest / unit > limit || (largest / unit == limit && largest % unit != 0) {
        return None;
    }
    format!("{next}e-{}", scale.max(0)).parse().ok()
}

#[cfg(test)]
mod tests {
    use super::step;
    use tracing::info_span;

    #[test]
    fn decimal_steps_match_exact_rationals_in_both_directions() {
        let _trace = tracing::subscriber::set_default(
            tracing_subscriber::fmt()
                .with_test_writer()
                .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
                .finish(),
        );
        // Every operand here is an exactly representable integer. A single
        // correctly rounded division is independent of decimal parsing.
        let cases = info_span!("arrange").in_scope(|| {
            let mut cases = Vec::new();
            for scale in 0..=6 {
                let unit = 10_i32.pow(scale);
                for base in [0, unit, 2 * unit, 100 * unit, 500 * unit, 1000 * unit] {
                    for numerator in (base - 3).max(1)..=base + 3 {
                        let text = format!("{numerator}E-{scale}");
                        for up in [false, true] {
                            let next = if up {
                                numerator + unit
                            } else {
                                (numerator - unit).max(0)
                            };
                            cases.push((text.clone(), up, f64::from(next) / f64::from(unit)));
                        }
                    }
                }
            }
            cases
        });
        let results = info_span!("act").in_scope(|| {
            cases
                .iter()
                .map(|(text, up, _)| step(text, *up))
                .collect::<Vec<_>>()
        });
        info_span!("assert").in_scope(|| {
            for ((text, up, expected), actual) in cases.into_iter().zip(results) {
                assert_eq!(
                    actual.map(f64::to_bits),
                    Some(expected.to_bits()),
                    "{text}, up={up}"
                );
            }
        });
    }
}

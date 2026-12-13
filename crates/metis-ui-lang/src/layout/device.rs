//! Resolution of authored lengths to device pixels.
//!
//! Every authored length passes through the host display scale exactly once,
//! here, so layout arithmetic downstream works in one unit.

use crate::parser::limit_error;
use crate::style::{ComputedStyle, EdgeValues, FontWeight, Shadow, Size};
use metis_core::error::Result;
use metis_platform::DisplayScale;
use metis_platform::rasterizer::BoxShadow;
use metis_platform::typeface::{GlyphWeight, TextSize, TextStyle};

/// Adds layout coordinates, rejecting overflow.
///
/// # Errors
/// Returns a layout limit error when the sum leaves the `i32` range.
pub(super) fn add(left: i32, right: i32) -> Result<i32> {
    left.checked_add(right)
        .ok_or_else(|| limit_error("Layout coordinate addition overflow"))
}

/// Subtracts layout coordinates, rejecting overflow.
///
/// # Errors
/// Returns a layout limit error when the difference leaves the `i32` range.
pub(super) fn sub(left: i32, right: i32) -> Result<i32> {
    left.checked_sub(right)
        .ok_or_else(|| limit_error("Layout coordinate subtraction overflow"))
}

/// Box-model edges and gap resolved to device pixels.
#[derive(Clone, Copy)]
pub(super) struct ScaledGeometry {
    pub(super) margin: EdgeValues,
    pub(super) padding: EdgeValues,
    pub(super) border: EdgeValues,
    pub(super) gap: i32,
}

pub(super) fn scaled_geometry(
    style: &ComputedStyle,
    display_scale: DisplayScale,
) -> Result<ScaledGeometry> {
    Ok(ScaledGeometry {
        margin: scale_edges(style.margin, display_scale)?,
        padding: scale_edges(style.padding, display_scale)?,
        border: scale_edges(style.border_width, display_scale)?,
        gap: display_scale.scale_coordinate(style.gap)?,
    })
}

fn scale_edges(edges: EdgeValues, display_scale: DisplayScale) -> Result<EdgeValues> {
    Ok(EdgeValues {
        top: display_scale.scale_coordinate(edges.top)?,
        right: display_scale.scale_coordinate(edges.right)?,
        bottom: display_scale.scale_coordinate(edges.bottom)?,
        left: display_scale.scale_coordinate(edges.left)?,
    })
}

/// Resolves the floor an extent may not fall below.
///
/// `Size::Auto` states no minimum. A declared minimum uses the same length
/// grammar and display scaling as `width`/`height`, so a minimum and an extent
/// expressed the same way resolve to the same number.
pub(super) fn minimum(size: Size, available: i32, display_scale: DisplayScale) -> Result<i32> {
    match size {
        Size::Auto => Ok(0),
        declared => dimension(declared, available, 0, display_scale),
    }
}

pub(super) fn dimension(
    size: Size,
    available: i32,
    automatic: i32,
    display_scale: DisplayScale,
) -> Result<i32> {
    match size {
        Size::Auto => Ok(automatic),
        Size::Px(value) if value >= 0 => display_scale.scale_extent(value),
        Size::Percent(percent) if percent.is_finite() && percent >= 0.0 => {
            percentage(available, percent)
        }
        _ => Err(limit_error("Size must be finite and nonnegative")),
    }
}

/// Scales a shadow's offsets and blur to device pixels.
///
/// # Errors
/// Returns a layout limit error when a scaled offset leaves the coordinate
/// range or the scaled blur exceeds [`BoxShadow::MAX_BLUR`].
pub(super) fn device_shadow(shadow: Shadow, display_scale: DisplayScale) -> Result<BoxShadow> {
    // `scale_extent` rejects a negative extent, so the scaled blur is its
    // own magnitude.
    let blur = display_scale.scale_extent(shadow.blur)?.unsigned_abs();
    BoxShadow::new(
        display_scale.scale_coordinate(shadow.offset_x)?,
        display_scale.scale_coordinate(shadow.offset_y)?,
        blur,
        shadow.color,
    )
    .ok_or_else(|| limit_error("Shadow blur exceeds the renderer's blur bound"))
}

/// The text style an element's declarations resolve to, sized in device
/// pixels per em.
///
/// # Errors
/// Returns a layout limit error when the scaled size exceeds
/// [`TextSize::MAX`].
pub(super) fn text_style(style: &ComputedStyle, display_scale: DisplayScale) -> Result<TextStyle> {
    // Keep the fractional pen size through the last division. A valid size
    // has at most TextSize::MAX * ONE.milli() = 1,024,000 scale units,
    // exactly representable in u32 and binary64.
    let scaled = display_scale
        .multiply(style.font_size)
        .map_err(|_| limit_error("Text size exceeds the renderer's bound"))?;
    let pixels = f64::from(scaled.milli()) / f64::from(DisplayScale::ONE.milli());
    let size = TextSize::new(pixels)
        .ok_or_else(|| limit_error("Text size exceeds the renderer's bound"))?;
    let weight = match style.font_weight {
        FontWeight::Normal => GlyphWeight::Regular,
        FontWeight::Bold => GlyphWeight::Bold,
    };
    Ok(TextStyle::new(style.text_color, size).with_weight(weight))
}

/// Preserve the public normalized fraction. Recover a whole authored
/// percentage only if parsing that percentage gives the identical fraction.
/// The numerator is below 2^23 (unit spacing or better), so multiplying by
/// a signed device extent uses at most 54 bits. There is no epsilon.
fn percentage(available: i32, fraction: f32) -> Result<i32> {
    let overflow = || limit_error("Percentage size exceeds coordinate range");
    if available == 0 || fraction == 0.0 {
        return Ok(0);
    }
    let whole = (fraction * 100.0).round();
    let extent = if whole < 8_388_608.0 && (whole / 100.0).to_bits() == fraction.to_bits() {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "rounded integer below 2^23"
        )]
        let percent = whole as i64;
        i64::from(available) * percent / 100
    } else {
        // Other fractions retain their binary value. Multiply the 24-bit
        // significand exactly before shifting to truncate fractional pixels.
        // A subnormal times any i32 is less than one. Exponents >= 31
        // overflow every nonzero positive extent.
        let bits = fraction.to_bits();
        let exponent = bits >> 23;
        if exponent == 0 {
            return Ok(0);
        }
        if exponent >= 127 + 31 {
            return Err(overflow());
        }
        let significand = (bits & 0x7f_ffff) | (1 << 23);
        let product = i64::from(available) * i64::from(significand);
        let unit_exponent = 127 + 23;
        if exponent <= unit_exponent {
            product.checked_shr(unit_exponent - exponent).unwrap_or(0)
        } else {
            product << (exponent - unit_exponent)
        }
    };
    i32::try_from(extent).map_err(|_| overflow())
}

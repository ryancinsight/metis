//! Clipped rectangle and line drawing, bounded by framebuffer area.

use crate::framebuffer::{Color, Framebuffer, Rect, SourceOver};
mod gradient;
mod line;
mod paint;
mod round_rect;
mod shadow;
mod stroke;

use gradient::PlacedGradient;
pub use gradient::{GradientStop, LinearGradient, MAX_GRADIENT_STOPS};
pub use line::RasterLine;
pub use round_rect::CornerRadius;
use round_rect::{RoundRect, composite_shape};
pub use shadow::{BoxShadow, draw_box_shadow, release_shadow_cache};
pub use stroke::{
    LineCap, LineJoin, MAX_STROKE_POINTS, StrokeWidth, draw_polyline, polyline_extent,
};

/// Composites a color over the visible part of an axis-aligned span rectangle.
///
/// The bounds are clipped once, then each covered row is written as one
/// contiguous span. An opaque source replaces the span outright because
/// source-over with a fully opaque source reduces to the source value; a
/// translucent source composites through the shared [`SourceOver`] terms. The
/// composited result is identical to blending each pixel on its own.
pub(crate) fn fill_bounds(
    fb: &mut Framebuffer,
    left: i64,
    top: i64,
    right: i64,
    bottom: i64,
    color: Color,
) {
    let source = SourceOver::new(color);
    if source.is_transparent() {
        return;
    }
    let clip = fb.clip();
    let clamp = |value: i64, low: u32, high: u32| -> u32 {
        u32::try_from(value.clamp(i64::from(low), i64::from(high)))
            .expect("invariant: a clamped bound is a nonnegative surface coordinate")
    };
    let left = clamp(left, clip.left(), clip.right());
    let right = clamp(right, clip.left(), clip.right());
    let top = clamp(top, clip.top(), clip.bottom());
    let bottom = clamp(bottom, clip.top(), clip.bottom());
    if right <= left || bottom <= top {
        return;
    }
    if source.is_opaque() {
        let packed = source.packed();
        for y in top..bottom {
            fb.row_span_mut(y, left, right).fill(packed);
        }
    } else {
        for y in top..bottom {
            fb.composite_span(y, left, right, source);
        }
    }
}

/// Fills the visible intersection of an axis-aligned rectangle.
///
/// [`CornerRadius::SQUARE`] takes the unrounded span path, so square output is
/// unchanged. A rounded radius antialiases the corner arcs by coverage and
/// leaves the straight edges exact.
pub fn fill_rect(fb: &mut Framebuffer, rect: Rect, radius: CornerRadius, color: Color) {
    if radius.is_square() {
        fill_bounds(
            fb,
            i64::from(rect.x),
            i64::from(rect.y),
            i64::from(rect.x) + i64::from(rect.width),
            i64::from(rect.y) + i64::from(rect.height),
            color,
        );
        return;
    }
    let Some(outer) = RoundRect::new(rect, radius) else {
        return;
    };
    composite_shape(fb, outer, None, &color);
}

/// Composites an antialiased disk at continuous device-pixel coordinates.
///
/// The center has top-left origin. Fractional coordinates and radii are
/// retained through the same scanline coverage and source-over compositor
/// used by rounded rectangles. Work is clipped to the active framebuffer.
/// Nonfinite coordinates, centers outside the signed 32-bit pixel range,
/// nonpositive radii, radii above `i32::MAX`, and collapsed extents paint
/// nothing. Coverage is integrated over the existing 16 vertical samples
/// per row, not an exact analytic area integral.
pub fn fill_circle(fb: &mut Framebuffer, center: [f64; 2], radius: f64, color: Color) {
    let Some(disk) = RoundRect::disk(center, radius) else {
        return;
    };
    composite_shape(fb, disk, None, &color);
}

/// Fills the visible intersection of a rectangle with a linear gradient.
///
/// The gradient line is laid across `rect` itself, so its ends fall on the
/// rectangle's corners (CSS Images 3 section 3.1 with the box as the
/// gradient box). A rounded radius antialiases the corner arcs by the same
/// coverage [`fill_rect`] uses, so a gradient whose stops share one color
/// paints exactly what `fill_rect` paints with that color.
pub fn fill_gradient(
    fb: &mut Framebuffer,
    rect: Rect,
    radius: CornerRadius,
    gradient: &LinearGradient,
) {
    let Some(outer) = RoundRect::new(rect, radius) else {
        return;
    };
    let paint = PlacedGradient::new(
        gradient,
        (f64::from(rect.x), f64::from(rect.y)),
        (f64::from(rect.width), f64::from(rect.height)),
    );
    composite_shape(fb, outer, None, &paint);
}

/// Draws an inward border, blending each covered pixel exactly once.
///
/// A rounded radius paints the ring between the outer shape and the shape
/// inset by the border width, so the border follows the same arc as the fill
/// it encloses.
pub fn draw_rect_outline(
    fb: &mut Framebuffer,
    rect: Rect,
    width: i32,
    radius: CornerRadius,
    color: Color,
) {
    if width <= 0 || rect.width <= 0 || rect.height <= 0 {
        return;
    }
    if !radius.is_square() {
        let Some(outer) = RoundRect::new(rect, radius) else {
            return;
        };
        composite_shape(fb, outer, outer.inset(f64::from(width)), &color);
        return;
    }
    let left = i64::from(rect.x);
    let top = i64::from(rect.y);
    let right = left + i64::from(rect.width);
    let bottom = top + i64::from(rect.height);
    let width = i64::from(width);
    let inner_left = (left + width).min(right);
    let inner_right = (right - width).max(inner_left);
    let inner_top = (top + width).min(bottom);
    let inner_bottom = (bottom - width).max(inner_top);
    fill_bounds(fb, left, top, right, inner_top, color);
    fill_bounds(fb, left, inner_bottom, right, bottom, color);
    fill_bounds(fb, left, inner_top, inner_left, inner_bottom, color);
    fill_bounds(fb, inner_right, inner_top, right, inner_bottom, color);
}

/// Draws a clipped one-pixel line with source-over compositing.
///
/// The visible pixels are the intersection of the original ordered
/// Bresenham path with the active framebuffer clip. Work is logarithmic
/// in the endpoint distance plus one visit per visible pixel.
pub fn draw_line(fb: &mut Framebuffer, start: (i32, i32), end: (i32, i32), color: Color) {
    let Some(line) = RasterLine::clipped(start, end, fb.clip().rect()) else {
        return;
    };
    line.for_each_pixel(|x, y| fb.blend_pixel(x, y, color));
}

#[cfg(test)]
fn trace() -> tracing::subscriber::DefaultGuard {
    tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    )
}

#[cfg(test)]
mod circle_tests;

#[cfg(test)]
#[path = "rasterizer_tests.rs"]
mod tests;

#[cfg(test)]
mod clip_tests;

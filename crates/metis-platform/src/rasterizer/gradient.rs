//! Linear gradient paint after CSS Images 3, sections 3.1 and 3.4.
//!
//! A gradient is a direction and a list of color stops along the gradient
//! line. The line passes through the center of the box it paints, points in
//! the gradient's direction, and is long enough that its perpendiculars
//! through the ends touch opposite corners: `abs(W sin A) + abs(H cos A)` for a
//! `W` by `H` box and angle `A`. Each pixel takes the color at the projection
//! of its center onto that line.

use aequitas::systems::si::quantities::Angle;
use aequitas::systems::si::units::Degree;

use super::paint::Paint;
use crate::framebuffer::{Color, Framebuffer};

mod span;

/// CSS gradient bearing in degrees.
///
/// The binary64 degree value is preserved. The direction reduction compares
/// exact remainders such as `45` and `-135`; converting through radians and
/// back moves some of those bearings off the identity, including `-495°`,
/// which would leave the exact diagonal cancellation. [`Self::angle`] is the
/// aequitas projection for callers that need a quantity.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GradientBearing(f64);

impl GradientBearing {
    /// A degree value. Non-finite values are rejected by [`LinearGradient::new`].
    #[must_use]
    pub const fn from_degrees(degrees: f64) -> Self {
        Self(degrees)
    }

    /// The preserved degree value.
    #[must_use]
    pub const fn degrees(self) -> f64 {
        self.0
    }

    /// Projection into an aequitas angle. Not a bit-identity for every input.
    #[must_use]
    pub fn angle(self) -> Angle<f64> {
        Angle::from_unit::<Degree>(self.0)
    }
}

/// Most color stops one gradient carries.
///
/// Stop lookup is a linear scan per pixel, so the bound keeps it a handful of
/// comparisons.
pub const MAX_GRADIENT_STOPS: usize = 8;

/// A color stop as authored.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GradientStop {
    /// Straight RGBA color at the stop.
    pub color: Color,
    /// Position along the gradient line as a fraction of its length, or
    /// `None` to place the stop by the section 3.4.3 fixup.
    pub position: Option<f64>,
}

/// A stop after fixup, holding its color premultiplied by alpha.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ResolvedStop {
    position: f64,
    /// Reciprocal of the distance to the next stop, so interpolation
    /// multiplies instead of dividing per pixel; zero after the last stop and
    /// before a coincident one, where no fraction interpolates.
    inverse_span: f64,
    /// Red, green and blue scaled by alpha, then alpha; each in `[0, 255]`.
    premultiplied: [f64; 4],
}

/// A validated linear gradient: a direction and between two and
/// [`MAX_GRADIENT_STOPS`] stops in nondecreasing position order.
///
/// # Examples
///
/// ```
/// use metis_platform::framebuffer::Color;
/// use metis_platform::rasterizer::{GradientBearing, GradientStop, LinearGradient};
///
/// let stops = [
///     GradientStop { color: Color::WHITE, position: None },
///     GradientStop { color: Color::BLACK, position: None },
/// ];
/// // `to bottom`: white at the top edge, black at the bottom.
/// let gradient = LinearGradient::new(GradientBearing::from_degrees(180.0), &stops)
///     .expect("two finite stops");
/// assert_eq!(gradient.color_at_fraction(0.0), Color::WHITE);
/// assert_eq!(gradient.color_at_fraction(1.0), Color::BLACK);
/// assert!(LinearGradient::new(GradientBearing::from_degrees(180.0), &stops[..1]).is_none());
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct LinearGradient {
    /// CSS direction in device coordinates, with positive y pointing down.
    direction: Direction,
    /// The first stop, held apart so a gradient cannot be empty.
    first: ResolvedStop,
    /// The remaining stops in nondecreasing position order; at least one.
    rest: Box<[ResolvedStop]>,
}

impl LinearGradient {
    /// Validates a gradient pointing at `degrees`, where 0 points up and
    /// angles increase clockwise, and resolves its stop positions.
    ///
    /// Returns `None` when the angle or a position is not finite, or when
    /// there are fewer than two or more than [`MAX_GRADIENT_STOPS`] stops.
    #[must_use]
    pub fn new(bearing: GradientBearing, stops: &[GradientStop]) -> Option<Self> {
        let degrees = bearing.degrees();
        if !degrees.is_finite()
            || !(2..=MAX_GRADIENT_STOPS).contains(&stops.len())
            || stops
                .iter()
                .any(|stop| stop.position.is_some_and(|position| !position.is_finite()))
        {
            return None;
        }
        let mut resolved = resolve(stops).into_iter();
        let first = resolved.next()?;
        Some(Self {
            direction: Direction::from_degrees(degrees),
            first,
            rest: resolved.collect(),
        })
    }

    /// Straight color at `fraction` of the gradient line, measured from its
    /// start.
    ///
    /// Before the first stop the color is the first stop's and after the last
    /// it is the last stop's; between stops the premultiplied channels
    /// interpolate linearly (section 3.4.2).
    #[must_use]
    pub fn color_at_fraction(&self, fraction: f64) -> Color {
        let mut from = self.first;
        if fraction <= from.position {
            return straight(from.premultiplied);
        }
        for to in &self.rest {
            // Earlier stops returned for any fraction below their position,
            // so `from.position <= fraction < to.position` and the span is
            // positive.
            if fraction < to.position {
                let weight = (fraction - from.position) * from.inverse_span;
                let mut channels = [0.0; 4];
                for ((channel, start), end) in channels
                    .iter_mut()
                    .zip(from.premultiplied)
                    .zip(to.premultiplied)
                {
                    *channel = (end - start).mul_add(weight, start);
                }
                return straight(channels);
            }
            from = *to;
        }
        straight(from.premultiplied)
    }

    fn stops(&self) -> impl Iterator<Item = &ResolvedStop> {
        std::iter::once(&self.first).chain(&self.rest)
    }

    /// Whether every stop is fully opaque, so every pixel of the gradient is.
    fn is_opaque(&self) -> bool {
        self.stops().all(|stop| stop.premultiplied[3] >= 255.0)
    }

    /// Whether every stop is fully transparent.
    fn is_transparent(&self) -> bool {
        self.stops().all(|stop| stop.premultiplied[3] <= 0.0)
    }
}

/// The common magnitude of a diagonal's two components cancels from
/// the projection. Keep only their signs, without rounding sin and cos.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Direction(f64, f64);

impl Direction {
    fn from_degrees(degrees: f64) -> Self {
        // Keep the signed remainder. Adding 360 to a negative angle
        // can round its immediate neighbors onto an axis or diagonal.
        let turn = degrees % 360.0;
        match turn {
            45.0 | -315.0 => Self(1.0, -1.0),
            135.0 | -225.0 => Self(1.0, 1.0),
            225.0 | -135.0 => Self(-1.0, 1.0),
            315.0 | -45.0 => Self(-1.0, -1.0),
            _ => {
                // Subtract the closest quarter turn before converting to
                // radians. Sterbenz's lemma makes that subtraction exact.
                // Rotate (sin δ, -cos δ) by the removed quarter turns.
                let quarter = (turn / 90.0).round();
                let offset = turn - 90.0 * quarter;
                let (sine, cosine) = offset.to_radians().sin_cos();
                match quarter {
                    1.0 | -3.0 => Self(cosine, sine),
                    2.0 | -2.0 => Self(-sine, cosine),
                    3.0 | -1.0 => Self(-cosine, -sine),
                    _ => Self(sine, -cosine),
                }
            }
        }
    }
}

/// Applies the section 3.4.3 fixup and premultiplies each color.
///
/// A missing first position becomes 0 and a missing last position 1; a
/// position below an earlier one rises to the largest earlier position; each
/// run of unpositioned stops spreads evenly between its positioned
/// neighbours.
fn resolve(stops: &[GradientStop]) -> Vec<ResolvedStop> {
    let last = stops.len() - 1;
    let mut positions: Vec<Option<f64>> = stops.iter().map(|stop| stop.position).collect();
    positions[0] = positions[0].or(Some(0.0));
    positions[last] = positions[last].or(Some(1.0));
    let mut largest = f64::NEG_INFINITY;
    for position in positions.iter_mut().flatten() {
        largest = largest.max(*position);
        *position = largest;
    }
    let stop_count =
        |count: usize| u32::try_from(count).expect("invariant: a gradient has at most eight stops");
    let mut index = 0;
    while index < last {
        let start = positions[index].expect("invariant: every run starts after a positioned stop");
        let end = (index + 1..=last)
            .find(|candidate| positions[*candidate].is_some())
            .expect("invariant: the last stop is positioned");
        let high = positions[end].expect("invariant: the search found a positioned stop");
        let span = f64::from(stop_count(end - index));
        for (step, position) in positions[index + 1..end].iter_mut().enumerate() {
            let share = f64::from(stop_count(step + 1)) / span;
            *position = Some((high - start).mul_add(share, start));
        }
        index = end;
    }
    let mut resolved: Vec<ResolvedStop> = stops
        .iter()
        .zip(positions)
        .map(|(stop, position)| ResolvedStop {
            position: position.expect("invariant: the fixup positions every stop"),
            inverse_span: 0.0,
            premultiplied: premultiply(stop.color),
        })
        .collect();
    for index in 1..resolved.len() {
        let span = resolved[index].position - resolved[index - 1].position;
        if span > 0.0 {
            resolved[index - 1].inverse_span = span.recip();
        }
    }
    resolved
}

fn premultiply(color: Color) -> [f64; 4] {
    let alpha = f64::from(color.a);
    let scale = alpha / 255.0;
    [
        f64::from(color.r) * scale,
        f64::from(color.g) * scale,
        f64::from(color.b) * scale,
        alpha,
    ]
}

/// Rounds premultiplied channels back to a straight byte color.
fn straight(channels: [f64; 4]) -> Color {
    let [red, green, blue, alpha] = channels;
    if alpha <= 0.0 {
        return Color::TRANSPARENT;
    }
    // Opaque colors are already straight; skipping the division matters
    // because this runs once per pixel of a diagonal gradient.
    let unscale = if alpha >= 255.0 { 1.0 } else { 255.0 / alpha };
    Color::rgba(
        byte(red * unscale),
        byte(green * unscale),
        byte(blue * unscale),
        byte(alpha),
    )
}

/// Rounds a channel in `[0, 255]` half up to a byte.
///
/// Adding one half and truncating matches `f64::round` on nonnegative values
/// except for a fractional part within one ulp below one half, where the
/// addition itself rounds up, and avoids the library call `round` compiles to
/// on the baseline x86-64 target. The saturating float-to-byte cast already
/// clamps both ends. Below zero, adding half yields less than one, and
/// above 255 the cast still yields 255. A separate clamp is redundant.
fn byte(value: f64) -> u8 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the saturating cast truncates the shifted nonnegative channel and clamps both ends"
    )]
    let byte = (value + 0.5) as u8;
    byte
}

/// A gradient placed over one box: the fraction along the gradient line is
/// affine in the pixel center.
#[derive(Debug, Clone, Copy)]
pub(super) struct PlacedGradient<'gradient> {
    gradient: &'gradient LinearGradient,
    /// Box center in pixel-index coordinates and change per column and row.
    center: (f64, f64),
    step: Direction,
    span: f64,
    /// Whether the gradient line is vertical, so each row holds one color.
    row_uniform: bool,
    opaque: bool,
}

impl<'gradient> PlacedGradient<'gradient> {
    /// Places `gradient` over the box with top-left corner `(left, top)` and
    /// positive extent `width` by `height`.
    pub(super) fn new(
        gradient: &'gradient LinearGradient,
        (left, top): (f64, f64),
        (width, height): (f64, f64),
    ) -> Self {
        let center = (left + (width - 1.0) * 0.5, top + (height - 1.0) * 0.5);
        // Scaling both components by the same positive factor leaves
        // the ratio unchanged. For axes and diagonals the components
        // are 0 or ±1 and the span is W, H or W+H. The numerator is a
        // half-integer below 2^35 in magnitude for any integer Rect,
        // so it is exact even when the box is clipped or translated.
        let step = gradient.direction;
        let span = width * step.0.abs() + height * step.1.abs();
        Self {
            gradient,
            center,
            step,
            span,
            row_uniform: step.0 == 0.0,
            opaque: gradient.is_opaque(),
        }
    }

    fn fraction(&self, column: u32, row: u32) -> f64 {
        self.project(f64::from(column), f64::from(row))
    }

    #[inline]
    fn project(&self, column: f64, row: f64) -> f64 {
        // Subtract before projection. The center of any odd box then
        // maps to exactly one half, regardless of angle or translation.
        let dx = column - self.center.0;
        let dy = row - self.center.1;
        let distance = self
            .step
            .1
            .mul_add(dy, self.step.0.mul_add(dx, self.span * 0.5));
        distance / self.span
    }
}

impl Paint for PlacedGradient<'_> {
    fn is_transparent(&self) -> bool {
        self.gradient.is_transparent()
    }

    fn fill_run(&self, fb: &mut Framebuffer, row: u32, left: u32, right: u32) {
        if self.row_uniform {
            self.color_at(left, row).fill_run(fb, row, left, right);
            return;
        }
        if self.opaque {
            self.fill_opaque_row(fb.row_span_mut(row, left, right), row, left);
            return;
        }
        for column in left..right {
            self.color_at(column, row)
                .fill_run(fb, row, column, column + 1);
        }
    }

    fn color_at(&self, column: u32, row: u32) -> Color {
        self.gradient.color_at_fraction(self.fraction(column, row))
    }
}

#[cfg(test)]
#[path = "gradient_tests.rs"]
mod tests;

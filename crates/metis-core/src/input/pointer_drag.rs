//! Press-relative displacement in an application-selected coordinate space.
//!
//! The press and the current sample are affine positions. Their difference is
//! a length, and the captured scale multiplies that length. A displacement
//! therefore cannot be passed back where a point is required. The host
//! coordinate's binary64 value is stored as an aequitas [`Position`] in metres,
//! whose scale is one, so the stored number is the host's own coordinate.
//! Subtracting two positions yields a [`Length`] with that same difference.
//! The scale is a dimensionless positive factor from one host coordinate to one
//! output unit.

use aequitas::systems::si::quantities::{Length, Position};
use aequitas::systems::si::units::Meter;

use super::PointerDragError;

/// Horizontal affine coordinate. Distinct from [`VerticalPosition`].
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorizontalPosition(Position<f64>);

/// Vertical affine coordinate. Distinct from [`HorizontalPosition`].
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VerticalPosition(Position<f64>);

/// Positive scale from one horizontal host coordinate to one output unit.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorizontalScale(f64);

/// Positive scale from one vertical host coordinate to one output unit.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VerticalScale(f64);

/// A press or sample in the host coordinate space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointerPoint {
    x: HorizontalPosition,
    y: VerticalPosition,
}

impl PointerPoint {
    /// Finite host coordinates. The numbers are stored unchanged.
    ///
    /// # Errors
    /// Returns [`PointerDragError::InvalidCoordinate`] when either coordinate
    /// is not finite.
    pub fn try_host(x: f64, y: f64) -> Result<Self, PointerDragError> {
        if !x.is_finite() || !y.is_finite() {
            return Err(PointerDragError::InvalidCoordinate);
        }
        Ok(Self {
            x: HorizontalPosition(Position::from_unit::<Meter>(x)),
            y: VerticalPosition(Position::from_unit::<Meter>(y)),
        })
    }
}

/// Axis scales captured with a press.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointerScale {
    x: HorizontalScale,
    y: VerticalScale,
}

impl PointerScale {
    /// Finite scales greater than zero.
    ///
    /// # Errors
    /// Returns [`PointerDragError::InvalidScale`] otherwise.
    pub fn try_positive(x: f64, y: f64) -> Result<Self, PointerDragError> {
        if !x.is_finite() || !y.is_finite() || x <= 0.0 || y <= 0.0 {
            return Err(PointerDragError::InvalidScale);
        }
        Ok(Self {
            x: HorizontalScale(x),
            y: VerticalScale(y),
        })
    }
}

/// Scaled displacement. Distinct from [`PointerPoint`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointerDisplacement {
    x: Length<f64>,
    y: Length<f64>,
}

impl PointerDisplacement {
    /// Horizontal output in the host unit. The metre scale is one.
    #[must_use]
    pub fn horizontal(self) -> f64 {
        self.x.in_unit::<Meter>()
    }

    /// Vertical output in the host unit. The metre scale is one.
    #[must_use]
    pub fn vertical(self) -> f64 {
        self.y.in_unit::<Meter>()
    }

    /// Both host-unit components, horizontal then vertical.
    #[must_use]
    pub fn components(self) -> [f64; 2] {
        [self.horizontal(), self.vertical()]
    }
}

/// A validated pointer press and its captured coordinate scale.
///
/// Displacement is `(current - press) * scale` on each axis. Native hosts use
/// unit scale for screen-pixel coordinates. A host that reports normalized
/// coordinates can capture its backing extent as the scale. Later layout
/// changes do not alter the captured scale.
///
/// # Examples
///
/// ```
/// use metis_core::input::{PointerDrag, PointerPoint, PointerScale};
///
/// let drag = PointerDrag::try_new(
///     PointerPoint::try_host(0.25, 0.5)?,
///     PointerScale::try_positive(800.0, 600.0)?,
/// )?;
/// assert_eq!(
///     drag.displacement(PointerPoint::try_host(0.5, 0.25)?)?
///         .components(),
///     [200.0, -150.0]
/// );
/// # Ok::<(), metis_core::input::PointerDragError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct PointerDrag {
    origin: PointerPoint,
    units_per_coordinate: PointerScale,
}

impl PointerDrag {
    /// Captures a finite press coordinate and positive coordinate scale.
    ///
    /// # Errors
    ///
    /// Returns [`PointerDragError::InvalidCoordinate`] for a non-finite origin,
    /// or [`PointerDragError::InvalidScale`] unless both scale components are
    /// finite and greater than zero. Those checks live in the argument
    /// constructors.
    pub fn try_new(
        origin: PointerPoint,
        units_per_coordinate: PointerScale,
    ) -> Result<Self, PointerDragError> {
        Ok(Self {
            origin,
            units_per_coordinate,
        })
    }

    /// Returns the scaled displacement from the captured press coordinate.
    ///
    /// # Errors
    ///
    /// Returns [`PointerDragError::InvalidCoordinate`] for a non-finite current
    /// coordinate. Returns [`PointerDragError::UnrepresentableDisplacement`] if
    /// subtraction or scaling produces a non-finite value.
    pub fn displacement(
        self,
        current: PointerPoint,
    ) -> Result<PointerDisplacement, PointerDragError> {
        let delta_x = current.x.0 - self.origin.x.0;
        let delta_y = current.y.0 - self.origin.y.0;
        if !delta_x.as_base().is_finite() || !delta_y.as_base().is_finite() {
            return Err(PointerDragError::UnrepresentableDisplacement);
        }
        let displacement_x = delta_x * self.units_per_coordinate.x.0;
        let displacement_y = delta_y * self.units_per_coordinate.y.0;
        if !displacement_x.as_base().is_finite() || !displacement_y.as_base().is_finite() {
            return Err(PointerDragError::UnrepresentableDisplacement);
        }
        Ok(PointerDisplacement {
            x: displacement_x,
            y: displacement_y,
        })
    }

    /// Returns the largest square displacement contained in the raw drag.
    ///
    /// For raw displacement `d`, the shared magnitude is
    /// `m = min(abs(d[0]), abs(d[1]))`. Each nonzero result component has
    /// magnitude `m` and keeps the corresponding raw sign. A zero magnitude
    /// returns `[0.0, 0.0]`, including when either raw component is negative
    /// zero. The calculation uses the coordinate scale captured by this drag.
    ///
    /// # Errors
    ///
    /// Returns the same [`PointerDragError`] as [`Self::displacement`] for the
    /// same `current` coordinate.
    ///
    /// # Examples
    ///
    /// ```
    /// use metis_core::input::{PointerDrag, PointerPoint, PointerScale};
    ///
    /// let drag = PointerDrag::try_new(
    ///     PointerPoint::try_host(10.0, -3.0)?,
    ///     PointerScale::try_positive(2.0, 0.5)?,
    /// )?;
    /// let current = PointerPoint::try_host(4.0, 5.0)?;
    /// assert_eq!(drag.displacement(current)?.components(), [-12.0, 4.0]);
    /// assert_eq!(
    ///     drag.square_displacement(current)?.components(),
    ///     [-4.0, 4.0]
    /// );
    /// # Ok::<(), metis_core::input::PointerDragError>(())
    /// ```
    pub fn square_displacement(
        self,
        current: PointerPoint,
    ) -> Result<PointerDisplacement, PointerDragError> {
        let raw = self.displacement(current)?;
        let raw_x = raw.horizontal();
        let raw_y = raw.vertical();
        let magnitude = raw_x.abs().min(raw_y.abs());
        if magnitude <= 0.0 {
            return Ok(PointerDisplacement {
                x: Length::from_unit::<Meter>(0.0),
                y: Length::from_unit::<Meter>(0.0),
            });
        }
        Ok(PointerDisplacement {
            x: Length::from_unit::<Meter>(magnitude.copysign(raw_x)),
            y: Length::from_unit::<Meter>(magnitude.copysign(raw_y)),
        })
    }
}

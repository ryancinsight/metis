//! Integer slider lattice and its projection onto a discrete track.
use std::io;

/// An inclusive signed integer range with a positive, evenly dividing step.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Slider {
    min: i32,
    max: i32,
    step: u32,
    value: i32,
}

impl Slider {
    /// Create a slider at a selectable value.
    ///
    /// # Errors
    /// Rejects empty, inverted or uneven ranges and initial values off the lattice.
    pub fn new(min: i32, max: i32, step: u32, value: i32) -> io::Result<Self> {
        let slider = Self {
            min,
            max,
            step,
            value,
        };
        if min >= max
            || step == 0
            || !max.abs_diff(min).is_multiple_of(step)
            || !slider.admits(value)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid slider domain or value",
            ));
        }
        Ok(slider)
    }

    pub(super) fn admits(self, value: i32) -> bool {
        (self.min..=self.max).contains(&value) && value.abs_diff(self.min).is_multiple_of(self.step)
    }

    pub(super) fn set(&mut self, value: i32) {
        debug_assert!(self.admits(value));
        self.value = value;
    }

    pub(super) fn value(self) -> i32 {
        self.value
    }

    pub(super) fn adjust(self, delta: i8) -> i32 {
        // Up to 128 unsigned steps can exceed both signed and unsigned 32-bit ranges.
        let next = i64::from(self.value) + i64::from(delta) * i64::from(self.step);
        i32::try_from(next.clamp(i64::from(self.min), i64::from(self.max)))
            .expect("clamped to domain")
    }

    pub(super) fn endpoint(self, upper: bool) -> i32 {
        if upper { self.max } else { self.min }
    }

    fn intervals(self) -> u32 {
        self.max.abs_diff(self.min) / self.step
    }

    pub(super) fn select(self, offset: u32, span: u32) -> i32 {
        let tick = project(offset, span, self.intervals());
        self.min
            .checked_add_unsigned(tick * self.step)
            .expect("tick in domain")
    }

    pub(super) fn offset(self, span: u32) -> u32 {
        project(
            self.value.abs_diff(self.min) / self.step,
            self.intervals(),
            span,
        )
    }
}

/// Round to nearest, ties toward the larger tick. For M = 2^32 - 1,
/// the numerator is at most M² + floor(M/2) < 2^64. Positive domains
/// map both endpoints exactly and preserve order.
fn project(position: u32, source: u32, target: u32) -> u32 {
    debug_assert!(source != 0 && position <= source);
    let numerator = u64::from(position) * u64::from(target) + u64::from(source / 2);
    u32::try_from(numerator / u64::from(source)).expect("projection within target")
}

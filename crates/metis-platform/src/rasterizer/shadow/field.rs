//! The blurred shape, evaluated row by row over one tile of columns.
//!
//! Output row `y` at column `x` sums, over the source rows in the vertical
//! window, the source row's horizontal profile weighted by the Gaussian's
//! mass over that row. A straight source row spans the full width, so its
//! profile is the kernel's interval sum `E(x)` and the straight rows together
//! contribute `E(x)` times one interval of the running sum. An arc row's
//! extent varies across its height, so it is integrated as `S` slabs, each
//! with the arc's extent at its centre, an exact profile along x and the
//! Gaussian's exact mass over the slab along y.
//!
//! Only arc rows are stored, in a ring keyed by their ordinal among the arc
//! rows. Top-band ordinals run straight into bottom-band ones, so the arc rows
//! any window reaches form one contiguous run of at most `min(2K + 1, 2r)`
//! ordinals and never collide in a ring of that many slots.

use std::ops::Range;

use super::kernel::{Kernel, index, small_float};
use crate::rasterizer::round_rect::RoundRect;

/// Shape geometry in coordinates local to the shadow's top-left corner.
pub(super) struct Shape {
    pub(super) width: i64,
    pub(super) height: i64,
    pub(super) radius: i64,
    pub(super) outline: RoundRect,
}

impl Shape {
    /// Position of an arc row among the arc rows, top band first.
    fn arc_ordinal(&self, row: i64) -> i64 {
        if row < self.radius {
            row
        } else {
            self.radius + row - (self.height - self.radius)
        }
    }
}

/// Elements kept in [`FieldScratch::profiles`] between shadow misses.
///
/// Ordinary blurs stay well under 512 KiB; oversized blurs up to `MAX_BLUR`
/// (~7.3 MB) are trimmed back to this bound right after rendering.
const RETAINED_PROFILE_ELEMENTS: usize = 1 << 16;
const RETAINED_SLOT_ELEMENTS: usize = 1 << 10;

/// Reusable scratch buffers for evaluating blurred shadow tiles.
#[derive(Default)]
pub(super) struct FieldScratch {
    columns: Vec<i64>,
    profiles: Vec<f64>,
    tags: Vec<Option<i64>>,
    values: Vec<f64>,
}

impl FieldScratch {
    /// Trims oversized buffers after a large blur so one blur cannot pin 7.3 MB.
    pub(super) fn trim(&mut self) {
        self.columns.clear();
        self.profiles.clear();
        self.tags.clear();
        self.values.clear();
        self.columns.shrink_to(RETAINED_SLOT_ELEMENTS);
        self.profiles.shrink_to(RETAINED_PROFILE_ELEMENTS);
        self.tags.shrink_to(RETAINED_SLOT_ELEMENTS);
        self.values.shrink_to(RETAINED_SLOT_ELEMENTS);
    }

    /// Drops every scratch buffer and frees its heap capacity.
    pub(super) fn release(&mut self) {
        *self = Self::default();
    }

    #[cfg(test)]
    pub(super) fn retained_bytes(&self) -> usize {
        self.columns.capacity() * std::mem::size_of::<i64>()
            + self.profiles.capacity() * std::mem::size_of::<f64>()
            + self.tags.capacity() * std::mem::size_of::<Option<i64>>()
            + self.values.capacity() * std::mem::size_of::<f64>()
    }

    #[cfg(test)]
    pub(super) const fn retained_bound() -> usize {
        RETAINED_SLOT_ELEMENTS * std::mem::size_of::<i64>()
            + RETAINED_PROFILE_ELEMENTS * std::mem::size_of::<f64>()
            + RETAINED_SLOT_ELEMENTS * std::mem::size_of::<Option<i64>>()
            + RETAINED_SLOT_ELEMENTS * std::mem::size_of::<f64>()
    }

    #[cfg(test)]
    pub(super) fn profiles_ptr(&self) -> *const f64 {
        self.profiles.as_ptr()
    }

    #[cfg(test)]
    pub(super) fn profiles_capacity(&self) -> usize {
        self.profiles.capacity()
    }
}

fn reserve_exact_cleared<T>(buffer: &mut Vec<T>, needed: usize) -> bool {
    buffer.clear();
    if needed > buffer.capacity() && buffer.try_reserve_exact(needed).is_err() {
        return false;
    }
    true
}

/// The blurred shape over one tile of visible columns.
pub(super) struct Field<'shape> {
    kernel: &'shape Kernel,
    shape: &'shape Shape,
    /// Local columns `[low, high)` whose horizontal pass is the full mass.
    interior: Range<i64>,
    /// Tile columns left of the interior.
    left: Range<i64>,
    /// Tile columns right of the interior.
    right: Range<i64>,
    scratch: &'shape mut FieldScratch,
}

impl<'shape> Field<'shape> {
    /// Prepares evaluation; [`Self::set_tile`] selects the columns.
    pub(super) fn new(
        kernel: &'shape Kernel,
        shape: &'shape Shape,
        scratch: &'shape mut FieldScratch,
    ) -> Option<Self> {
        let reach = kernel.reach;
        // Columns whose kernel window sees only full rows of the shape.
        let low = shape.radius + reach;
        let high = shape.width - shape.radius - reach;
        let interior = if low < high { low..high } else { 0..0 };
        let slots = index((2 * reach + 1).min(2 * shape.radius));
        if !reserve_exact_cleared(&mut scratch.tags, slots) {
            return None;
        }
        scratch.tags.resize(slots, None);
        Some(Self {
            kernel,
            shape,
            interior,
            left: 0..0,
            right: 0..0,
            scratch,
        })
    }

    /// Local columns whose value is [`Self::interior_value`].
    pub(super) fn interior(&self) -> Range<i64> {
        self.interior.clone()
    }

    /// Restricts evaluation to the local columns `tile`, reusing storage.
    pub(super) fn set_tile(&mut self, tile: Range<i64>) -> bool {
        (self.left, self.right) = if self.interior.is_empty() {
            (tile.clone(), tile.end..tile.end)
        } else {
            let split = tile.end.min(self.interior.start).max(tile.start);
            let resume = tile.start.max(self.interior.end).min(tile.end);
            (tile.start..split, resume..tile.end)
        };
        let stored = index(self.left.end - self.left.start)
            .saturating_add(index(self.right.end - self.right.start));
        let Some(profiles_len) = self
            .scratch
            .tags
            .len()
            .checked_mul(self.kernel.subrows)
            .and_then(|count| count.checked_mul(stored))
        else {
            return false;
        };
        if !reserve_exact_cleared(&mut self.scratch.columns, stored)
            || !reserve_exact_cleared(&mut self.scratch.values, stored)
            || !reserve_exact_cleared(&mut self.scratch.profiles, profiles_len)
        {
            return false;
        }
        self.scratch
            .columns
            .extend(self.left.clone().chain(self.right.clone()));
        self.scratch.values.resize(stored, 0.0);
        self.scratch.profiles.resize(profiles_len, 0.0);
        self.scratch.tags.fill(None);
        true
    }

    /// Value at an interior column: the full horizontal mass times the
    /// vertical convolution of the shape's row interval.
    pub(super) fn interior_value(&self, row: i64) -> f64 {
        self.kernel.total() * self.kernel.interval(row, self.shape.height)
    }

    /// Evaluates output row `row` at every stored column.
    pub(super) fn evaluate(&mut self, row: i64) {
        let (kernel, shape) = (self.kernel, self.shape);
        let radius = shape.radius;
        // Summed taps over the straight source rows `[r, h - r)`.
        let straight = kernel.interval(row - radius, shape.height - 2 * radius);
        for (value, &column) in self.scratch.values.iter_mut().zip(&self.scratch.columns) {
            *value = straight * kernel.interval(column, shape.width);
        }
        let reach = kernel.reach;
        let stored = self.scratch.columns.len();
        let subrows = kernel.subrows;
        for band in [0..radius, shape.height - radius..shape.height] {
            let sources = band.start.max(row - reach)..band.end.min(row + reach + 1);
            for source in sources {
                let slot = self.ensure(source);
                for slab in 0..subrows {
                    let weight = kernel.slab(row - source, slab);
                    let start = (slot * subrows + slab) * stored;
                    let profile = &self.scratch.profiles[start..start + stored];
                    for (value, horizontal) in self.scratch.values.iter_mut().zip(profile) {
                        *value += weight * horizontal;
                    }
                }
            }
        }
    }

    /// Profiles arc row `row` into its slot unless the slot already holds it.
    fn ensure(&mut self, row: i64) -> usize {
        let slots = i64::try_from(self.scratch.tags.len()).expect("invariant: the ring is small");
        let slot = index(self.shape.arc_ordinal(row).rem_euclid(slots));
        if self.scratch.tags[slot] == Some(row) {
            return slot;
        }
        let stored = self.scratch.columns.len();
        let subrows = self.kernel.subrows;
        let height = small_float(i64::try_from(subrows).expect("invariant: at most 16 slabs"));
        for slab in 0..subrows {
            let offset = small_float(i64::try_from(slab).expect("invariant: at most 16 slabs"));
            // The slab centre, which for sixteen slabs is exactly the fill's
            // coverage sample.
            let centre = small_float(row) + (offset + 0.5) / height;
            let (low, high) = self.shape.outline.extent_at(centre);
            let start = (slot * subrows + slab) * stored;
            for (profile, &column) in self.scratch.profiles[start..start + stored]
                .iter_mut()
                .zip(&self.scratch.columns)
            {
                *profile = self.kernel.profile(low, high, small_float(column));
            }
        }
        self.scratch.tags[slot] = Some(row);
        slot
    }

    /// Value of the last evaluated row at a column outside the interior.
    pub(super) fn edge_value(&self, column: i64) -> f64 {
        let position = if column < self.left.end {
            column - self.left.start
        } else {
            (self.left.end - self.left.start) + column - self.right.start
        };
        self.scratch.values[index(position)]
    }
}

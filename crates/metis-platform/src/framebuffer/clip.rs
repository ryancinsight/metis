//! The region of a framebuffer that writes may change.

use super::{Framebuffer, Rect};

/// The half-open pixel region writes may change.
///
/// Rasterizers bound their visible rows and columns by it, so narrowing the
/// clip narrows their work as well as their writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clip {
    left: u32,
    top: u32,
    right: u32,
    bottom: u32,
}

impl Clip {
    pub(super) const fn new(left: u32, top: u32, right: u32, bottom: u32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }
    pub(crate) fn from_rect(rect: Rect, width: u32, height: u32) -> Self {
        let bound = |start: i32, extent: i32, limit: u32| {
            let low = i64::from(start).clamp(0, i64::from(limit));
            let high = (i64::from(start) + i64::from(extent.max(0))).clamp(low, i64::from(limit));
            let fits = "invariant: a coordinate clamped to the surface fits u32";
            (
                u32::try_from(low).expect(fits),
                u32::try_from(high).expect(fits),
            )
        };
        let (left, right) = bound(rect.x, rect.width, width);
        let (top, bottom) = bound(rect.y, rect.height, height);
        Self::new(left, top, right, bottom)
    }
    // For half-open intervals a point must meet both lower bounds and
    // both upper bounds. Collapse disjoint intervals to an empty span.
    fn intersect(self, other: Self) -> Self {
        let right = self.right.min(other.right);
        let bottom = self.bottom.min(other.bottom);
        Self::new(
            self.left.max(other.left).min(right),
            self.top.max(other.top).min(bottom),
            right,
            bottom,
        )
    }

    /// First writable column.
    #[must_use]
    pub const fn left(self) -> u32 {
        self.left
    }
    /// First writable row.
    #[must_use]
    pub const fn top(self) -> u32 {
        self.top
    }
    /// Column after the last writable one.
    #[must_use]
    pub const fn right(self) -> u32 {
        self.right
    }
    /// Row after the last writable one.
    #[must_use]
    pub const fn bottom(self) -> u32 {
        self.bottom
    }
    /// Reports whether no pixel is writable.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.right <= self.left || self.bottom <= self.top
    }
    pub(super) const fn contains(self, x: u32, y: u32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
    /// The clip as a [`Rect`].
    pub(crate) fn rect(self) -> Rect {
        let edge = |value: u32| {
            i32::try_from(value)
                .expect("invariant: Framebuffer::new bounds each dimension by i32::MAX")
        };
        Rect::new(
            edge(self.left),
            edge(self.top),
            edge(self.right.saturating_sub(self.left)),
            edge(self.bottom.saturating_sub(self.top)),
        )
    }
}

/// Restores the enclosing clip when a clipped render ends, unwinding
/// included, so a panic inside it cannot leave later writes silently narrowed.
pub(super) struct ClipScope<'surface> {
    pub(super) surface: &'surface mut Framebuffer,
    parent: Clip,
}

impl<'surface> ClipScope<'surface> {
    pub(super) fn narrow(surface: &'surface mut Framebuffer, clip: Clip) -> Self {
        let parent = surface.clip();
        surface.set_clip(parent.intersect(clip));
        Self { surface, parent }
    }
}

impl Drop for ClipScope<'_> {
    fn drop(&mut self) {
        // A callback can replace the framebuffer with a smaller allocation.
        self.surface
            .set_clip(self.parent.intersect(self.surface.surface()));
    }
}

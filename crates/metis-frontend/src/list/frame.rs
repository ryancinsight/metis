//! A frame borrows the viewport so it cannot outlive a scroll or a removal.
use super::Viewport;

/// A visible binding and its current geometry. Row zero starts at content zero.
pub struct Row<'a, K, B> {
    /// Stable model identity.
    pub key: &'a K,
    /// Current source index.
    pub index: usize,
    /// Signed top relative to the viewport, negative on a clipped first row.
    pub top: i64,
    /// Full measured stride in logical pixels.
    pub extent: u32,
    /// Selection is independent of viewport focus.
    pub selected: bool,
    /// The host resource created on entry, retained through visible changes.
    pub binding: &'a B,
}

/// Complete visible interval. Prefix, rows and suffix partition the content.
pub struct Frame<'a, K, B>(pub(super) &'a Viewport<K, B>);

impl<K: Ord + Clone, B> Viewport<K, B> {
    /// Acquire bindings for entrants only. Surviving bindings keep their
    /// identity. A factory must stage detached resources until success.
    ///
    /// # Errors
    /// Propagates the factory error after releasing staged bindings.
    /// The new geometry remains current and can be retried.
    pub fn frame<E>(
        &mut self,
        mut mount: impl FnMut(&K) -> Result<B, E>,
    ) -> Result<Frame<'_, K, B>, E> {
        // After refresh, live is a subset of the visible keys. Equal
        // cardinality proves completeness without another key walk.
        if self.live.len() != self.visible.items.len() {
            let mut staged = Vec::new();
            for key in &self.layout.keys[self.visible.items.clone()] {
                if !self.live.contains_key(key) {
                    staged.push((key.clone(), mount(key)?));
                }
            }
            self.live.extend(staged);
        }
        Ok(Frame(self))
    }
}

impl<K: Ord + Clone, B> Frame<'_, K, B> {
    /// Count of all rows, including offscreen rows.
    #[must_use]
    pub fn row_count(&self) -> usize {
        self.0.layout.keys.len()
    }
    /// Total content height in logical pixels.
    #[must_use]
    pub fn total_extent(&self) -> u64 {
        self.0.total_extent()
    }
    /// Unmounted extent before the first visible row.
    #[must_use]
    pub const fn before(&self) -> u64 {
        self.0.visible.start
    }
    /// Unmounted extent after the last visible row.
    #[must_use]
    pub fn after(&self) -> u64 {
        self.0.total_extent() - self.0.visible.end
    }
    /// Actual clamped content offset.
    #[must_use]
    pub const fn offset(&self) -> u64 {
        self.0.offset()
    }
    /// Visible height in logical pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.0.height()
    }
    /// Visit visible rows in presentation order without building a vector.
    ///
    /// # Panics
    /// Only if the private extent index disagrees with the mounted interval.
    #[must_use]
    pub fn rows(&self) -> impl ExactSizeIterator<Item = Row<'_, K, B>> {
        self.0.visible.items.clone().map(|index| {
            let key = &self.0.layout.keys[index];
            let span = self.0.layout.span(index);
            let coord = |x| i64::try_from(x).expect("total at most 2^36");
            Row {
                key,
                index,
                top: coord(span.start) - coord(self.offset()),
                extent: u32::try_from(span.end - span.start).expect("bounded row"),
                selected: self.0.selected() == Some(key),
                binding: &self.0.live[key],
            }
        })
    }
}

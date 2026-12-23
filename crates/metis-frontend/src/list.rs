//! A vertically scrolling keyed list. See [the projection rules](https://github.com/ryancinsight/metis/blob/main/crates/metis-frontend/src/list/design.md).
mod frame;
mod input;
mod layout;
mod software;

pub use frame::{Frame, Row};
use layout::Layout;
use metis_ui_lang::VisibleWindow;
use std::collections::BTreeMap;

/// A rejected edit leaves the old projection and all bindings intact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListError {
    /// A key occurs more than once in the submitted order.
    Duplicate,
    /// The measurement has no matching row.
    Missing,
    /// A row stride must be in `1..=MAX_ITEM_EXTENT` logical pixels.
    Extent,
    /// The extent index refused the list size or storage reservation.
    Capacity,
}

impl std::fmt::Display for ListError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Duplicate => "duplicate list key",
            Self::Missing => "unknown list key",
            Self::Extent => "list stride outside the supported range",
            Self::Capacity => "list exceeds index capacity",
        })
    }
}
impl std::error::Error for ListError {}

/// Stable selection and live row bindings over an ordered sequence of keys.
///
/// Use positive logical pixel strides including any trailing gap. The key
/// identifies the data source, not the row number. Change content through
/// that source or retire the key before assigning it to different data.
/// Binding destructors must not dispatch back into the viewport.
pub struct Viewport<K, B> {
    layout: Layout<K>,
    visible: VisibleWindow,
    height: u32,
    selected: Option<K>,
    live: BTreeMap<K, B>,
}

impl<K: Ord + Clone, B> Viewport<K, B> {
    /// Create an empty viewport of the given height in logical pixels.
    #[must_use]
    pub fn new(height: u32) -> Self {
        let layout = Layout::empty();
        let visible = layout.index.window(0, height);
        Self {
            layout,
            visible,
            height,
            selected: None,
            live: BTreeMap::new(),
        }
    }
    /// The clamped top pixel in content coordinates.
    #[must_use]
    pub const fn offset(&self) -> u64 {
        self.visible.offset
    }
    /// Height of the host's clipping surface in logical pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }
    /// Currently selected key, including when scrolled off screen.
    #[must_use]
    pub const fn selected(&self) -> Option<&K> {
        self.selected.as_ref()
    }
    /// Height of the entire list, including offscreen rows.
    #[must_use]
    pub fn total_extent(&self) -> u64 {
        self.layout.index.total_extent()
    }

    /// Replace the ordering and measurements in one transaction. The first
    /// visible key keeps its intra-row pixel where possible. If removed,
    /// prefer its first surviving successor, then its nearest predecessor.
    ///
    /// # Errors
    /// Returns a [`ListError`] for invalid strides, duplicate keys or bounds.
    pub fn replace(&mut self, rows: impl IntoIterator<Item = (K, u32)>) -> Result<(), ListError> {
        let next = Layout::from_rows(rows)?;
        let origin = self.layout.reanchor(&self.visible, &next);
        self.selected
            .take_if(|key| !next.positions.contains_key(key));
        self.layout = next;
        self.refresh(origin);
        Ok(())
    }

    /// Update a single measured stride without rebuilding the extent tree.
    ///
    /// # Errors
    /// Returns [`ListError::Missing`] or [`ListError::Extent`] for an invalid edit.
    pub fn measure(&mut self, key: &K, stride: u32) -> Result<(), ListError> {
        let index = *self.layout.positions.get(key).ok_or(ListError::Missing)?;
        layout::validate(stride)?;
        let old = self.layout.span(index);
        if old.end - old.start == u64::from(stride) {
            return Ok(());
        }
        self.layout
            .index
            .set_extent(index, stride)
            .map_err(|_| ListError::Extent)?;
        let origin = self.layout.anchor(&self.visible);
        self.refresh(origin);
        Ok(())
    }

    /// Change the visible height, clamping the previous origin at the end.
    pub fn resize(&mut self, height: u32) {
        if self.height != height {
            self.height = height;
            self.refresh(self.offset());
        }
    }
    /// Scroll to an absolute pixel offset, clamped to the scrollable range.
    pub fn scroll_to(&mut self, offset: u64) {
        if self.offset() != offset {
            self.refresh(offset);
        }
    }
    /// Positive deltas move toward the end of the list.
    pub fn scroll_by(&mut self, pixels: i64) {
        self.scroll_to(self.offset().saturating_add_signed(pixels));
    }
    fn refresh(&mut self, origin: u64) {
        self.visible = self.layout.index.window(origin, self.height);
        self.live.retain(|key, _| {
            self.layout
                .positions
                .get(key)
                .is_some_and(|i| self.visible.items.contains(i))
        });
    }
}

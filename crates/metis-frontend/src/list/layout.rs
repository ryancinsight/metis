//! Stable-key lookup beside the one authoritative extent index.
use super::ListError;
use metis_ui_lang::{
    VirtualList, VisibleWindow,
    layout::{MAX_ITEM_EXTENT, MAX_VIRTUAL_ITEMS},
};
use std::{collections::BTreeMap, ops::Range};

pub(super) struct Layout<K> {
    pub(super) keys: Vec<K>,
    pub(super) positions: BTreeMap<K, usize>,
    pub(super) index: VirtualList,
}

pub(super) fn validate(extent: u32) -> Result<(), ListError> {
    if (1..=MAX_ITEM_EXTENT).contains(&extent) {
        Ok(())
    } else {
        Err(ListError::Extent)
    }
}

impl<K: Ord + Clone> Layout<K> {
    pub(super) fn empty() -> Self {
        Self {
            keys: Vec::new(),
            positions: BTreeMap::new(),
            index: VirtualList::variable(&[]).expect("empty index needs no storage"),
        }
    }
    pub(super) fn from_rows(rows: impl IntoIterator<Item = (K, u32)>) -> Result<Self, ListError> {
        let mut keys = Vec::new();
        let mut positions = BTreeMap::new();
        let mut extents = Vec::new();
        for (key, extent) in rows {
            if keys.len() == MAX_VIRTUAL_ITEMS {
                return Err(ListError::Capacity);
            }
            validate(extent)?;
            if positions.insert(key.clone(), keys.len()).is_some() {
                return Err(ListError::Duplicate);
            }
            keys.push(key);
            extents.push(extent);
        }
        let index = VirtualList::variable(&extents).map_err(|_| ListError::Capacity)?;
        Ok(Self {
            keys,
            positions,
            index,
        })
    }

    pub(super) fn span(&self, index: usize) -> Range<u64> {
        self.index
            .item_span(index)
            .expect("index belongs to the validated order")
    }

    // A clamped hidden viewport may point exactly one past the last key.
    pub(super) fn anchor(&self, previous: &VisibleWindow) -> u64 {
        self.at(previous.items.start, previous.offset - previous.start)
    }

    fn at(&self, index: usize, inset: u64) -> u64 {
        let Some(span) = self.index.item_span(index) else {
            return self.index.total_extent();
        };
        // Extents are positive and the bounded total is at most 2^36.
        span.start + inset.min(span.end - span.start - 1)
    }

    pub(super) fn reanchor(&self, previous: &VisibleWindow, next: &Self) -> u64 {
        let first = previous.items.start;
        let Some(key) = self.keys.get(first) else {
            return if self.keys.is_empty() {
                0
            } else {
                next.index.total_extent()
            };
        };
        if let Some(&position) = next.positions.get(key) {
            return next.at(position, previous.offset - previous.start);
        }
        self.keys[first + 1..]
            .iter()
            .chain(self.keys[..first].iter().rev())
            .find_map(|k| next.positions.get(k))
            .map_or(0, |&i| next.at(i, 0))
    }
}

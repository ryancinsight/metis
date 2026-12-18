//! Nonzero winding at monotonically increasing sample heights.

use super::Point;

type Edge = (Point, Point);

/// Before admission the key is the lower y. While active it is the
/// intersection x on the current row. The ordinal always identifies the
/// original directed edge and therefore its order among equal crossings.
pub(super) struct Event {
    key: f64,
    ordinal: usize,
}

impl Event {
    fn compare(&self, other: &Self) -> std::cmp::Ordering {
        self.key
            .total_cmp(&other.key)
            .then_with(|| self.ordinal.cmp(&other.ordinal))
    }
}

/// Partition the winding scratch into retired, active and future edges.
/// Only the future suffix must remain sorted by y. Once an edge ends it
/// cannot cross a later row. Its slot can exchange with the first active
/// edge, already evaluated on this row. After the initial sort and apart
/// from ordering hits, the scan takes O(edges + rows + hits) operations.
/// It reuses the winding buffer and introduces no incremental x rounding.
pub(super) struct Sweep<'a> {
    edges: &'a [Edge],
    events: &'a mut [Event],
    first: usize,
    end: usize,
}

impl<'a> Sweep<'a> {
    pub(super) fn new(edges: &'a [Edge], scratch: &'a mut Vec<Event>) -> Self {
        scratch.clear();
        scratch.extend(edges.iter().enumerate().map(|(ordinal, (a, b))| Event {
            key: a.y.min(b.y),
            ordinal,
        }));
        scratch.sort_unstable_by(Event::compare);
        Self {
            edges,
            events: scratch,
            first: 0,
            end: 0,
        }
    }

    /// Half-open in y. A horizontal edge expires before its first hit.
    /// Sorting ties by original ordinal reproduces the full scan's stable
    /// x sort. Splitting or joining touching spans can change an alpha tie
    /// in floating point even when their exact union is unchanged.
    pub(super) fn crossings(&mut self, y: f64, left: f64) -> impl Iterator<Item = (f64, i32)> {
        while self.end < self.events.len() && self.events[self.end].key <= y {
            self.end += 1;
        }
        for index in self.first..self.end {
            let (from, to) = self.edges[self.events[index].ordinal];
            let (low, high) = if from.y < to.y {
                (from, to)
            } else {
                (to, from)
            };
            if y >= high.y {
                self.events.swap(self.first, index);
                self.first += 1;
                continue;
            }
            let x = (y - low.y) / (high.y - low.y) * (high.x - low.x) + low.x;
            self.events[index].key = x - left;
        }
        let active = &mut self.events[self.first..self.end];
        active.sort_unstable_by(Event::compare);
        active.iter().map(|hit| {
            let (from, to) = self.edges[hit.ordinal];
            (hit.key, if from.y < to.y { 1 } else { -1 })
        })
    }
}

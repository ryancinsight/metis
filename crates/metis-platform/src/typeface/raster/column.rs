//! Column contributions to the signed-area prefix sum.
use super::cell;

pub(super) struct Column {
    index: usize,
    within: f64,
}

impl Column {
    /// A piece left of the bitmap covers the whole row to its right, so
    /// column zero carries it. A piece at or beyond the right edge is invisible.
    pub(super) fn at(x: f64, width: usize) -> Option<Self> {
        let x = if x < 0.0 { 0.0 } else { x };
        Some(Self {
            index: cell(x, width)?,
            within: x - x.floor(),
        })
    }

    /// The current pixel receives its right-hand fraction. After the next
    /// column the prefix sum carries the full signed height.
    pub(super) fn deposit(&self, row: &mut [f64], dy: f64) {
        row[self.index] += dy * (1.0 - self.within);
        row[self.index + 1] += dy * self.within;
    }

    /// A vertical edge has constant x. Its signed height in row r is the
    /// length of [low, high) intersected with [r, r+1), with the edge's sign.
    /// A full row contributes exactly ±1. Dividing both crossings by the
    /// segment height and multiplying back can round below that value and
    /// change the byte at a half-pixel boundary.
    pub(super) fn vertical(&self, buffer: &mut [f64], stride: usize, from: f64, to: f64) {
        let rows = buffer.chunks_exact_mut(stride);
        let (low, high) = (from.min(to), from.max(to));
        let Some(first) = cell(low.max(0.0), rows.len()) else {
            return;
        };
        for (index, row) in rows.enumerate().skip(first) {
            let top = f64::from(u32::try_from(index).expect("invariant: rows fit u32"));
            if top >= high {
                break;
            }
            let overlap = high.min(top + 1.0) - low.max(top);
            self.deposit(row, overlap.copysign(to - from));
        }
    }
}

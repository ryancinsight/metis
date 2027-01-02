//! Border-box clip sampling reused across shadow mask rows.

use crate::rasterizer::round_rect::{RoundRect, RowBounds, RowSamples, sample_row};

/// How the border box covers one device pixel.
#[derive(Clone, Copy)]
pub(super) enum Coverage {
    /// Not at all.
    Outside,
    /// Partly, along an arc.
    Partial,
    /// Completely, through the returned exclusive end column.
    Solid(i64),
}

/// Border-box samples for the clip, reused across rows.
pub(super) struct Clip {
    pub(super) element: RoundRect,
    pub(super) samples: RowSamples,
    pub(super) unused: RowSamples,
}

/// Device columns the border box reaches and fills on one row.
#[derive(Clone, Copy)]
pub(super) struct ClipRow {
    pub(super) touched: (i64, i64),
    pub(super) solid: (i64, i64),
}

impl Clip {
    pub(super) fn row(&mut self, row: u32) -> Option<ClipRow> {
        let RowBounds { touched, solid, .. } =
            sample_row(row, self.element, None, &mut self.samples, &mut self.unused);
        if touched.1 <= touched.0 {
            return None;
        }
        let column = |value: f64| {
            // Border-box bounds are i32 coordinates, so rounding them to whole
            // columns stays inside i64.
            #[expect(
                clippy::cast_possible_truncation,
                reason = "border-box columns are integral values inside the i32 range"
            )]
            let column = value as i64;
            column
        };
        let solid_start = column(solid.0.ceil());
        Some(ClipRow {
            touched: (column(touched.0.floor()), column(touched.1.ceil())),
            solid: (solid_start, column(solid.1.floor()).max(solid_start)),
        })
    }
}

impl ClipRow {
    pub(super) fn classify(self, column: i64) -> Coverage {
        if column >= self.solid.0 && column < self.solid.1 {
            Coverage::Solid(self.solid.1)
        } else if column >= self.touched.0 && column < self.touched.1 {
            Coverage::Partial
        } else {
            Coverage::Outside
        }
    }
}

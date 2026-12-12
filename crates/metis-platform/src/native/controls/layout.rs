//! Responsive single-column layout, in physical client pixels.
use super::{Control, Controls, collection::invalid, control::Kind};
use crate::{DisplayScale, Rect, typeface::TextSize};
use std::io;

impl Control {
    pub(super) fn track(&self, unit: i32) -> Option<Rect> {
        if !matches!(self.kind, Kind::Slider(_)) {
            return None;
        }
        let b = self.bounds;
        let margin = (3 * unit).min(b.width / 4);
        let width = (b.width - 2 * margin + 1).min(b.width);
        (width > 1).then(|| Rect::new(b.x + margin, b.y + 6 * unit, width, 4 * unit))
    }
}

impl Controls {
    pub(super) fn scale(&mut self, dpi: u32) -> io::Result<()> {
        let scale = DisplayScale::from_dpi(dpi).map_err(io::Error::other)?;
        let unit = scale.scale_extent(8).map_err(io::Error::other)?;
        // At most 4095 rows of 12 units. A three-unit heading must fit
        // the typeface limit, bounding all layout arithmetic well within i32.
        if f64::from(unit) * 3.0 > TextSize::MAX {
            return Err(invalid("panel DPI exceeds font size limit"));
        }
        if self.unit != unit {
            self.unit = unit;
            self.layout(self.viewport);
        }
        Ok(())
    }

    pub(super) fn layout(&mut self, viewport: Rect) {
        self.viewport = viewport;
        self.capture = None;
        self.full = true;
        let u = self.unit;
        let margin = (3 * u).min(viewport.width / 10);
        let width = (viewport.width - 2 * margin).min(60 * u);
        let x = (viewport.width - width) / 2;
        let mut y = 9 * u;
        for row in &mut self.rows {
            let height = if matches!(row.kind, Kind::Slider(_)) {
                11 * u
            } else {
                7 * u
            };
            row.bounds = Rect::new(x, y, width, height);
            y += height + u;
        }
        let height = y + 2 * u;
        self.max_scroll = (height - viewport.height).max(0);
        self.scroll = self.scroll.min(self.max_scroll);
        let shift = (viewport.height - height).max(0) / 2 - self.scroll;
        self.header = Rect::new(x, shift + u, width, 7 * u);
        for row in &mut self.rows {
            row.bounds.y += shift;
        }
        self.reveal();
        self.hover = self.pointer.and_then(|(x, y)| self.hit(x, y));
    }

    pub(super) fn reveal(&mut self) {
        if let Some(i) = self.focus {
            let rect = self.rows[i].bounds;
            let offset = if rect.y < 0 {
                rect.y
            } else {
                (rect.y + rect.height - self.viewport.height)
                    .max(0)
                    .min(rect.y)
            };
            self.pan(offset);
        }
    }

    pub(super) fn pan(&mut self, dy: i32) {
        let next = (self.scroll + dy).clamp(0, self.max_scroll);
        let shift = self.scroll - next;
        if shift != 0 {
            self.capture = None;
            self.scroll = next;
            self.header.y += shift;
            for row in &mut self.rows {
                row.bounds.y += shift;
            }
            self.hover = self.pointer.and_then(|(x, y)| self.hit(x, y));
            self.full = true;
        }
    }

    pub(super) fn hit(&self, x: i32, y: i32) -> Option<usize> {
        if !self.viewport.contains(x, y) {
            return None;
        }
        // Rows are disjoint and ordered by increasing bottom edge.
        let i = self
            .rows
            .partition_point(|row| row.bounds.y + row.bounds.height <= y);
        self.rows
            .get(i)
            .filter(|row| row.enabled && row.bounds.contains(x, y))
            .map(|_| i)
    }
}

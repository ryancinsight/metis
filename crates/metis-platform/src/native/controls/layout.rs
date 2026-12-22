//! Responsive flow and viewport management, in physical client pixels.
use super::{Control, Controls, collection::invalid, control::Kind};
use crate::{DisplayScale, Rect, typeface::TextSize};
use std::io;

mod place;
mod plan;
pub use plan::Layout;
pub(super) use plan::Plan;

impl Control {
    pub(super) fn track(&self, unit: i32) -> Option<Rect> {
        if !self.visible || !matches!(self.kind, Kind::Slider(_)) {
            return None;
        }
        let b = self.bounds;
        let margin = (3 * unit).min(b.width / 4);
        let width = (b.width - 2 * margin + 1).min(b.width);
        (width > 1).then(|| Rect::new(b.x + margin, b.y + 6 * unit, width, 4 * unit))
    }
}

impl Controls {
    pub(super) fn scaled_unit(base_unit: i32, dpi: u32) -> io::Result<i32> {
        let scale = DisplayScale::from_dpi(dpi).map_err(io::Error::other)?;
        let unit = scale.scale_extent(base_unit).map_err(io::Error::other)?;
        // At most 4095 rows of 12 units. A three-unit heading must fit
        // the typeface limit, bounding all layout arithmetic well within i32.
        if f64::from(unit) * 3.0 > TextSize::MAX {
            return Err(invalid("panel DPI exceeds font size limit"));
        }
        Ok(unit)
    }

    pub(super) fn scale(&mut self, dpi: u32) -> io::Result<()> {
        let unit = Self::scaled_unit(self.theme.metrics.base_unit, dpi)?;
        self.dpi = dpi;
        if self.unit != unit {
            self.unit = unit;
            self.layout(self.viewport);
        }
        Ok(())
    }

    pub(super) fn layout(&mut self, viewport: Rect) {
        self.viewport = viewport;
        self.capture = None;
        self.pressed_option = None;
        self.full = true;
        let u = self.unit;
        let metrics = self.theme.metrics;
        let margin = (metrics.margin_units * u).min(viewport.width / 10);
        let width = (viewport.width - 2 * margin).min(60 * u * self.plan.columns());
        let x = (viewport.width - width) / 2;
        for row in &mut self.rows {
            row.visible = false;
        }
        let y = self.plan.place(
            &mut self.rows,
            x,
            metrics.content_top_units * u,
            width,
            u,
            metrics.button_height_units,
        );
        if let Some(i) = self.focus
            && !self.rows[i].visible
        {
            self.rows[i].dismiss();
            self.focus = None;
            self.semantic = true;
        }
        self.ordered = self.rows.windows(2).all(|pair| {
            pair[0].visible
                && pair[1].visible
                && pair[0].bounds.y + pair[0].bounds.height <= pair[1].bounds.y
        });
        let height = y + metrics.content_bottom_units * u;
        let bottom_inset = metrics.scroll_bottom_inset_units * u;
        self.max_scroll = (height - (viewport.height - bottom_inset)).max(0);
        self.scroll = self.scroll.min(self.max_scroll);
        let shift = if metrics.center_vertically {
            (viewport.height - height).max(0) / 2 - self.scroll
        } else {
            -self.scroll
        };
        self.header = Rect::new(x, shift + u, width, 7 * u);
        for row in &mut self.rows {
            if row.visible {
                row.bounds.y += shift;
            }
        }
        self.reveal();
        self.hover = self.pointer.and_then(|(x, y)| self.hit(x, y));
    }

    pub(super) fn reveal(&mut self) {
        if let Some(i) = self.focus {
            let row = &self.rows[i];
            let metrics = self.theme.metrics;
            let top_inset = metrics.scroll_top_inset_units * self.unit;
            let bottom_inset = metrics.scroll_bottom_inset_units * self.unit;
            let rect = match &row.kind {
                Kind::Choice(c)
                    if row.bounds.height > self.viewport.height - top_inset - bottom_inset =>
                {
                    c.rect(row.bounds, self.unit, c.preview.unwrap_or(c.selected))
                        .unwrap_or(row.bounds)
                }
                _ => row.bounds,
            };
            let offset = if rect.y < top_inset {
                rect.y - top_inset
            } else {
                (rect.y + rect.height + bottom_inset - self.viewport.height)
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
            self.pressed_option = None;
            self.scroll = next;
            self.header.y += shift;
            for row in &mut self.rows {
                if row.visible {
                    row.bounds.y += shift;
                }
            }
            self.hover = self.pointer.and_then(|(x, y)| self.hit(x, y));
            self.full = true;
        }
    }

    pub(super) fn hit(&self, x: i32, y: i32) -> Option<usize> {
        if !self.viewport.contains(x, y) {
            return None;
        }
        if !self.ordered {
            return self
                .rows
                .iter()
                .position(|r| r.visible && r.enabled && r.bounds.contains(x, y));
        }
        // Preserve logarithmic lookup in vertically ordered panels.
        let i = self
            .rows
            .partition_point(|row| row.bounds.y + row.bounds.height <= y);
        self.rows
            .get(i)
            .filter(|row| row.enabled && row.bounds.contains(x, y))
            .map(|_| i)
    }
}

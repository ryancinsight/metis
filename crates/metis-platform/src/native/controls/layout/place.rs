//! Disjoint cell allocation. The trailing gutter is included in each returned bottom.
use super::super::choice::{Choice, Style};
use super::{Control, Kind, Plan};
use crate::Rect;

fn count(n: usize) -> i32 {
    i32::try_from(n).expect("admitted node count")
}

/// Interpolate boundaries, never widths. Only the intermediate product
/// can exceed i32 for a wide framebuffer with thousands of columns.
fn cell(x: i32, width: i32, gap: i32, columns: i32, k: i32) -> (i32, i32) {
    let span = width - (columns - 1) * gap;
    let boundary = |i| {
        i32::try_from(i64::from(span) * i64::from(i) / i64::from(columns)).expect("within span")
    };
    let start = boundary(k);
    (x + k * gap + start, boundary(k + 1) - start)
}

impl Plan {
    pub(super) fn columns(&self) -> i32 {
        match self {
            Self::Item(_) => 1,
            Self::Grid(n, children) => {
                count(*n).max(children.iter().map(Self::columns).max().unwrap_or(1))
            }
            Self::Pages(_, children) => children.iter().map(Self::columns).max().unwrap_or(1),
        }
    }

    pub(super) fn place(
        &self,
        rows: &mut [Control],
        x: i32,
        mut y: i32,
        width: i32,
        unit: i32,
        button_height_units: i32,
    ) -> i32 {
        match self {
            Self::Item(i) => rows[*i].place(x, y, width, unit, button_height_units),
            Self::Pages(i, pages) => {
                let bottom = rows[*i].place(x, y, width, unit, button_height_units);
                let Kind::Choice(strip) = &rows[*i].kind else {
                    unreachable!("tab declaration")
                };
                pages[strip.selected].place(rows, x, bottom, width, unit, button_height_units)
            }
            Self::Grid(n, children) => {
                // c cells each need 22 units plus c-1 gutters.
                let cols = count(*n).min(((width + unit) / (23 * unit)).max(1));
                for band in children.chunks(usize::try_from(cols).expect("positive column count")) {
                    let mut bottom = y;
                    for (k, child) in band.iter().enumerate() {
                        let (left, cell_width) = cell(x, width, unit, cols, count(k));
                        bottom = bottom.max(child.place(
                            rows,
                            left,
                            y,
                            cell_width,
                            unit,
                            button_height_units,
                        ));
                    }
                    y = bottom;
                }
                y
            }
        }
    }
}

impl Control {
    fn place(&mut self, x: i32, y: i32, width: i32, unit: i32, button_height_units: i32) -> i32 {
        let height = match &self.kind {
            Kind::Slider(_) => 11 * unit,
            Kind::Field(_) => 10 * unit,
            Kind::Choice(choice) => choice.height(width, unit),
            Kind::Button => button_height_units * unit,
            Kind::Binary { .. } => 7 * unit,
        };
        self.bounds = Rect::new(x, y, width, height);
        self.visible = true;
        y + height + unit
    }
}

impl Choice {
    fn tab_columns(&self, width: i32, unit: i32) -> i32 {
        count(self.labels.len()).min((width / (14 * unit)).max(1))
    }

    fn height(&self, width: i32, unit: i32) -> i32 {
        let n = count(self.labels.len());
        match self.style {
            Style::Radio => (5 + 5 * n) * unit,
            Style::Dropdown if self.preview.is_some() => (10 + 5 * n) * unit,
            Style::Dropdown => 10 * unit,
            Style::Tabs => {
                let cols = self.tab_columns(width, unit);
                ((n + cols - 1) / cols) * 7 * unit
            }
        }
    }

    pub(in super::super) fn rect(&self, bounds: Rect, unit: i32, index: usize) -> Option<Rect> {
        if index >= self.labels.len() || !self.exposed() {
            return None;
        }
        let i = count(index);
        Some(match self.style {
            Style::Tabs => {
                let cols = self.tab_columns(bounds.width, unit);
                let (x, cell_width) = cell(bounds.x, bounds.width, 0, cols, i % cols);
                Rect::new(x, bounds.y + (i / cols) * 7 * unit, cell_width, 7 * unit)
            }
            Style::Radio | Style::Dropdown => {
                let header = if self.style == Style::Radio { 5 } else { 10 };
                Rect::new(
                    bounds.x,
                    bounds.y + (header + 5 * i) * unit,
                    bounds.width,
                    5 * unit,
                )
            }
        })
    }

    pub(in super::super) fn hit(&self, bounds: Rect, unit: i32, x: i32, y: i32) -> Option<usize> {
        if !self.exposed() || !bounds.contains(x, y) {
            return None;
        }
        let index = match self.style {
            Style::Tabs => {
                let cols = self.tab_columns(bounds.width, unit);
                // Invert floor(k*width/cols) with the last integer in this pixel.
                let col =
                    ((i64::from(x - bounds.x) + 1) * i64::from(cols) - 1) / i64::from(bounds.width);
                (y - bounds.y) / (7 * unit) * cols + i32::try_from(col).expect("bounded column")
            }
            Style::Radio => (y - bounds.y) / (5 * unit) - 1,
            Style::Dropdown => (y - bounds.y) / (5 * unit) - 2,
        };
        usize::try_from(index)
            .ok()
            .filter(|&k| k < self.labels.len())
    }
}

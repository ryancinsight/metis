//! Ordered, discrete line geometry shared by drawing and collision queries.

use crate::framebuffer::Rect;

/// The ordered pixels of one Bresenham line segment.
///
/// Endpoint order is significant because midpoint ties round toward the
/// segment's second endpoint. Queries use the same discrete path as drawing;
/// they never clip again to the query rectangle and therefore preserve the
/// established raster phase.
///
/// # Examples
///
/// ```
/// use metis_platform::{RasterLine, Rect};
///
/// let line = RasterLine::new((0, 0), (4, 2));
/// assert!(line.intersects(Rect::new(1, 1, 1, 1)));
/// assert!(!line.intersects(Rect::new(1, 0, 1, 1)));
/// assert_eq!(line.endpoints(), ((0, 0), (4, 2)));
/// let clipped = RasterLine::clipped((-2, 5), (4, 5), Rect::new(0, 5, 3, 1));
/// assert_eq!(clipped.map(RasterLine::endpoints), Some(((0, 5), (2, 5))));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RasterLine {
    start: (i32, i32),
    end: (i32, i32),
    visible: ((i32, i32), (i32, i32)),
}

impl RasterLine {
    /// Constructs the complete discrete path between two endpoints.
    #[must_use]
    pub const fn new(start: (i32, i32), end: (i32, i32)) -> Self {
        Self {
            start,
            end,
            visible: (start, end),
        }
    }

    /// Constructs the discrete path after clipping once to `frame_bounds`.
    ///
    /// The returned path is the one [`super::draw_line`] paints when the frame
    /// has these bounds. Empty bounds or a segment outside the bounds return
    /// `None`.
    #[must_use]
    pub fn clipped(start: (i32, i32), end: (i32, i32), frame_bounds: Rect) -> Option<Self> {
        let mut line = Self::new(start, end);
        if frame_bounds.contains(start.0, start.1) && frame_bounds.contains(end.0, end.1) {
            return Some(line);
        }
        let (first, last) = line.indices(frame_bounds)?;
        let point = |i| {
            let (x, y) = line.point_at(i);
            Some((i32::try_from(x).ok()?, i32::try_from(y).ok()?))
        };
        line.visible = (point(first)?, point(last)?);
        Some(line)
    }

    /// Tests whether any visible pixel falls in the half-open rectangle.
    #[must_use]
    pub fn intersects(self, rect: Rect) -> bool {
        self.indices(rect).is_some()
    }

    /// Returns the first and last visible pixels, in traversal order.
    #[must_use]
    pub const fn endpoints(self) -> ((i32, i32), (i32, i32)) {
        self.visible
    }

    /// Returns the ordered endpoints before clipping, defining the slope
    /// and midpoint ties of every visible pixel. A clipped path cannot
    /// generally be reconstructed by joining its visible endpoints.
    #[must_use]
    pub const fn source_endpoints(self) -> ((i32, i32), (i32, i32)) {
        (self.start, self.end)
    }

    pub(super) fn for_each_pixel(self, mut visit: impl FnMut(i32, i32)) {
        let (first, last) = self.visible;
        let (mut x, mut y) = (i64::from(first.0), i64::from(first.1));
        let (x1, y1) = (i64::from(last.0), i64::from(last.1));
        let dx = i64::from(self.start.0.abs_diff(self.end.0));
        let dy = -i64::from(self.start.1.abs_diff(self.end.1));
        let step_x = if x < x1 { 1 } else { -1 };
        let step_y = if y < y1 { 1 } else { -1 };
        // At the first visible point exactly nx horizontal and ny vertical
        // updates have already occurred. Each contributes dy or dx. The
        // products need up to 64 unsigned bits, but their signed sum differs
        // from zero by at most half the major delta (nearest minor rounding).
        let nx = i128::from(self.start.0.abs_diff(first.0));
        let ny = i128::from(self.start.1.abs_diff(first.1));
        let residual = nx * i128::from(dy) + ny * i128::from(dx);
        let mut error = dx + dy + i64::try_from(residual).expect("bounded Bresenham residual");
        loop {
            visit(
                i32::try_from(x).expect("invariant: a raster coordinate remains in i32"),
                i32::try_from(y).expect("invariant: a raster coordinate remains in i32"),
            );
            if x == x1 && y == y1 {
                break;
            }
            let doubled = error * 2;
            if doubled >= dy {
                error += dy;
                x += step_x;
            }
            if doubled <= dx {
                error += dx;
                y += step_y;
            }
        }
    }

    /// Reflect decreasing coordinates. Then both coordinates are
    /// nondecreasing, so entry is the first point beyond both lower bounds
    /// and exit is the first beyond either upper bound. Searches are
    /// confined to the visible path and need at most 33 comparisons each.
    fn indices(self, rect: Rect) -> Option<(i64, i64)> {
        if rect.width <= 0 || rect.height <= 0 {
            return None;
        }
        let axis = |start: i32, end: i32, low: i32, width: i32| {
            let lo = i64::from(low);
            let hi = lo + i64::from(width) - 1;
            if start <= end {
                (1, lo, hi)
            } else {
                (-1, -hi, -lo)
            }
        };
        let (sx, left, right) = axis(self.start.0, self.end.0, rect.x, rect.width);
        let (sy, top, bottom) = axis(self.start.1, self.end.1, rect.y, rect.height);
        let index =
            |p: (i32, i32)| i64::from(self.start.0.abs_diff(p.0).max(self.start.1.abs_diff(p.1)));
        let begin = index(self.visible.0);
        let after = index(self.visible.1) + 1;
        let first = lower_bound(begin, after, |i| {
            let (x, y) = self.point_at(i);
            sx * x >= left && sy * y >= top
        });
        let exit = lower_bound(first, after, |i| {
            let (x, y) = self.point_at(i);
            sx * x > right || sy * y > bottom
        });
        (first < exit).then_some((first, exit - 1))
    }

    fn point_at(self, index: i64) -> (i64, i64) {
        let (x0, y0) = (i64::from(self.start.0), i64::from(self.start.1));
        let (x1, y1) = (i64::from(self.end.0), i64::from(self.end.1));
        let dx = (x1 - x0).abs();
        let dy = (y1 - y0).abs();
        let step_x = if x0 < x1 { 1 } else { -1 };
        let step_y = if y0 < y1 { 1 } else { -1 };
        if dx >= dy {
            (
                x0 + step_x * index,
                y0 + step_y * rounded_minor(index, dy, dx),
            )
        } else {
            (
                x0 + step_x * rounded_minor(index, dx, dy),
                y0 + step_y * index,
            )
        }
    }
}

fn rounded_minor(index: i64, minor: i64, major: i64) -> i64 {
    if major == 0 {
        return 0;
    }
    let numerator = i128::from(2 * index) * i128::from(minor) + i128::from(major);
    i64::try_from(numerator / i128::from(2 * major))
        .expect("invariant: minor progress does not exceed an i32 endpoint delta")
}

fn lower_bound(mut low: i64, mut high: i64, predicate: impl Fn(i64) -> bool) -> i64 {
    while low < high {
        let middle = low + (high - low) / 2;
        if predicate(middle) {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    low
}

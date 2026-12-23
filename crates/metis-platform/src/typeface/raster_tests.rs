//! Exact-area laws for the coverage rasterizer.

use super::*;

fn point(x: f64, y: f64) -> Point {
    Point { x, y }
}

fn polygon(outline: &mut Outline, points: &[Point]) {
    for (index, from) in points.iter().enumerate() {
        outline.line(*from, points[(index + 1) % points.len()]);
    }
}

fn coverage(outline: &Outline) -> (PixelBounds, Vec<f64>) {
    let bounds = outline.bounds().expect("an outline with area");
    let mut canvas = Canvas::default();
    outline.rasterize(bounds, &mut canvas);
    (bounds, canvas.coverage)
}

/// Shoelace area of a closed polygon.
fn shoelace(points: &[Point]) -> f64 {
    let twice: f64 = (0..points.len())
        .map(|index| {
            let (a, b) = (points[index], points[(index + 1) % points.len()]);
            a.x * b.y - b.x * a.y
        })
        .sum();
    twice.abs() / 2.0
}

/// Deterministic coordinates in `[0, span)`.
struct Sequence(u64);

impl Sequence {
    fn next(&mut self, span: f64) -> f64 {
        // Knuth's MMIX linear congruential constants.
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let unit =
            f64::from(u32::try_from(self.0 >> 40).expect("24 bits")) / f64::from(1_u32 << 24);
        unit * span
    }
}

#[test]
fn an_axis_aligned_square_covers_exactly_its_overlap_with_each_pixel() {
    let mut outline = Outline::default();
    let square = [
        point(1.25, 1.5),
        point(3.75, 1.5),
        point(3.75, 4.0),
        point(1.25, 4.0),
    ];
    polygon(&mut outline, &square);
    let (bounds, values) = coverage(&outline);
    assert_eq!(
        bounds,
        PixelBounds {
            left: 1,
            top: 1,
            right: 4,
            bottom: 4
        }
    );
    let width = bounds.width();
    // Columns 1..4 cover 0.75, 1, 0.75 horizontally; rows cover 0.5, 1, 1.
    let horizontal = [0.75, 1.0, 0.75];
    let vertical = [0.5, 1.0, 1.0];
    for (row, fraction_y) in vertical.iter().enumerate() {
        for (column, fraction_x) in horizontal.iter().enumerate() {
            let value = values[row * width + column];
            assert!(
                (value - fraction_x * fraction_y).abs() < 1e-12,
                "({column}, {row}) {value}"
            );
        }
    }
}

#[test]
fn vertical_deposits_keep_the_signed_overlap_and_column_split() {
    use tracing::info_span;
    let _trace = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    // Two visible columns and a spare. In the middle of the first column
    // include the adjacent binary64 values to reject any rounding bias.
    let half = 0.5_f64;
    for (x, split) in [
        (-0.25, [1., 0., 0.]),
        (0., [1., 0., 0.]),
        (
            half.next_down(),
            [1. - half.next_down(), half.next_down(), 0.],
        ),
        (half, [half, half, 0.]),
        (half.next_up(), [1. - half.next_up(), half.next_up(), 0.]),
        (1.25, [0., 0.75, 0.25]),
        (2., [0., 0., 0.]),
    ] {
        for (top, bottom, heights) in [
            (-0.75, 3.25, [1., 1., 1.]),
            (0.25, 2.75, [0.75, 1., 0.75]),
            (1., 1.5, [0., 0.5, 0.]),
            (0., 3., [1., 1., 1.]),
            (-0.5, 0., [0.; 3]),
            (3., 3.5, [0.; 3]),
        ] {
            for reverse in [false, true] {
                let _case = info_span!("vertical", x, top, bottom, reverse).entered();
                let (mut actual, from, to) = info_span!("arrange").in_scope(|| {
                    let (a, b) = if reverse {
                        (bottom, top)
                    } else {
                        (top, bottom)
                    };
                    ([0.; 9], point(x, a), point(x, b))
                });
                info_span!("act").in_scope(|| {
                    accumulate(&mut actual, &mut Vec::new(), 3, (2, 3), from, to);
                });
                info_span!("assert").in_scope(|| {
                    for (row, height) in actual.chunks_exact(3).zip(heights) {
                        for (&value, share) in row.iter().zip(split) {
                            let signed = if reverse { -height } else { height };
                            // Accumulation starts at +0, even for a negative
                            // edge with no contribution to this cell.
                            let expected = 0.0 + signed * share;
                            assert_eq!(
                                value.to_bits(),
                                expected.to_bits(),
                                "{value} vs {expected}"
                            );
                        }
                    }
                });
            }
        }
    }
}

#[test]
fn coverage_sums_to_the_polygon_area_for_either_winding() {
    let mut sequence = Sequence(7);
    for _ in 0..200 {
        let points: Vec<Point> = (0..3)
            .map(|_| point(sequence.next(19.0) + 0.5, sequence.next(13.0) + 0.5))
            .collect();
        let area = shoelace(&points);
        if area < 1e-6 {
            continue;
        }
        for winding in [points.clone(), points.iter().rev().copied().collect()] {
            let mut outline = Outline::default();
            polygon(&mut outline, &winding);
            let (_, values) = coverage(&outline);
            let total: f64 = values.iter().sum();
            // Each pixel's coverage is an exact area, so only rounding in the
            // accumulation separates the total from the shoelace area.
            assert!((total - area).abs() < 1e-9, "{total} against {area}");
            assert!(values.iter().all(|value| (0.0..=1.0).contains(value)));
        }
    }
}

#[test]
fn a_counter_wound_hole_leaves_its_interior_uncovered() {
    let mut outline = Outline::default();
    polygon(
        &mut outline,
        &[
            point(0.0, 0.0),
            point(8.0, 0.0),
            point(8.0, 8.0),
            point(0.0, 8.0),
        ],
    );
    polygon(
        &mut outline,
        &[
            point(2.0, 2.0),
            point(2.0, 6.0),
            point(6.0, 6.0),
            point(6.0, 2.0),
        ],
    );
    let (bounds, values) = coverage(&outline);
    let width = bounds.width();
    for row in 0..8 {
        for column in 0..8 {
            let inside_hole = (2..6).contains(&row) && (2..6).contains(&column);
            let expected = if inside_hole { 0.0 } else { 1.0 };
            let value = values[row * width + column];
            assert!(
                (value - expected).abs() < 1e-12,
                "({column}, {row}) {value}"
            );
        }
    }
    let total: f64 = values.iter().sum();
    assert!((total - 48.0).abs() < 1e-12);
}

#[test]
fn flattened_quadratics_stay_within_the_tolerance_of_the_curve() {
    let mut sequence = Sequence(11);
    for _ in 0..100 {
        let [from, control, to] =
            [0, 1, 2].map(|_| point(sequence.next(200.0), sequence.next(200.0)));
        let mut outline = Outline::default();
        outline.quadratic(from, control, to);
        let curve = |t: f64| {
            let u = 1.0 - t;
            point(
                u * u * from.x + 2.0 * u * t * control.x + t * t * to.x,
                u * u * from.y + 2.0 * u * t * control.y + t * t * to.y,
            )
        };
        // Sample the curve densely; every sample must lie within the
        // tolerance of some chord.
        for sample in 0..=400 {
            let at = curve(f64::from(sample) / 400.0);
            let nearest = outline
                .lines
                .iter()
                .map(|(a, b)| distance_to_segment(at, *a, *b))
                .fold(f64::INFINITY, f64::min);
            assert!(nearest <= FLATTENING_TOLERANCE + 1e-9, "{nearest}");
        }
    }
}

fn distance_to_segment(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let length = dx * dx + dy * dy;
    let t = if length == 0.0 {
        0.0
    } else {
        (((p.x - a.x) * dx + (p.y - a.y) * dy) / length).clamp(0.0, 1.0)
    };
    (p.x - (a.x + t * dx)).hypot(p.y - (a.y + t * dy))
}

#[test]
fn outlines_beyond_the_segment_bound_are_reported() {
    let mut outline = Outline::default();
    for index in 0..=MAX_OUTLINE_LINES {
        let y = f64::from(u32::try_from(index).expect("small"));
        outline.line(point(0.0, y), point(1.0, y + 1.0));
    }
    assert!(outline.exceeded());
    assert_eq!(outline.lines.len(), MAX_OUTLINE_LINES);
    // Once rejected, a curve is not walked: it adds nothing.
    outline.quadratic(
        point(0.0, 0.0),
        point(5_000.0, 90_000.0),
        point(9_000.0, 0.0),
    );
    assert_eq!(outline.lines.len(), MAX_OUTLINE_LINES);
    outline.clear();
    assert!(!outline.exceeded() && outline.lines.is_empty());
}

#[test]
fn outlines_beyond_the_cell_bound_have_no_raster_bounds() {
    let mut outline = Outline::default();
    polygon(
        &mut outline,
        &[
            point(0.0, 0.0),
            point(1_000.0, 0.0),
            point(1_000.0, 1_000.0),
        ],
    );
    assert!(outline.bounds().is_some(), "a million cells fit");
    outline.clear();
    // 2049 x 2049 pixels exceed the four-million-cell bound.
    polygon(
        &mut outline,
        &[
            point(0.0, 0.0),
            point(2_049.0, 0.0),
            point(2_049.0, 2_049.0),
        ],
    );
    assert!(outline.bounds().is_none());
}

impl Outline {
    /// The most bytes [`Self::trim`] leaves retained: each buffer at its limit.
    pub(in crate::typeface) const fn retained_bound() -> usize {
        RETAINED_OUTLINE_ENTRIES
            * (size_of::<(Point, Point)>() + size_of::<u8>() + size_of::<(i32, i32)>())
    }

    /// Bytes of buffer capacity retained.
    pub(in crate::typeface) fn retained_bytes(&self) -> usize {
        self.lines.capacity() * size_of::<(Point, Point)>()
            + self.flags.capacity()
            + self.coordinates.capacity() * size_of::<(i32, i32)>()
    }
}

impl Canvas {
    /// The most bytes [`Self::trim`] leaves retained: each buffer at its limit.
    pub(in crate::typeface) const fn retained_bound() -> usize {
        (ACCUMULATION_CELLS + RETAINED_CELLS + RETAINED_OUTLINE_ENTRIES) * size_of::<f64>()
            + RETAINED_OUTLINE_ENTRIES * size_of::<sweep::Event>()
    }

    /// Bytes of buffer capacity retained.
    pub(in crate::typeface) fn retained_bytes(&self) -> usize {
        (self.accumulation.capacity() + self.coverage.capacity() + self.crossings.capacity())
            * size_of::<f64>()
            + self.windings.capacity() * size_of::<sweep::Event>()
    }
}

#[test]
fn flat_quadratic_keeps_its_constant_coordinate_exact() {
    use tracing::info_span;
    let _trace = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    // One horizontal segment of 乭. Transpose and reverse it, and include
    // both binary64 neighbours of the integral lower edge.
    for edge in [58.0_f64.next_down(), 58.0, 58.0_f64.next_up(), -58.0] {
        for vertical in [false, true] {
            let [a, b, c] = info_span!("arrange", edge, vertical).in_scope(|| {
                [613.5, 576., 510.].map(|x| {
                    if vertical {
                        point(edge, x)
                    } else {
                        point(x, edge)
                    }
                })
            });
            let mut outline = Outline::default();
            info_span!("act").in_scope(|| {
                outline.quadratic(a, b, c);
                outline.quadratic(c, b, a);
            });
            info_span!("assert").in_scope(|| {
                assert_eq!(outline.lines.first().expect("nonempty").0, a);
                assert!(outline.lines.iter().any(|&(_, p)| p == c));
                assert_eq!(outline.lines.last().expect("closed").1, a);
                for (_, p) in outline.lines {
                    let fixed = if vertical { p.x } else { p.y };
                    assert_eq!(fixed.to_bits(), edge.to_bits(), "{fixed} vs {edge}");
                }
            });
        }
    }
}

#[test]
fn sweep_matches_full_scan_at_shared_and_adjacent_endpoints() {
    use tracing::info_span;
    let _trace = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    let (lines, rows) = info_span!("arrange").in_scope(|| {
        let endpoints: [f64; 6] = [-2., -0.5, 0., 0.5, 0.5_f64.next_up(), 2.];
        let lines = endpoints
            .into_iter()
            .flat_map(|from| {
                endpoints
                    .into_iter()
                    .map(move |to| (point(1., from), point(4., to)))
            })
            .collect::<Vec<_>>();
        let mut rows = endpoints
            .into_iter()
            .flat_map(|y| [y.next_down(), y, y.next_up()])
            .collect::<Vec<_>>();
        rows.sort_by(f64::total_cmp);
        (lines, rows)
    });
    for rotation in 0..lines.len() {
        let mut edges = lines.clone();
        edges.rotate_left(rotation);
        let mut scratch = Vec::new();
        let mut sweep = sweep::Sweep::new(&edges, &mut scratch);
        for &y in &rows {
            let found = info_span!("act", rotation, y)
                .in_scope(|| sweep.crossings(y, 0.25).collect::<Vec<_>>());
            info_span!("assert").in_scope(|| {
                // Full scan from the original winding implementation.
                let mut expected = Vec::new();
                for &(a, b) in &edges {
                    let (lo, hi, sign) = if a.y < b.y { (a, b, 1) } else { (b, a, -1) };
                    if lo.y <= y && y < hi.y {
                        let x = (y - lo.y) / (hi.y - lo.y) * (hi.x - lo.x) + lo.x;
                        expected.push((x - 0.25, sign));
                    }
                }
                expected.sort_by(|a, b| a.0.total_cmp(&b.0));
                let bits = |(x, d): &(f64, i32)| (x.to_bits(), *d);
                assert!(
                    found.iter().map(bits).eq(expected.iter().map(bits)),
                    "sample {y}"
                );
            });
        }
    }
}

#[test]
fn coincident_crossings_keep_contour_order_at_alpha_tie() {
    use tracing::info_span;
    let _trace = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    let outline = info_span!("arrange").in_scope(|| {
        let mut outline = Outline::default();
        // Both rectangles intersect all sample rows. On x=0.4 the
        // first contour exits before the second enters. A start-y
        // sort alone would reverse those events, changing rounding.
        for (left, right, top) in [(0.2, 0.4, 1. / 256.), (0.4, 0.7, 0.)] {
            outline.begin_component();
            polygon(
                &mut outline,
                &[
                    point(left, top),
                    point(left, 1.),
                    point(right, 1.),
                    point(right, top),
                ],
            );
        }
        outline
    });
    let (_, pixels) = info_span!("act").in_scope(|| coverage(&outline));
    info_span!("assert").in_scope(|| {
        // Contour-order contributions sum to exactly half a pixel.
        assert_eq!(crate::Color::WHITE.with_coverage(pixels[0]).a, 128);
        assert_eq!(pixels[0].to_bits(), 0.5_f64.to_bits());
    });
}

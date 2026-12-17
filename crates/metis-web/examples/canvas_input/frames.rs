//! Borrowed raster fixtures for pixel and spacing admission.

use crate::canvas::{CanvasFrame, ColumnSpacing, DisplaySpacing, RowSpacing};
use std::io;

pub(super) struct Frame<'a> {
    width: u32,
    height: u32,
    pixels: &'a [u8],
    spacing: Option<DisplaySpacing>,
}

impl<'a> Frame<'a> {
    pub(super) const fn new(width: u32, height: u32, pixels: &'a [u8]) -> Self {
        Self {
            width,
            height,
            pixels,
            spacing: None,
        }
    }
}

impl CanvasFrame for Frame<'_> {
    fn width(&self) -> u32 {
        self.width
    }

    fn height(&self) -> u32 {
        self.height
    }

    fn rgba(&self) -> &[u8] {
        self.pixels
    }

    fn display_spacing(&self) -> Option<DisplaySpacing> {
        self.spacing
    }
}

const MAXIMUM_EQUAL: [u8; 16] = [
    21, 23, 25, 255, 31, 33, 35, 255, 41, 43, 45, 255, 51, 53, 55, 255,
];
const MINIMUM_EQUAL: [u8; 16] = [
    65, 63, 61, 255, 75, 73, 71, 255, 85, 83, 81, 255, 95, 93, 91, 255,
];
const COMPENSATED: [u8; 8] = [19, 29, 39, 255, 49, 59, 69, 255];
const REJECTED: [u8; 4] = [251, 253, 255, 255];

pub(super) fn aspect_frame(case: &str) -> io::Result<Frame<'static>> {
    let minimum = f64::from_bits(1);
    let (width, height, pixels, row, column): (_, _, &[u8], _, _) = match case {
        "maximum-equal" => (2, 2, &MAXIMUM_EQUAL, f64::MAX, f64::MAX),
        "minimum-equal" => (2, 2, &MINIMUM_EQUAL, minimum, minimum),
        "dimension-compensated" => (2, 1, &COMPENSATED, 2.0, minimum),
        "zero-width" => (0, 1, &[], 1.0, 1.0),
        "unrepresentable-aspect" => (1, 1, &REJECTED, minimum, f64::MAX),
        _ => return Err(io::Error::other("unknown fixture presentation case")),
    };
    let mut frame = Frame::new(width, height, pixels);
    frame.spacing = Some(DisplaySpacing::new(
        RowSpacing::try_millimetres(row)?,
        ColumnSpacing::try_millimetres(column)?,
    ));
    Ok(frame)
}

pub(super) fn iris_heatmap_frame<'a>(
    case: &str,
    pixels: &'a mut [u8; 16],
) -> io::Result<Frame<'a>> {
    use iris::{
        color::map::Viridis,
        plot::{Heatmap, PlotAxis, PlotRange, PlotViewport},
        view::ScalarFieldView,
    };

    // Asymmetric nonuniform scientific field. The independent browser oracle
    // checks both the corrected palette and the top-down frame convention.
    let values = [0.0, 0.25, 0.5, 0.75, 1.0, f64::NAN];
    let invalid = || io::Error::new(io::ErrorKind::InvalidInput, "invalid Iris heatmap fixture");
    let x = PlotAxis::new(&[1.0, 3.0, 9.0]).ok_or_else(invalid)?;
    let y = PlotAxis::new(&[1.0, 3.0]).ok_or_else(invalid)?;
    let field = ScalarFieldView::new(&values, [2, 3]).map_err(io::Error::other)?;
    let heatmap = Heatmap::new(x, y, field, PlotRange::unit()).ok_or_else(invalid)?;
    let view = match case {
        "iris-heatmap" => PlotViewport::identity(),
        "iris-heatmap-zoom" => PlotViewport::identity()
            .zoomed_at([0.0; 2], 2.0)
            .ok_or_else(invalid)?,
        _ => return Err(invalid()),
    };
    heatmap
        .render_rgba8(Viridis, view, [2, 2], pixels, &mut [None; 2])
        .ok_or_else(invalid)?;
    Ok(Frame::new(2, 2, pixels))
}

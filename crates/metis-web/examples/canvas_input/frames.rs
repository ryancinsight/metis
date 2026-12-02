//! Borrowed raster fixtures for pixel and spacing admission.

use crate::canvas::{CanvasFrame, DisplaySpacing};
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
    frame.spacing = Some(DisplaySpacing::try_new(row, column)?);
    Ok(frame)
}

//! Shared synthetic Iris source for software and browser replay.
use iris::{
    plot::{Heatmap, PlotAxis, PlotRange},
    view::ScalarFieldView,
};
use std::io;

const X: [f64; 3] = [1.0, 3.0, 9.0];
const Y: [f64; 2] = [1.0, 3.0];
const VALUES: [f64; 6] = [0.0, 0.25, 0.5, 0.75, 1.0, f64::NAN];

pub(super) fn fixture() -> io::Result<Heatmap<'static>> {
    let invalid = || io::Error::other("invalid scientific heatmap");
    Heatmap::new(
        PlotAxis::new(&X).ok_or_else(invalid)?,
        PlotAxis::new(&Y).ok_or_else(invalid)?,
        ScalarFieldView::new(&VALUES, [2, 3]).map_err(io::Error::other)?,
        PlotRange::unit(),
    )
    .ok_or_else(invalid)
}

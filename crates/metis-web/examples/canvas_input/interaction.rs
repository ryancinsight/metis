//! Consumer-owned heatmap interaction for the existing canvas fixture.

use crate::canvas::{CanvasEvent, CanvasKeyboardPhase, CanvasPointerPhase, CanvasWheelUnit};
use crate::frames::Frame;
use iris::{
    color::map::Viridis,
    plot::{Heatmap, HeatmapSample, PlotAxis, PlotRange, PlotViewport},
    view::ScalarFieldView,
};
use std::io;

const WIDTH: u32 = 100;
const HEIGHT: u32 = 80;
const PIXELS: usize = 8_000;
const X: [f64; 3] = [1.0, 3.0, 9.0];
const Y: [f64; 2] = [1.0, 3.0];
const VALUES: [f64; 6] = [0.0, 0.25, 0.5, 0.75, 1.0, f64::NAN];

#[derive(Clone, Copy)]
struct Drag {
    id: i32,
    point: [f64; 2],
    extent: [f64; 2],
}

pub(super) struct InteractiveHeatmap {
    field: Heatmap<'static>,
    view: PlotViewport,
    drag: Option<Drag>,
    cursor: Option<[f64; 2]>,
    pixels: Vec<u8>,
    columns: [Option<usize>; 100],
}

impl InteractiveHeatmap {
    pub(super) fn new() -> io::Result<Self> {
        let invalid = || io::Error::other("invalid scientific heatmap");
        let field = Heatmap::new(
            PlotAxis::new(&X).ok_or_else(invalid)?,
            PlotAxis::new(&Y).ok_or_else(invalid)?,
            ScalarFieldView::new(&VALUES, [2, 3]).map_err(io::Error::other)?,
            PlotRange::unit(),
        )
        .ok_or_else(invalid)?;
        let mut state = Self {
            field,
            view: PlotViewport::identity(),
            drag: None,
            cursor: None,
            pixels: vec![0; PIXELS * 4],
            columns: [None; 100],
        };
        state.render()?;
        Ok(state)
    }

    pub(super) fn frame(&self) -> Frame<'_> {
        Frame::new(WIDTH, HEIGHT, &self.pixels)
    }

    pub(super) fn cancel(&mut self) {
        self.drag = None;
        self.cursor = None;
    }

    // Consume the bounded host batch, rendering at most once for a changed
    // view. Hover-only and release events do not upload a new raster.
    pub(super) fn apply(&mut self, events: &[CanvasEvent]) -> io::Result<bool> {
        let previous = self.view;
        for event in events {
            match event {
                CanvasEvent::Pointer(event) => {
                    let extent = [event.content_width(), event.content_height()];
                    let point = plot_point([event.x(), event.y()], extent);
                    match event.phase() {
                        CanvasPointerPhase::Down => {
                            if self.drag.is_none() && event.is_primary() && event.button() == 0 {
                                self.drag = point.map(|point| Drag {
                                    id: event.pointer_id(),
                                    point,
                                    extent,
                                });
                            }
                        }
                        CanvasPointerPhase::Move => {
                            if let Some(drag) = self.drag
                                && drag.id == event.pointer_id()
                            {
                                if let Some(point) = point {
                                    if drag.extent.map(f64::to_bits) == extent.map(f64::to_bits)
                                        && let Some(next) = self.view.panned([
                                            point[0] - drag.point[0],
                                            point[1] - drag.point[1],
                                        ])
                                    {
                                        self.view = next;
                                    }
                                    self.drag = Some(Drag {
                                        id: drag.id,
                                        point,
                                        extent,
                                    });
                                } else {
                                    self.drag = None;
                                }
                            }
                        }
                        CanvasPointerPhase::Up | CanvasPointerPhase::Cancel => {
                            if self.drag.is_some_and(|drag| drag.id == event.pointer_id()) {
                                self.drag = None;
                            }
                        }
                    }
                    self.cursor = if event.phase() == CanvasPointerPhase::Cancel {
                        None
                    } else {
                        point
                    };
                }
                CanvasEvent::Wheel(event) => {
                    let extent = [event.content_width(), event.content_height()];
                    let point = plot_point([event.x(), event.y()], extent);
                    let scale = match event.unit() {
                        CanvasWheelUnit::Pixel => 1.0,
                        CanvasWheelUnit::Line => 16.0,
                        CanvasWheelUnit::Page => extent[1],
                        _ => continue,
                    };
                    let delta = event.delta_y() * scale;
                    if delta.is_finite()
                        && let Some(anchor) = point
                        && let Some(next) = zoom(self.view, anchor, delta)
                    {
                        self.view = next;
                        self.cursor = point;
                    }
                }
                CanvasEvent::Keyboard(event) => {
                    if event.phase() == CanvasKeyboardPhase::Down && event.key() == "Home" {
                        self.view = PlotViewport::identity();
                        self.cancel();
                    }
                }
            }
        }
        let changed = self.view != previous;
        if changed {
            self.render()?;
        }
        Ok(changed)
    }

    pub(super) fn status(&self) -> String {
        let sample = self
            .cursor
            .and_then(|point| self.field.sample(self.view, point));
        let location = match sample {
            Some(HeatmapSample {
                row,
                column,
                value: Some(value),
            }) => {
                format!("{row},{column},{value:.6}")
            }
            Some(HeatmapSample {
                row,
                column,
                value: None,
            }) => {
                format!("{row},{column},missing")
            }
            None => String::from("outside"),
        };
        format!("iris:zoom={:.6};cell={location}", self.view.zoom())
    }

    fn render(&mut self) -> io::Result<()> {
        self.field
            .render_rgba8(
                Viridis,
                self.view,
                [WIDTH, HEIGHT],
                &mut self.pixels,
                &mut self.columns,
            )
            .ok_or_else(|| io::Error::other("invalid heatmap frame target"))
    }
}

fn plot_point([x, y]: [f64; 2], [width, height]: [f64; 2]) -> Option<[f64; 2]> {
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        return None;
    }
    let point = [x / width, 1.0 - y / height];
    point.iter().all(|value| value.is_finite()).then_some(point)
}

fn zoom(view: PlotViewport, anchor: [f64; 2], delta: f64) -> Option<PlotViewport> {
    if !delta.is_finite() {
        return None;
    }
    let logarithm = (view.zoom().ln() - delta * 0.002)
        .clamp(PlotViewport::MIN_ZOOM.ln(), PlotViewport::MAX_ZOOM.ln());
    view.zoomed_at(anchor, logarithm.exp())
}

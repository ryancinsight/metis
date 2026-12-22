//! Native device hosting for renderers used by Metis viewports.
//!
//! An app shares one slot among its views. A frame is presentable only after
//! drawing succeeds. On error discard this renderer, remember the cause and
//! let the caller redraw the same scene on its software backend. Deliberate
//! retry is separate from drawing so a broken device cannot stall every frame.
#![deny(missing_docs)]
#![forbid(unsafe_code)]

mod viewport;

pub use hephaestus_wgpu::{WgpuDevice, wgpu};
pub use viewport::ViewportGpu;

//! A single main-thread `AppKit`, X11 or Wayland window and software swap chain.

mod accessibility;
mod config;
mod input;
mod pixels;
mod surface;
#[cfg(test)]
mod tests;

pub use config::{
    MAX_FRAME_DIMENSION, MAX_FRAME_PIXELS, MAX_TITLE_UNITS, MAX_WAIT_MILLISECONDS, WindowConfig,
};
pub use surface::NativeSurface;

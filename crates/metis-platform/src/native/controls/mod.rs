//! Retained, keyboard-accessible controls for native and offscreen applications.
//!
//! Build a [`Panel`] from [`Control`] values in focus order. A single callback
//! receives ordered changes and may update dependent controls synchronously.

mod accessibility;
mod choice;
mod collection;
mod control;
mod editor;
mod input;
mod layout;
mod paint;
mod panel;
mod slider;
mod theme;

pub use collection::Controls;
pub use control::{Change, Control, Value};
pub use editor::last_grapheme_start;
pub use layout::Layout;
pub use panel::Panel;
pub use slider::Slider;
pub use theme::{ControlMetrics, ControlPalette, ControlTheme};

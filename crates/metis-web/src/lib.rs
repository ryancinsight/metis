//! HTML5/CSS browser host for Metis WASM applications.
#![deny(missing_docs)]
#![deny(unsafe_code)]
#![doc = include_str!("../README.md")]

pub mod theme;

#[cfg(target_arch = "wasm32")]
pub mod list;

#[cfg(any(target_arch = "wasm32", test))]
mod http;

mod canvas;

pub use canvas::{
    CANVAS_EVENT_CAPACITY, CanvasEvent, CanvasEventError, CanvasEventTrust, CanvasFrame,
    CanvasKeyboardEvent, CanvasKeyboardPhase, CanvasModifiers, CanvasPointerEvent,
    CanvasPointerPhase, CanvasPointerType, CanvasWheelEvent, CanvasWheelUnit, DisplaySpacing,
};

#[cfg(target_arch = "wasm32")]
pub use canvas::CanvasSurface;

#[cfg(any(target_arch = "wasm32", test))]
mod offline_data;

#[cfg(target_arch = "wasm32")]
pub use offline_data::take_offline_data;

mod file_batch;

pub use file_batch::{FileDropBatch, FileDropPayload};

#[cfg(any(target_arch = "wasm32", test))]
mod epoch;

#[cfg(any(target_arch = "wasm32", test))]
mod session;

#[cfg(any(target_arch = "wasm32", test))]
mod controls;

#[cfg(any(target_arch = "wasm32", test))]
mod dom_cache;

#[cfg(any(target_arch = "wasm32", test))]
#[path = "browser/display_text.rs"]
mod display_text;

#[cfg(any(target_arch = "wasm32", test))]
#[path = "browser/gesture_policy.rs"]
mod gesture_policy;

#[cfg(any(target_arch = "wasm32", test))]
#[path = "browser/file_drop_policy.rs"]
mod file_drop_policy;

#[cfg(any(target_arch = "wasm32", test))]
#[path = "browser/file_transfer.rs"]
mod file_transfer;

#[cfg(any(target_arch = "wasm32", test))]
#[path = "browser/input_operation.rs"]
mod input_operation;

#[cfg(any(target_arch = "wasm32", test))]
#[path = "browser/text_policy.rs"]
mod text_policy;

#[cfg(any(target_arch = "wasm32", test))]
#[path = "browser/fragment.rs"]
mod fragment;

#[cfg(target_arch = "wasm32")]
mod browser;

#[cfg(target_arch = "wasm32")]
mod navigation;

#[cfg(any(target_arch = "wasm32", test))]
mod startup;

#[cfg(target_arch = "wasm32")]
pub use navigation::BrowserNavigator;

#[cfg(target_arch = "wasm32")]
pub use browser::{metis_browser_start, metis_browser_stop, metis_start, metis_stop};

#[cfg(target_arch = "wasm32")]
pub use http::{metis_http_start, metis_http_stop};

/// Takes the latest completed browser file batch, if one is waiting.
///
/// The browser host keeps one bounded handoff slot so a decoder can poll from
/// its own application loop without registering an unbounded callback. Taking
/// the value transfers ownership of the bytes to the caller. A later drop
/// replaces an unconsumed batch, and [`metis_stop`] drops any remaining batch.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub fn take_file_drop() -> Option<FileDropBatch> {
    browser::take_file_drop()
}

pub use theme::Theme;

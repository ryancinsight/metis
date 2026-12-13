//! Shared native application and event contracts. Windows uses Moirai.
//! Enable `desktop` for `AppKit`, X11 and Wayland windows.

#[cfg(any(
    windows,
    all(feature = "desktop", any(target_os = "macos", target_os = "linux"))
))]
mod application;
pub mod controls;
#[cfg(all(feature = "desktop", any(target_os = "macos", target_os = "linux")))]
mod desktop;
#[cfg(windows)]
mod dialog;
mod driver;
#[cfg(windows)]
mod global_shortcut;
#[cfg(windows)]
mod menu_bar;
#[cfg(windows)]
mod placement;
mod session;
#[cfg(windows)]
mod tray;
#[cfg(all(windows, feature = "webview2"))]
mod webview;
#[cfg(windows)]
mod window;

pub use crate::native_lifecycle::NativeFlow;
#[cfg(any(
    windows,
    all(feature = "desktop", any(target_os = "macos", target_os = "linux"))
))]
pub use application::run_native_application;
#[cfg(all(feature = "desktop", any(target_os = "macos", target_os = "linux")))]
pub use desktop::{
    MAX_FRAME_DIMENSION, MAX_FRAME_PIXELS, MAX_TITLE_UNITS, MAX_WAIT_MILLISECONDS, NativeSurface,
    WindowConfig,
};
pub use driver::{NativeDriver, NativeFrame};
pub use moirai_pal::window_accessibility::{
    AccessibilityAction, AccessibilityActionRequest, AccessibilityNode, AccessibilityRole,
    AccessibilityTree, MAX_ACCESSIBILITY_ACTIONS, MAX_ACCESSIBILITY_NODES,
    MAX_ACCESSIBILITY_TEXT_BYTES,
};
pub use moirai_pal::window_event::{
    CompositionPhase, MAX_COMPOSITION_UNITS, MAX_WINDOW_EVENTS, ModifierState, MouseButton,
    WindowEvent,
};
pub use session::{
    NativeApplication, NativeHostError, NativeSession, NativeSurfaceDriver, run_application_loop,
};

// Each private adapter owns its public exports, including the selected PAL items.
#[cfg(all(windows, feature = "webview2"))]
pub use webview::*;
#[cfg(windows)]
pub use {dialog::*, global_shortcut::*, menu_bar::*, placement::*, tray::*, window::*};

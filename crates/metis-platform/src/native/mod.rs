//! Shared native application and event contracts. Windows uses Moirai.
//! Enable `desktop` for `AppKit`, X11 and Wayland windows.

#[cfg(any(
    windows,
    all(feature = "desktop", any(target_os = "macos", target_os = "linux"))
))]
mod application;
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
#[cfg(windows)]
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
#[cfg(windows)]
pub use dialog::{
    DialogSelection, FileFilter, MAX_DIALOG_FILTERS, MAX_DIALOG_PATH_UNITS, SaveRequest, pick,
};
pub use driver::{NativeDriver, NativeFrame};
#[cfg(windows)]
pub use global_shortcut::{
    GlobalHotkey, GlobalShortcuts, HotkeyHost, HotkeyId, MAX_GLOBAL_HOTKEYS,
    MAX_PENDING_HOTKEY_PRESSES, hotkey_for,
};
#[cfg(windows)]
pub use menu_bar::{
    MAX_MENU_BAR_MENUS, MAX_PENDING_MENU_COMMANDS, MenuBar, MenuBarHost, MenuCommand, menu_label,
};
pub use moirai_pal::window_accessibility::{
    AccessibilityAction, AccessibilityActionRequest, AccessibilityNode, AccessibilityRole,
    AccessibilityTree, MAX_ACCESSIBILITY_ACTIONS, MAX_ACCESSIBILITY_NODES,
    MAX_ACCESSIBILITY_TEXT_BYTES,
};
pub use moirai_pal::window_event::{
    CompositionPhase, MAX_COMPOSITION_UNITS, MAX_WINDOW_EVENTS, ModifierState, MouseButton,
    WindowEvent,
};
#[cfg(windows)]
pub use placement::{
    MAX_PLACEMENT_COORDINATE, WindowPlacement, placement_from_state, state_from_placement,
};
pub use session::{
    NativeApplication, NativeHostError, NativeSession, NativeSurfaceDriver, run_application_loop,
};
#[cfg(windows)]
pub use tray::{
    MAX_NOTIFICATION_BODY_UNITS, MAX_NOTIFICATION_TITLE_UNITS, MAX_PENDING_TRAY_EVENTS,
    MAX_POPUP_MENU_ITEMS, MAX_POPUP_MENU_LABEL_UNITS, MAX_TRAY_TOOLTIP_UNITS, PopupMenu,
    PopupMenuItem, TRAY_ICON_SIZES, TrayEvent, TrayHost, TrayIconImage, tray_image,
};
#[cfg(windows)]
pub use webview::{
    MAX_WEBVIEW_CAPTURE_BYTES, MAX_WEBVIEW_EVENTS, MAX_WEBVIEW_MESSAGE_BYTES,
    MAX_WEBVIEW_MESSAGE_UNITS, MAX_WEBVIEW_URI_UNITS, MAX_WEBVIEW_WAIT_MILLISECONDS, WebViewConfig,
    WebViewEvent, WebViewHostEvent, WebViewPermission, WebViewSurface,
};
#[cfg(windows)]
pub use window::{
    MAX_FRAME_DIMENSION, MAX_FRAME_PIXELS, MAX_PUMP_MESSAGES, MAX_TITLE_UNITS,
    MAX_WAIT_MILLISECONDS, NativeSurface, WindowConfig, WindowVisibility,
};

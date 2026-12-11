//! Windows-native window and `WebView2` adapters backed by Moirai.

mod application;
mod dialog;
mod global_shortcut;
mod menu_bar;
mod placement;
mod session;
mod tray;
mod webview;
mod window;

pub use crate::native_lifecycle::NativeFlow;
pub use application::run_native_application;
pub use dialog::{
    DialogSelection, FileFilter, MAX_DIALOG_FILTERS, MAX_DIALOG_PATH_UNITS, SaveRequest, pick,
};
pub use global_shortcut::{
    GlobalHotkey, GlobalShortcuts, HotkeyHost, HotkeyId, MAX_GLOBAL_HOTKEYS,
    MAX_PENDING_HOTKEY_PRESSES, hotkey_for,
};
pub use menu_bar::{
    MAX_MENU_BAR_MENUS, MAX_PENDING_MENU_COMMANDS, MenuBar, MenuBarHost, MenuCommand, menu_label,
};
pub use placement::{
    MAX_PLACEMENT_COORDINATE, WindowPlacement, placement_from_state, state_from_placement,
};

pub use session::{NativeApplication, NativeHostError};

pub use tray::{
    MAX_NOTIFICATION_BODY_UNITS, MAX_NOTIFICATION_TITLE_UNITS, MAX_PENDING_TRAY_EVENTS,
    MAX_POPUP_MENU_ITEMS, MAX_POPUP_MENU_LABEL_UNITS, MAX_TRAY_TOOLTIP_UNITS, PopupMenu,
    PopupMenuItem, TRAY_ICON_SIZES, TrayEvent, TrayHost, TrayIconImage, tray_image,
};
pub use webview::{
    MAX_WEBVIEW_CAPTURE_BYTES, MAX_WEBVIEW_EVENTS, MAX_WEBVIEW_MESSAGE_BYTES,
    MAX_WEBVIEW_MESSAGE_UNITS, MAX_WEBVIEW_URI_UNITS, MAX_WEBVIEW_WAIT_MILLISECONDS, WebViewConfig,
    WebViewEvent, WebViewHostEvent, WebViewPermission, WebViewSurface,
};
pub use window::{
    AccessibilityAction, AccessibilityActionRequest, AccessibilityNode, AccessibilityRole,
    AccessibilityTree, CompositionPhase, MAX_ACCESSIBILITY_ACTIONS, MAX_ACCESSIBILITY_NODES,
    MAX_ACCESSIBILITY_TEXT_BYTES, MAX_COMPOSITION_UNITS, MAX_FRAME_DIMENSION, MAX_FRAME_PIXELS,
    MAX_PUMP_MESSAGES, MAX_TITLE_UNITS, MAX_WAIT_MILLISECONDS, MAX_WINDOW_EVENTS, ModifierState,
    MouseButton, NativeSurface, WindowConfig, WindowEvent, WindowVisibility,
};

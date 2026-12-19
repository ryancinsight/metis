#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(not(target_arch = "wasm32"))]
mod atomic_file;
#[cfg(not(target_arch = "wasm32"))]
pub mod autostart;
mod conversion;
#[cfg(test)]
mod conversion_tests;
pub mod display_scale;
pub mod event;
pub mod framebuffer;
mod memo;
pub mod motion;
#[cfg(any(not(target_arch = "wasm32"), test))]
mod native_lifecycle;
pub mod rasterizer;
#[cfg(not(target_arch = "wasm32"))]
pub mod scoped_clipboard;
#[cfg(not(target_arch = "wasm32"))]
pub mod scoped_file;
#[cfg(not(target_arch = "wasm32"))]
pub mod scoped_network;
#[cfg(not(target_arch = "wasm32"))]
pub mod scoped_opener;
#[cfg(not(target_arch = "wasm32"))]
pub mod scoped_process;
#[cfg(any(unix, windows))]
pub mod single_instance;
pub mod surface;
pub mod typeface;
pub mod webview_viewport;
#[cfg(not(target_arch = "wasm32"))]
pub mod window_state_file;

#[cfg(not(target_arch = "wasm32"))]
pub mod native;

#[cfg(not(target_arch = "wasm32"))]
pub use autostart::{Autostart, MAX_AUTOSTART_ARGUMENT_BYTES, MAX_AUTOSTART_ARGUMENTS};
pub use conversion::whole_pixels;
pub use display_scale::DisplayScale;
pub use event::PlatformEvent;
pub use framebuffer::{Clip, Color, Damage, Framebuffer, Rect};
pub use motion::MotionPreference;
pub use rasterizer::{
    LineCap, LineJoin, MAX_STROKE_POINTS, RasterLine, StrokeWidth, draw_line, draw_polyline,
    draw_rect_outline, fill_circle, fill_rect,
};
#[cfg(not(target_arch = "wasm32"))]
pub use scoped_clipboard::{MAX_CLIPBOARD_TEXT_BYTES, ScopedClipboard};
#[cfg(not(target_arch = "wasm32"))]
pub use scoped_file::{MAX_SCOPED_FILE_BYTES, ScopedFileProvider};
#[cfg(not(target_arch = "wasm32"))]
pub use scoped_network::{
    MAX_SCOPED_HTTP_BODY_BYTES, MAX_SCOPED_HTTP_DEADLINE, MAX_SCOPED_HTTP_HEADER_BYTES,
    MAX_SCOPED_HTTP_HEADERS, MAX_SCOPED_HTTP_METHOD_BYTES, MAX_SCOPED_HTTP_ORIGINS,
    MAX_SCOPED_HTTP_RESPONSE_BYTES, MAX_SCOPED_HTTP_URL_BYTES, ScopedHttpError, ScopedHttpProvider,
    ScopedHttpRequest, ScopedHttpResponse,
};
#[cfg(not(target_arch = "wasm32"))]
pub use scoped_opener::{
    MAX_OPEN_DEADLINE, MAX_OPEN_ORIGINS, MAX_OPEN_URL_BYTES, OpenError, OpenLauncher, OpenTarget,
    ScopedOpener,
};
#[cfg(not(target_arch = "wasm32"))]
pub use scoped_process::{
    MAX_SCOPED_PROCESS_ARGUMENT_BYTES, MAX_SCOPED_PROCESS_ARGUMENTS,
    MAX_SCOPED_PROCESS_ENVIRONMENT_BYTES, MAX_SCOPED_PROCESS_ENVIRONMENT_ENTRIES,
    MAX_SCOPED_PROCESS_OUTPUT_BYTES, MAX_SCOPED_PROCESS_OUTPUT_READERS, MAX_SCOPED_PROCESS_RUNTIME,
    ProcessContainment, ScopedProcessError, ScopedProcessOutput, ScopedProcessProvider,
};
#[cfg(any(unix, windows))]
pub use single_instance::{Launch, MAX_FORWARDED_ARGUMENTS, PrimaryInstance, claim_or_forward};
pub use surface::PlatformSurface;
pub use webview_viewport::{
    PresentedFrame, RenderCompletion, ViewportBounds, ViewportFrameToken, ViewportPick,
    ViewportRenderRequest, ViewportSize, WEBVIEW_VIEWPORT_ASSET_NAME, WEBVIEW_VIEWPORT_JS,
    WebViewViewportHost,
};
#[cfg(not(target_arch = "wasm32"))]
pub use window_state_file::WindowStateFile;

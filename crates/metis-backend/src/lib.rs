#![deny(missing_docs)]
#![doc = include_str!("../README.md")]

pub mod audit;
pub mod clinical;
pub mod clipboard;
mod fragment;
#[cfg(not(target_arch = "wasm32"))]
mod http;
mod plugins;
#[cfg(not(target_arch = "wasm32"))]
pub mod quic;
pub mod service;
pub mod supervisor;
#[cfg(not(target_arch = "wasm32"))]
pub mod websocket;

pub use clipboard::ClipboardPlugin;
pub use fragment::UiFragmentPlugin;
#[cfg(not(target_arch = "wasm32"))]
pub use http::{
    BrowserHttpService, MAX_HTTP_REQUESTS, MAX_HTTP_RESPONSE_DELAY, serve_browser_http,
    serve_browser_http_with_response_delay,
};
pub use plugins::PluginExecutor;
pub use service::BackendService;
pub use supervisor::{
    INTERACTIVE_SESSION_DEADLINE, ProcessEnvironment, SESSION_DEADLINE, run_native_window_session,
    run_session, run_session_with_deadline, run_session_with_deadline_and_environment,
};
#[cfg(not(target_arch = "wasm32"))]
pub use websocket::{serve_browser_websocket, serve_browser_websocket_with_response_delay};

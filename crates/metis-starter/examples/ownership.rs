//! One ownership scenario compiled for the software and browser hosts.
#[cfg(target_arch = "wasm32")]
#[path = "ownership/dom.rs"]
mod host;
#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "ownership/software.rs"]
mod host;
#[cfg(any(test, target_arch = "wasm32"))]
#[path = "ownership/scenario.rs"]
mod scenario;

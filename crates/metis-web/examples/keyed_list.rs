//! Inspect keyed projection on the two supported hosts.
#[cfg(target_arch = "wasm32")]
#[path = "keyed_list/dom.rs"]
mod dom;
#[cfg(any(test, target_arch = "wasm32"))]
#[path = "keyed_list/scenario.rs"]
mod scenario;
#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "keyed_list/software.rs"]
mod software;

//! One empty-selection export panel, projected into software and browser DOM.
//!
//! The component owns its catalog and typed commands. Hosts own focus and
//! geometry. A locale or theme change reuses the same command bindings and
//! recomputes every visible name, including any active validation message.
//! Only the software projection orders visual lines. Accessible names always
//! retain logical order, including when a translation falls back to English.
#[cfg(target_arch = "wasm32")]
#[path = "localized_gallery/dom.rs"]
mod dom;
#[cfg(any(test, target_arch = "wasm32"))]
#[path = "localized_gallery/model.rs"]
mod model;
#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "localized_gallery/software.rs"]
mod software;
#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "localized_gallery/tests.rs"]
mod tests;

//! Native Android command entry for a Metis activity. No `WebView` or allocator required.
//! Java owns permission requests, Android objects and lifecycle notifications.
//! Rust sees only a bounded primitive command and an activity state snapshot.
#![no_std]
#![deny(missing_docs)]
#![forbid(unsafe_code)]

mod command;

pub use command::{Command, INACTIVE, UNSUPPORTED, VERSION, invoke};

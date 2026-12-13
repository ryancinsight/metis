//! Offline shell artwork shared by scaffolding and desktop packaging.
//! A missing override needs no application-relative path or generated file.
pub(crate) const WINDOWS: &[u8] = include_bytes!("../../../examples/browser/assets/metis-mark.ico");
pub(crate) const MACOS: &[u8] = include_bytes!("../../metis-starter/icons/application.icns");
#[cfg(any(not(windows), test))]
pub(crate) const LINUX: &[u8] = include_bytes!("../../../examples/browser/assets/metis-mark.png");

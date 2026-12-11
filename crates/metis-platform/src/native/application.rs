//! Win32 surface creation and presentation adapter for the shared session driver.

use super::session::{NativeSurfaceDriver, run_application_loop};
use super::{
    AccessibilityTree, NativeApplication, NativeHostError, NativeSurface, WindowConfig, WindowEvent,
};
use crate::{Framebuffer, Rect};
use std::{io, time::Duration};

impl NativeSurfaceDriver for NativeSurface {
    fn wait_events(&mut self, timeout: Duration) -> io::Result<Vec<WindowEvent>> {
        NativeSurface::wait_events(self, timeout)
    }

    fn present(&mut self, framebuffer: &Framebuffer) -> io::Result<()> {
        NativeSurface::present(self, framebuffer)
    }

    fn present_region(&mut self, framebuffer: &Framebuffer, region: Rect) -> io::Result<()> {
        NativeSurface::present_region(self, framebuffer, region)
    }

    fn update_accessibility(&mut self, tree: AccessibilityTree) -> io::Result<()> {
        NativeSurface::update_accessibility(self, tree)
    }

    fn close(&mut self) -> io::Result<()> {
        NativeSurface::close(self)
    }
}

/// Runs a format-neutral application over a thread-owned native surface.
///
/// The host owns only window creation, finite waiting, retained-frame
/// presentation and terminal-window cleanup. The application owns all state,
/// event policy and format-specific interpretation. This keeps application
/// domain protocols outside the platform crate.
///
/// # Errors
/// Returns [`NativeHostError::Surface`] when the provider rejects an operation
/// or [`NativeHostError::Application`] when the application rejects an event
/// batch.
pub fn run_native_application<A>(
    config: &WindowConfig,
    mut application: A,
    wait: Duration,
) -> Result<(), NativeHostError<A::Error>>
where
    A: NativeApplication,
{
    // The first tree is taken through the same accounting as every later one,
    // so an application that tracks a revision does not project the tree twice
    // at startup and an idle first batch projects nothing.
    let initial_accessibility = if application.take_accessibility_damage() {
        application
            .accessibility_tree()
            .map_err(NativeHostError::Application)?
    } else {
        None
    };
    let surface = NativeSurface::new_with_accessibility(config, initial_accessibility)
        .map_err(NativeHostError::Surface)?;
    run_application_loop(surface, application, wait)
}

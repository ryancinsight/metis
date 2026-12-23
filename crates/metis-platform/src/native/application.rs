//! Desktop surface creation and presentation adapter for the shared session driver.

use super::session::{NativeSession, NativeSurfaceDriver};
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
/// On Windows this loop owns dispatch for the UI thread, including hidden
/// text service windows. Use [`NativeSession::open`] with an outer loop to
/// dispatch only messages addressed to the form.
///
/// # Errors
/// Returns [`NativeHostError::Surface`] when the provider rejects an operation
/// or [`NativeHostError::Application`] when the application rejects an event
/// batch.
pub fn run_native_application<A>(
    config: &WindowConfig,
    application: A,
    wait: Duration,
) -> Result<(), NativeHostError<A::Error>>
where
    A: NativeApplication,
{
    let mut session = NativeSession::open(config, application)?;
    #[cfg(windows)]
    session.surface.window.enable_thread_dispatch();
    session.run(wait)
}

impl<A: NativeApplication> NativeSession<A, NativeSurface> {
    /// Create a desktop window and present the initial application frame.
    /// Call on the main thread. On macOS and Linux open one per process.
    /// Pump the window between actions to service native input and exposure.
    ///
    /// # Errors
    /// Reports projection, window creation and presentation failures.
    pub fn open(
        config: &WindowConfig,
        mut application: A,
    ) -> Result<Self, NativeHostError<A::Error>> {
        let tree = super::session::take_accessibility(&mut application)?;
        let surface = NativeSurface::new_with_accessibility(config, tree)
            .map_err(NativeHostError::Surface)?;
        Self::start(surface, application)
    }
}

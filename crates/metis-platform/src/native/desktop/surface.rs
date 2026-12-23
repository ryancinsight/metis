//! A single main-thread `AppKit`, X11 or Wayland window and software swap chain.

use super::accessibility::{Bridge, Wake};
use super::{MAX_WAIT_MILLISECONDS, WindowConfig, config, input::Input, pixels::Display};
use crate::native::{AccessibilityTree, WindowEvent};
use crate::{Framebuffer, Rect};
use accesskit_winit::Adapter;
use std::sync::Arc;
use std::{io, time::Duration};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent as Event,
    event_loop::{ActiveEventLoop, EventLoop},
    platform::pump_events::{EventLoopExtPumpEvents, PumpStatus},
    window::{Window, WindowId},
};

/// A thread-owned desktop window. Open one per process on the main thread.
/// Drop releases the swap chain before the window and its event loop.
pub struct NativeSurface {
    host: Host,
    events: EventLoop<Wake>,
    accessibility: Option<Arc<AccessibilityTree>>,
}

struct Host {
    config: WindowConfig,
    bridge: Bridge,
    adapter: Option<Adapter>,
    display: Option<Display>,
    input: Input,
    failure: Option<io::Error>,
    #[cfg(target_os = "linux")]
    waiting_for_frame: bool,
    #[cfg(target_os = "macos")]
    closing: bool,
    #[cfg(target_os = "macos")]
    adapter_focus: Option<bool>,
}

impl Host {
    fn create(&mut self, event_loop: &ActiveEventLoop) -> io::Result<()> {
        let attributes = Window::default_attributes()
            .with_visible(false)
            .with_title(self.config.title())
            .with_inner_size(LogicalSize::new(self.config.width(), self.config.height()));
        let window = event_loop
            .create_window(attributes)
            .map_err(io::Error::other)?;
        self.adapter = Some(self.bridge.attach(event_loop, &window));
        window.set_ime_allowed(true);
        window.set_visible(true);
        let size = window.inner_size();
        self.input.scale(window.scale_factor())?;
        self.input.push(WindowEvent::Resized {
            width: size.width,
            height: size.height,
        })?;
        self.display = Some(Display::new(window)?);
        Ok(())
    }

    fn display(&mut self) -> io::Result<&mut Display> {
        self.display
            .as_mut()
            .ok_or_else(|| io::Error::new(io::ErrorKind::BrokenPipe, "no live desktop window"))
    }
}

impl ApplicationHandler<Wake> for Host {
    fn user_event(&mut self, _: &ActiveEventLoop, _: Wake) {
        if self.display.is_some() && self.failure.is_none() {
            self.failure = self.bridge.drain(&mut self.input).err();
        }
    }

    // Release the adapter before the view while winit can queue callbacks.
    #[cfg(target_os = "macos")]
    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if self.closing {
            self.adapter = None;
            self.display = None;
        }
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.display.is_none() && self.failure.is_none() {
            self.failure = self.create(event_loop).err();
        }
    }

    fn window_event(&mut self, _: &ActiveEventLoop, id: WindowId, event: Event) {
        let Some(display) = &mut self.display else {
            return;
        };
        if self.failure.is_some() || display.window.id() != id {
            return;
        }
        if let Some(adapter) = &mut self.adapter {
            adapter.process_event(&display.window, &event);
            #[cfg(target_os = "macos")]
            if let Event::Focused(focused) = event {
                self.adapter_focus = Some(focused);
            }
        }
        self.failure = match event {
            // On Wayland this first callback acknowledges the submitted
            // buffer. The application now needs the queued output geometry
            // before it can draw at the compositor's scale.
            #[cfg(target_os = "linux")]
            Event::RedrawRequested if self.waiting_for_frame => {
                self.waiting_for_frame = false;
                Ok(())
            }
            // AppKit requires exposure drawing to finish in the callback.
            Event::RedrawRequested => display.draw(),
            Event::Destroyed => {
                self.adapter = None;
                self.display = None;
                self.input.push(WindowEvent::Destroyed)
            }
            event => self.input.event(event),
        }
        .err();
    }
}

impl NativeSurface {
    /// Open a visible desktop window on the process main thread.
    ///
    /// # Errors
    /// Reports missing displays, repeat initialization and OS creation failures.
    pub fn new(config: &WindowConfig) -> io::Result<Self> {
        Self::new_with_accessibility(config, None)
    }

    /// Install the system accessibility adapter before showing the window.
    ///
    /// # Errors
    /// Reports desktop initialization or window creation failures.
    pub fn new_with_accessibility(
        config: &WindowConfig,
        accessibility: Option<AccessibilityTree>,
    ) -> io::Result<Self> {
        let accessibility = accessibility.map(Arc::new);
        let events = EventLoop::<Wake>::with_user_event().build().map_err(|error| io::Error::other(format!(
            "cannot open native desktop (requires a graphical session and one main-thread event loop): {error}"
        )))?;
        let host = Host {
            config: config.clone(),
            bridge: Bridge::new(events.create_proxy(), accessibility.clone()),
            adapter: None,
            display: None,
            input: Input::default(),
            failure: None,
            #[cfg(target_os = "linux")]
            waiting_for_frame: false,
            #[cfg(target_os = "macos")]
            closing: false,
            #[cfg(target_os = "macos")]
            adapter_focus: None,
        };
        let mut surface = Self {
            host,
            events,
            accessibility,
        };
        surface.pump(Duration::ZERO)?;
        // The AppKit launch pump returns before winit's initial Focused(false)
        // notification. A redraw can also end a pump before that queued event.
        // Establish the actual focus baseline before accepting driver actions.
        #[cfg(target_os = "macos")]
        surface.await_startup(
            |host| {
                host.input
                    .events
                    .iter()
                    .any(|event| matches!(event, WindowEvent::FocusGained | WindowEvent::FocusLost))
            },
            "missing initial AppKit focus notification",
        )?;
        surface.host.display()?;
        Ok(surface)
    }

    fn await_startup(
        &mut self,
        ready: impl Fn(&Host) -> bool,
        failure: &'static str,
    ) -> io::Result<()> {
        let start = std::time::Instant::now();
        let limit = Duration::from_millis(u64::from(MAX_WAIT_MILLISECONDS));
        while !ready(&self.host)
            && !self
                .host
                .input
                .events
                .iter()
                .any(|event| matches!(event, WindowEvent::Destroyed | WindowEvent::CloseRequested))
        {
            self.host.display()?;
            let remaining = limit
                .checked_sub(start.elapsed())
                .ok_or_else(|| io::Error::new(io::ErrorKind::TimedOut, failure))?;
            self.pump(remaining)?;
        }
        Ok(())
    }

    fn pump(&mut self, wait: Duration) -> io::Result<()> {
        let status = self.events.pump_app_events(Some(wait), &mut self.host);
        if let Some(error) = self.host.failure.take() {
            return Err(error);
        }
        // The initial queued Focused(false) may be delivered after AppKit
        // already made this the key window. AccessKit suppresses the focused
        // descendant of an inactive view. Reconcile with NSWindow.isKeyWindow
        // after dispatch, without duplicating application input events.
        #[cfg(target_os = "macos")]
        if let (Some(display), Some(adapter)) = (&self.host.display, &mut self.host.adapter) {
            let focused = display.window.has_focus();
            if self.host.adapter_focus != Some(focused) {
                adapter.process_event(&display.window, &Event::Focused(focused));
                self.host.adapter_focus = Some(focused);
            }
        }
        if let PumpStatus::Exit(code) = status {
            if code != 0 {
                return Err(io::Error::other(format!(
                    "desktop event loop exited with {code}"
                )));
            }
            self.host.adapter = None;
            if self.host.display.take().is_some() {
                self.host.input.push(WindowEvent::Destroyed)?;
            }
        }
        Ok(())
    }

    /// Poll for one batch without blocking.
    ///
    /// # Errors
    /// Reports the same failures as [`Self::wait_events`].
    pub fn poll_events(&mut self) -> io::Result<Vec<WindowEvent>> {
        self.wait_events(Duration::ZERO)
    }

    /// Drain startup readiness before waiting on the operating system.
    ///
    /// # Errors
    /// Reports invalid waits, closed windows, overflow and redraw failures.
    pub fn wait_events(&mut self, wait: Duration) -> io::Result<Vec<WindowEvent>> {
        config::validate_wait(wait)?;
        // The creation callback queues initial geometry. Poll once for the
        // OS's corresponding focus and scale notifications in the same batch,
        // before the first scripted action can observe an intermediate state.
        let pending = !self.host.input.events.is_empty();
        if !pending || self.host.display.is_some() {
            self.host.display()?;
            self.pump(if pending { Duration::ZERO } else { wait })?;
        }
        Ok(std::mem::take(&mut self.host.input.events))
    }

    /// Present all application pixels.
    ///
    /// # Errors
    /// Reports invalid frame sizes or failures of the display connection.
    pub fn present(&mut self, framebuffer: &Framebuffer) -> io::Result<()> {
        self.paint(framebuffer, None)
    }

    /// Update the retained frame within a clipped region and present it.
    ///
    /// # Errors
    /// Reports the same failures as [`Self::present`].
    pub fn present_region(&mut self, framebuffer: &Framebuffer, region: Rect) -> io::Result<()> {
        self.paint(framebuffer, Some(region))
    }

    fn paint(&mut self, frame: &Framebuffer, region: Option<Rect>) -> io::Result<()> {
        #[cfg(target_os = "linux")]
        use winit::platform::wayland::EventLoopExtWayland;
        let display = self.host.display()?;
        #[cfg(target_os = "linux")]
        let first_wayland_frame = display.pixels.rgb.is_empty() && self.events.is_wayland();
        display.pixels.update(frame, region)?;
        display.draw()?;
        // Wayland determines the output only once the surface is mapped.
        // pre_present_notify ties this requested redraw to the first commit.
        #[cfg(target_os = "linux")]
        if first_wayland_frame {
            display.window.request_redraw();
            self.host.waiting_for_frame = true;
            self.await_startup(
                |host| !host.waiting_for_frame,
                "Wayland compositor did not acknowledge the first frame",
            )?;
        }
        Ok(())
    }

    /// Retain the current semantic projection independently of pixel damage.
    ///
    /// # Errors
    /// Reports a closed window.
    pub fn update_accessibility(&mut self, tree: AccessibilityTree) -> io::Result<()> {
        let adapter = self.host.adapter.as_mut().ok_or_else(|| {
            io::Error::new(io::ErrorKind::BrokenPipe, "closed accessibility adapter")
        })?;
        let tree = Arc::new(tree);
        self.host.bridge.update(adapter, &tree)?;
        self.accessibility = Some(tree);
        Ok(())
    }

    /// The latest application projection retained for this window.
    #[must_use]
    pub fn accessibility_tree(&self) -> Option<&AccessibilityTree> {
        self.accessibility.as_deref()
    }

    /// Release the presentation surface and its native window.
    ///
    /// # Errors
    /// Rejects a second close.
    pub fn close(&mut self) -> io::Result<()> {
        #[cfg(target_os = "macos")]
        {
            self.host.display()?;
            self.host.closing = true;
            self.pump(Duration::ZERO)?;
            if self.host.display.is_some() {
                return Err(io::Error::other("AppKit did not release the window"));
            }
        }
        #[cfg(not(target_os = "macos"))]
        {
            self.host.display()?.window.set_visible(false);
            self.host.adapter = None;
            self.host.display = None;
        }
        self.host.input.events.clear();
        Ok(())
    }

    /// Whether the OS window has been released.
    #[must_use]
    pub fn is_destroyed(&self) -> bool {
        self.host.display.is_none()
    }
}

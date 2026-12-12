//! Synchronous native application automation.

use super::{
    AccessibilityTree, MAX_WINDOW_EVENTS, MouseButton, NativeApplication, NativeFlow,
    NativeHostError, WindowEvent,
    session::{Presentation, admit, advance, initial_frame, take_accessibility},
};
use crate::Damage;
use std::io;

mod plane;
use plane::Plane;

/// Read-only view of the current presentation. The data stays valid until the next step.
#[derive(Debug, Clone, Copy)]
pub struct NativeFrame<'a> {
    /// Width in device pixels.
    pub width: u32,
    /// Height in device pixels.
    pub height: u32,
    /// Tightly packed, top-to-bottom straight RGBA bytes.
    pub rgba: &'a [u8],
    /// Coverage of the latest successful live step, initially full.
    pub damage: Damage,
}

/// Drive a native application synchronously, without a window or browser.
///
/// A step runs the same bounded event transition as the installed host. Inspect
/// the retained presentation and application between steps. Application clocks
/// and real I/O still belong to the application. The driver itself injects no
/// system input. A successful dispatch confirms delivery. Check the resulting
/// frame or application state to distinguish acceptance from ignored input.
///
/// ```
/// use metis_platform::native::{NativeApplication, NativeDriver, NativeHostError, WindowEvent};
///
/// fn resize<A: NativeApplication>(app: A) -> Result<(), NativeHostError<A::Error>> {
///     let mut driver = NativeDriver::new(app)?;
///     driver.dispatch(&[WindowEvent::Resized { width: 640, height: 480 }])?;
///     let frame = driver.frame();
///     assert_eq!((frame.width, frame.height), (640, 480));
///     assert_eq!(frame.rgba.len(), 640 * 480 * 4);
///     driver.dispatch(&[WindowEvent::CloseRequested])?;
///     Ok(())
/// }
/// ```
pub struct NativeDriver<A> {
    application: A,
    plane: Plane,
    accessibility: Option<AccessibilityTree>,
    finished: bool,
}

impl<A: NativeApplication> NativeDriver<A> {
    /// Install the startup accessibility projection and present the full frame.
    ///
    /// # Errors
    /// Preserves application projection errors and surface allocation failures.
    pub fn new(mut application: A) -> Result<Self, NativeHostError<A::Error>> {
        let accessibility = take_accessibility(&mut application)?;
        let plane =
            Plane::new(initial_frame(&mut application)).map_err(NativeHostError::Surface)?;
        Ok(Self {
            application,
            plane,
            accessibility,
            finished: false,
        })
    }

    /// Inspect application-specific state, including any application-owned selectors.
    #[must_use]
    pub fn application(&self) -> &A {
        &self.application
    }

    /// Borrow the last presented pixels without making another frame copy.
    #[must_use]
    pub fn frame(&self) -> NativeFrame<'_> {
        self.plane.view()
    }

    /// Latest installed projection, if the application provides one.
    #[must_use]
    pub fn accessibility_tree(&self) -> Option<&AccessibilityTree> {
        self.accessibility.as_ref()
    }

    /// Deliver exactly one batch. An empty slice explicitly requests a tick.
    /// On continuation, `repaint` reports whether damage was presented.
    /// Terminal batches return [`NativeFlow::Exit`] without publishing another frame.
    ///
    /// # Errors
    /// A batch above [`MAX_WINDOW_EVENTS`] is rejected before delivery and can
    /// be corrected. An application or presentation error ends the session as
    /// the application may have mutated. Further steps fail after exit or error.
    pub fn dispatch(
        &mut self,
        events: &[WindowEvent],
    ) -> Result<NativeFlow, NativeHostError<A::Error>> {
        if self.finished {
            return Err(NativeHostError::Surface(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "native session has ended",
            )));
        }
        admit(events).map_err(NativeHostError::Surface)?;
        self.finished = true;
        let mut tree = None;
        let update = advance(&mut self.application, events, |next| {
            tree = Some(next);
            Ok(())
        })?;
        let Presentation::Live(damage) = update else {
            return Ok(NativeFlow::Exit);
        };
        self.plane
            .update(self.application.framebuffer(), damage)
            .map_err(NativeHostError::Surface)?;
        if let Some(next) = tree {
            self.accessibility = Some(next);
        }
        self.finished = false;
        Ok(NativeFlow::Continue {
            repaint: damage != Damage::Unchanged,
        })
    }

    /// Send a primary press and release at the same client pixel in one batch.
    ///
    /// # Errors
    /// Returns the errors of [`Self::dispatch`].
    pub fn click(&mut self, x: i32, y: i32) -> Result<NativeFlow, NativeHostError<A::Error>> {
        let button = MouseButton::Left;
        self.dispatch(&[
            WindowEvent::PointerDown { x, y, button },
            WindowEvent::PointerUp { x, y, button },
        ])
    }

    /// Send one text input per Unicode scalar in order, in a single batch.
    /// Use [`Self::dispatch`] for IME composition events.
    ///
    /// # Errors
    /// Rejects an empty string or more than [`MAX_WINDOW_EVENTS`] scalars
    /// before delivery. Otherwise returns the errors of [`Self::dispatch`].
    pub fn type_text(&mut self, text: &str) -> Result<NativeFlow, NativeHostError<A::Error>> {
        if text.is_empty() || text.chars().nth(MAX_WINDOW_EVENTS).is_some() {
            return Err(NativeHostError::Surface(io::Error::new(
                io::ErrorKind::InvalidInput,
                "text must fit one nonempty native event batch",
            )));
        }
        let events: Vec<_> = text
            .chars()
            .map(|character| WindowEvent::TextInput { character })
            .collect();
        self.dispatch(&events)
    }
}

//! Application contract and window-independent retained-frame event loop.

use super::{AccessibilityTree, MAX_WINDOW_EVENTS, WindowEvent};
use crate::native_lifecycle::{
    BatchAction, NativeFlow, WindowLifetime, batch_action, wait_duration,
};
use crate::{Damage, Framebuffer, Rect};
use std::{error::Error, fmt, io, time::Duration};

/// Application-owned state consumed by the native host loop.
pub trait NativeApplication {
    /// Typed application failure returned while applying native events.
    type Error: Error + 'static;

    /// Returns the complete frame for the next native presentation.
    fn framebuffer(&self) -> &Framebuffer;

    /// Takes the part of the framebuffer changed since the last take, so the
    /// host presents only that part.
    ///
    /// The default reports the whole frame, which is correct for any
    /// application; one that tracks its repaints reports less. The host takes
    /// damage before the first presentation and at each requested repaint,
    /// and presents nothing for [`Damage::Unchanged`].
    fn take_damage(&mut self) -> Damage {
        Damage::Full
    }

    /// Returns the current native accessibility tree, when the application
    /// opted into the native provider at startup.
    ///
    /// An application that returns `Some` during startup must continue to
    /// return a validated tree after each event batch. Browser hosts retain
    /// their DOM accessibility path and return `None`.
    ///
    /// # Errors
    /// Returns the application's typed semantic projection error.
    fn accessibility_tree(&self) -> Result<Option<AccessibilityTree>, Self::Error> {
        Ok(None)
    }

    /// Takes whether the accessibility projection changed since the host last
    /// pushed it.
    ///
    /// The host calls this once per event batch and asks for
    /// [`Self::accessibility_tree`] only when it reports `true`, so a batch
    /// that changed no semantic state costs no projection. The default
    /// reports `true`, which keeps every application correct; an application
    /// that tracks a revision reports the change instead and an idle batch
    /// allocates nothing.
    fn take_accessibility_damage(&mut self) -> bool {
        true
    }

    /// How long until this application needs another frame with no input.
    ///
    /// The host waits `min(wait, next_tick)` and hands the application the
    /// batch that wait expires into, which is how a bounded animation advances
    /// without a second event loop. `None`, the default, asks for no tick, so
    /// an idle surface sleeps for the host's whole wait.
    fn next_tick(&self) -> Option<Duration> {
        None
    }

    /// Applies one bounded native event batch and reports the next host action.
    ///
    /// The batch can be empty when the finite wait expires. Applications use
    /// that case for bounded timer or animation ticks without introducing a
    /// second event loop. A `Resized` event must update the returned framebuffer
    /// before requesting a repaint.
    ///
    /// # Errors
    /// Returns the application's typed transition error without changing host
    /// ownership of the native surface.
    fn handle_events(&mut self, events: &[WindowEvent]) -> Result<NativeFlow, Self::Error>;
}

/// Failure from either the native surface or the application transition.
#[derive(Debug)]
#[non_exhaustive]
pub enum NativeHostError<E> {
    /// The window provider rejected creation, waiting, presentation or close.
    Surface(io::Error),
    /// The application rejected a native event batch.
    Application(E),
}

/// A native or offscreen surface consuming retained application frames.
///
/// The driver owns platform resources, translates input to the shared event
/// contract, and releases resources on drop (including error paths).
pub trait NativeSurfaceDriver {
    /// Waits for input or a finite tick, returning at most `MAX_WINDOW_EVENTS`.
    /// The driver is responsible for honoring the timeout.
    ///
    /// # Errors
    /// Returns an I/O or platform error if input cannot be collected.
    fn wait_events(&mut self, timeout: Duration) -> io::Result<Vec<WindowEvent>>;

    /// Presents the complete borrowed frame before returning.
    ///
    /// # Errors
    /// Returns an I/O or platform error if presentation fails.
    fn present(&mut self, framebuffer: &Framebuffer) -> io::Result<()>;

    /// Presents a damaged region of the borrowed complete frame.
    ///
    /// # Errors
    /// Returns an I/O or platform error if the region cannot be presented.
    fn present_region(&mut self, framebuffer: &Framebuffer, region: Rect) -> io::Result<()>;

    /// Updates the host accessibility projection, if supported by the driver.
    ///
    /// # Errors
    /// Returns an I/O or platform error if an implemented update fails.
    fn update_accessibility(&mut self, _tree: AccessibilityTree) -> io::Result<()> {
        Ok(())
    }

    /// Closes a live surface. A destroyed surface is not closed again.
    ///
    /// # Errors
    /// Returns an I/O or platform error if the live surface cannot close.
    fn close(&mut self) -> io::Result<()>;
}

impl<E> fmt::Display for NativeHostError<E>
where
    E: fmt::Display,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Surface(error) => write!(formatter, "native surface error: {error}"),
            Self::Application(error) => write!(formatter, "native application error: {error}"),
        }
    }
}

impl<E> Error for NativeHostError<E>
where
    E: Error + 'static,
{
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Surface(error) => Some(error),
            Self::Application(error) => Some(error),
        }
    }
}

/// Runs one application on a caller-owned native or offscreen surface.
///
/// The surface receives the initial frame and subsequent damage, and the
/// application receives complete ordered event batches. The loop stops on
/// application exit or terminal host events. Surface creation and initial
/// accessibility installation, when needed, remain the caller's responsibility.
///
/// # Errors
/// Returns a surface failure (including an oversized event batch) or the
/// application's typed transition error. The surface is dropped on all exits.
pub fn run_application_loop<S, A>(
    mut surface: S,
    application: A,
    wait: Duration,
) -> Result<(), NativeHostError<A::Error>>
where
    S: NativeSurfaceDriver,
    A: NativeApplication,
{
    let mut application = application;
    surface
        .present(initial_frame(&mut application))
        .map_err(NativeHostError::Surface)?;

    loop {
        // A moving application shortens the wait to its own tick, so it
        // samples at its rate instead of the host's event-poll rate.
        let timeout = wait_duration(wait, application.next_tick());
        let events = surface
            .wait_events(timeout)
            .map_err(NativeHostError::Surface)?;
        admit(&events).map_err(NativeHostError::Surface)?;
        match advance(&mut application, &events, |tree| {
            surface.update_accessibility(tree)
        })? {
            Presentation::Destroyed => return Ok(()),
            Presentation::Close => {
                surface.close().map_err(NativeHostError::Surface)?;
                return Ok(());
            }
            Presentation::Live(damage) => {
                present_damage(&mut surface, &application, damage)
                    .map_err(NativeHostError::Surface)?;
            }
        }
    }
}

pub(super) fn initial_frame<A: NativeApplication>(application: &mut A) -> &Framebuffer {
    // The first presentation is always full. Start damage accounting here.
    application.take_damage();
    application.framebuffer()
}

pub(super) fn admit(events: &[WindowEvent]) -> io::Result<()> {
    if events.len() > MAX_WINDOW_EVENTS {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "native surface exceeded the event batch bound",
        ));
    }
    Ok(())
}

pub(super) fn take_accessibility<A: NativeApplication>(
    application: &mut A,
) -> Result<Option<AccessibilityTree>, NativeHostError<A::Error>> {
    if application.take_accessibility_damage() {
        application
            .accessibility_tree()
            .map_err(NativeHostError::Application)
    } else {
        Ok(None)
    }
}

pub(super) enum Presentation {
    Destroyed,
    Close,
    Live(Damage),
}

/// The shared transition for one admitted batch, independent of how it arrived.
pub(super) fn advance<A: NativeApplication>(
    application: &mut A,
    events: &[WindowEvent],
    install: impl FnOnce(AccessibilityTree) -> io::Result<()>,
) -> Result<Presentation, NativeHostError<A::Error>> {
    let repaint = match batch_action(events, window_lifetime, |batch| {
        application.handle_events(batch)
    })
    .map_err(NativeHostError::Application)?
    {
        BatchAction::AlreadyDestroyed => return Ok(Presentation::Destroyed),
        BatchAction::Close => return Ok(Presentation::Close),
        BatchAction::Continue { repaint } => repaint,
    };
    if let Some(tree) = take_accessibility(application)? {
        install(tree).map_err(NativeHostError::Surface)?;
    }
    Ok(Presentation::Live(if repaint {
        application.take_damage()
    } else {
        Damage::Unchanged
    }))
}

fn present_damage<S: NativeSurfaceDriver>(
    surface: &mut S,
    application: &impl NativeApplication,
    damage: Damage,
) -> io::Result<()> {
    match damage {
        Damage::Unchanged => Ok(()),
        Damage::Region(region) => surface.present_region(application.framebuffer(), region),
        Damage::Full => surface.present(application.framebuffer()),
    }
}

fn window_lifetime(event: &WindowEvent) -> WindowLifetime {
    match event {
        WindowEvent::CloseRequested => WindowLifetime::CloseRequested,
        WindowEvent::Destroyed => WindowLifetime::Destroyed,
        _ => WindowLifetime::Live,
    }
}

#[cfg(test)]
#[path = "application/tests/mod.rs"]
mod tests;

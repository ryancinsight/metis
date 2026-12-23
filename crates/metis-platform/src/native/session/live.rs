//! Stepping a real surface with either system or caller events.

use super::{
    NativeApplication, NativeFlow, NativeHostError, NativeSurfaceDriver, Presentation, WindowEvent,
    admit, advance, initial_frame, present_damage, wait_duration,
};
use crate::Damage;
use std::{io, time::Duration};

/// A stepped session with a live surface. Both host input and caller-supplied
/// events pass through the same transition and presentation.
pub struct NativeSession<A, S> {
    application: A,
    pub(in crate::native) surface: S,
    ended: bool,
}

impl<A: NativeApplication, S: NativeSurfaceDriver> NativeSession<A, S> {
    pub(in crate::native) fn start(
        mut surface: S,
        mut application: A,
    ) -> Result<Self, NativeHostError<A::Error>> {
        surface
            .present(initial_frame(&mut application))
            .map_err(NativeHostError::Surface)?;
        Ok(Self {
            application,
            surface,
            ended: false,
        })
    }

    /// Inspect the current application between steps.
    #[must_use]
    pub fn application(&self) -> &A {
        &self.application
    }

    fn live(&self) -> Result<(), NativeHostError<A::Error>> {
        if self.ended {
            return Err(NativeHostError::Surface(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "native session has ended",
            )));
        }
        Ok(())
    }

    /// Process one bounded host batch or timer tick. Zero wait polls the host.
    ///
    /// # Errors
    /// Reports wait, dispatch or presentation failure. The session ends on error.
    pub fn pump(&mut self, wait: Duration) -> Result<NativeFlow, NativeHostError<A::Error>> {
        self.live()?;
        self.ended = true;
        let timeout = wait_duration(wait, self.application.next_tick());
        let events = self
            .surface
            .wait_events(timeout)
            .map_err(NativeHostError::Surface)?;
        admit(&events).map_err(NativeHostError::Surface)?;
        self.transition(&events)
    }

    /// Deliver a caller-owned batch without system input injection.
    ///
    /// # Errors
    /// Rejects oversized input before delivery. Application and presentation
    /// errors end the session, as does a terminal event.
    pub fn dispatch(
        &mut self,
        events: &[WindowEvent],
    ) -> Result<NativeFlow, NativeHostError<A::Error>> {
        self.live()?;
        admit(events).map_err(NativeHostError::Surface)?;
        self.ended = true;
        self.transition(events)
    }

    fn transition(
        &mut self,
        events: &[WindowEvent],
    ) -> Result<NativeFlow, NativeHostError<A::Error>> {
        match advance(&mut self.application, events, |tree| {
            self.surface.update_accessibility(tree)
        })? {
            Presentation::Destroyed => Ok(NativeFlow::Exit),
            Presentation::Close => {
                self.surface.close().map_err(NativeHostError::Surface)?;
                Ok(NativeFlow::Exit)
            }
            Presentation::Live(damage) => {
                present_damage(&mut self.surface, &self.application, damage)
                    .map_err(NativeHostError::Surface)?;
                self.ended = false;
                Ok(NativeFlow::Continue {
                    repaint: damage != Damage::Unchanged,
                })
            }
        }
    }

    pub(in crate::native) fn run(
        &mut self,
        wait: Duration,
    ) -> Result<(), NativeHostError<A::Error>> {
        while self.pump(wait)? != NativeFlow::Exit {}
        Ok(())
    }
}

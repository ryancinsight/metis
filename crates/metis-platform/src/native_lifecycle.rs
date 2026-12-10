//! Event-batch policy shared by native desktop adapters.

use std::time::Duration;

/// Result of one application event-batch transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum NativeFlow {
    /// Keep the host alive and optionally present the current framebuffer.
    Continue {
        /// Whether the application changed pixels and needs presentation.
        repaint: bool,
    },
    /// End the application session after the current batch.
    Exit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WindowLifetime {
    Live,
    CloseRequested,
    Destroyed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BatchAction {
    Continue { repaint: bool },
    Close,
    AlreadyDestroyed,
}

pub(crate) fn wait_duration(max_wait: Duration, next_tick: Option<Duration>) -> Duration {
    next_tick.map_or(max_wait, |tick| max_wait.min(tick))
}

pub(crate) fn batch_action<E, Error>(
    events: &[E],
    classify: impl Fn(&E) -> WindowLifetime,
    handle: impl FnOnce(&[E]) -> Result<NativeFlow, Error>,
) -> Result<BatchAction, Error> {
    let mut close_requested = false;
    let mut destroyed = false;
    for event in events {
        match classify(event) {
            WindowLifetime::Live => {}
            WindowLifetime::CloseRequested => close_requested = true,
            WindowLifetime::Destroyed => {
                destroyed = true;
                break;
            }
        }
    }
    // Deliver the original slice once, including a terminal or empty batch.
    // The application's typed error still takes precedence over host actions.
    let flow = handle(events)?;
    if destroyed {
        return Ok(BatchAction::AlreadyDestroyed);
    }
    match flow {
        NativeFlow::Exit => Ok(BatchAction::Close),
        NativeFlow::Continue { .. } if close_requested => Ok(BatchAction::Close),
        NativeFlow::Continue { repaint } => Ok(BatchAction::Continue { repaint }),
    }
}

#[cfg(test)]
mod tests {
    use super::{BatchAction, NativeFlow, WindowLifetime, batch_action, wait_duration};
    use std::time::Duration;

    fn as_lifetime(event: u8) -> WindowLifetime {
        match event {
            1 => WindowLifetime::CloseRequested,
            2 => WindowLifetime::Destroyed,
            _ => WindowLifetime::Live,
        }
    }

    #[test]
    fn destruction_takes_precedence_without_truncating_application_input() {
        for events in [[1, 2, 0], [2, 1, 0]] {
            assert_eq!(
                batch_action(
                    &events,
                    |&event| as_lifetime(event),
                    |received| {
                        assert_eq!(received, &events);
                        Ok::<_, ()>(NativeFlow::Exit)
                    }
                ),
                Ok(BatchAction::AlreadyDestroyed)
            );
        }
    }

    #[test]
    fn close_request_wins_over_repaint() {
        assert_eq!(
            batch_action(
                &[1],
                |&event| as_lifetime(event),
                |_| { Ok::<_, ()>(NativeFlow::Continue { repaint: true }) }
            ),
            Ok(BatchAction::Close)
        );
        assert_eq!(
            batch_action(
                &[0],
                |&event| as_lifetime(event),
                |_| Ok::<_, ()>(NativeFlow::Exit)
            ),
            Ok(BatchAction::Close)
        );
    }

    #[test]
    fn failures_in_a_terminal_batch_remain_application_errors() {
        assert_eq!(
            batch_action(
                &[2],
                |&event| as_lifetime(event),
                |_| Err("application failure")
            ),
            Err("application failure")
        );
    }

    #[test]
    fn empty_batch_can_repaint_or_remain_idle() {
        for repaint in [false, true] {
            assert_eq!(
                batch_action(
                    &[],
                    |&event| as_lifetime(event),
                    |events| {
                        assert!(events.is_empty());
                        Ok::<_, ()>(NativeFlow::Continue { repaint })
                    }
                ),
                Ok(BatchAction::Continue { repaint })
            );
        }
    }

    #[test]
    fn tick_shortens_but_never_extends_host_wait() {
        let max_wait = Duration::from_millis(200);
        let shorter = Duration::from_millis(16);
        assert_eq!(wait_duration(max_wait, None), max_wait);
        assert_eq!(wait_duration(max_wait, Some(shorter)), shorter);
        assert_eq!(wait_duration(shorter, Some(max_wait)), shorter);
        assert_eq!(
            wait_duration(max_wait, Some(Duration::ZERO)),
            Duration::ZERO
        );
    }
}

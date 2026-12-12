//! Tests for destroyed surface and application errors.

use crate::native::WindowEvent;
use crate::native::session::run_application_loop;
use crate::native::session::tests::probe::{ProbeApplication, ProbeError};
use crate::native::session::tests::recording_surface::RecordingSurface;

#[test]
fn generic_host_returns_after_destroyed_surface_without_reclosing() {
    let (surface, trace) = RecordingSurface::new([vec![WindowEvent::Destroyed]]);
    run_application_loop(
        surface,
        ProbeApplication::new(false),
        std::time::Duration::ZERO,
    )
    .expect("destroyed surface exits host");
    assert_eq!(
        trace
            .presentations
            .lock()
            .expect("presentation trace lock remains healthy")
            .len(),
        1
    );
    assert_eq!(
        trace.close_calls.load(std::sync::atomic::Ordering::SeqCst),
        0
    );
    assert!(trace.destroyed.load(std::sync::atomic::Ordering::SeqCst));
    assert_eq!(trace.drops.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[test]
fn generic_host_drops_surface_after_application_error() {
    let (surface, trace) = RecordingSurface::new([vec![WindowEvent::FocusGained]]);
    let error = run_application_loop(
        surface,
        ProbeApplication::new(true),
        std::time::Duration::ZERO,
    )
    .expect_err("application error");
    assert!(matches!(
        error,
        crate::native::NativeHostError::Application(ProbeError)
    ));
    assert_eq!(
        trace.close_calls.load(std::sync::atomic::Ordering::SeqCst),
        0
    );
    assert!(trace.destroyed.load(std::sync::atomic::Ordering::SeqCst));
    assert_eq!(trace.drops.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[test]
fn generic_host_rejects_oversized_event_batch_before_dispatch() {
    let events = vec![WindowEvent::FocusGained; crate::native::MAX_WINDOW_EVENTS + 1];
    let (surface, trace) = RecordingSurface::new([events]);
    let application = ProbeApplication::new(false);
    let observation = std::sync::Arc::clone(&application.observation);
    let error = run_application_loop(surface, application, std::time::Duration::ZERO)
        .expect_err("oversized batch");
    assert!(matches!(
        error,
        crate::native::NativeHostError::Surface(ref error)
            if error.kind() == std::io::ErrorKind::InvalidData
    ));
    assert_eq!(observation.lock().expect("probe observation").calls, 0);
    assert_eq!(trace.drops.load(std::sync::atomic::Ordering::SeqCst), 1);
}

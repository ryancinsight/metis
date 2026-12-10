//! Terminal event classification tests.

use crate::native::WindowEvent;
use crate::native::application::window_lifetime;
use crate::native_lifecycle::WindowLifetime;

#[test]
fn terminal_event_classification_is_explicit() {
    assert_eq!(
        window_lifetime(&WindowEvent::CloseRequested),
        WindowLifetime::CloseRequested
    );
    assert_eq!(
        window_lifetime(&WindowEvent::Destroyed),
        WindowLifetime::Destroyed
    );
    assert_eq!(
        window_lifetime(&WindowEvent::FocusGained),
        WindowLifetime::Live
    );
}

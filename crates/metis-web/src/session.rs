//! Browser session failure mapping at the host boundary.

mod events;
pub(crate) use events::verify_event;
use metis_frontend::FormState;
#[cfg(test)]
#[path = "session/tests.rs"]
mod exchange_tests;
use metis_ipc::client::HandshakeError;

pub(crate) fn connect_failure_state(error: HandshakeError) -> FormState {
    match error {
        HandshakeError::Local(error) => FormState::Disconnected(error),
        error => FormState::SessionFailed(error),
    }
}

/// The session dialog and calculation form share this slot. A failure
/// after dispatch retires the endpoint even if an edit hid the outcome.
/// Local encoding failures never consumed a request on the wire.
pub(crate) fn finish_exchange<C>(
    client: C,
    state: FormState,
    event: &metis_core::Result<Option<String>>,
) -> (Option<C>, FormState) {
    match (&state, event) {
        (_, Err(error)) => (None, FormState::Disconnected(error.clone())),
        (FormState::Success(_), Ok(Some(_)))
        | (FormState::Failed(_) | FormState::Rejected(_), Ok(None)) => (Some(client), state),
        (FormState::Disconnected(_) | FormState::SessionFailed(_), _) => (None, state),
        _ => (
            None,
            FormState::Disconnected(metis_core::MetisError::protocol(
                metis_core::ErrorCode::UnexpectedMessageType,
                "Calculation outcome and result event disagree",
            )),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use metis_core::error::{ErrorCode, MetisError};
    use metis_core::protocol::ErrorResponsePayload;

    #[test]
    fn remote_handshake_code_reaches_the_session_state_unchanged() {
        let rejection = ErrorResponsePayload {
            error_code: 0xffff,
            message: "test peer rejection".to_owned(),
        };
        let state = connect_failure_state(HandshakeError::Remote(rejection.clone()));
        assert_eq!(
            state,
            FormState::SessionFailed(HandshakeError::Remote(rejection))
        );
    }

    #[test]
    fn local_handshake_failure_remains_a_disconnected_state() {
        let error = MetisError::transport(ErrorCode::ConnectionClosed, "test transport");
        assert!(matches!(
            connect_failure_state(HandshakeError::Local(error)),
            FormState::Disconnected(error) if error.code == ErrorCode::ConnectionClosed
        ));
    }
}

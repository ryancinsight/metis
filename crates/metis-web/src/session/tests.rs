//! Correlation failures must retire the endpoint the fragment handler borrows.
use super::{finish_exchange, verify_event};
use metis_core::{
    ErrorCode,
    protocol::{ClinicalCalcResponsePayload, MessageType, RemoteEventPayload},
    units::{MilligramsPerHour, MillilitersPerHour},
};
use metis_frontend::FormState;
use metis_ipc::{IpcTransport, MemoryTransport};

#[test]
fn only_a_verified_result_returns_the_endpoint_to_the_shared_slot() {
    let _subscriber = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    let _case = tracing::info_span!("clinical_exchange").entered();
    let response = ClinicalCalcResponsePayload {
        audit_sequence_id: 7,
        rate_ml_hr: MillilitersPerHour::new(0.6),
        drug_rate_mg_hr: MilligramsPerHour::new(2.4),
        is_pediatric: false,
        result_signature: [0x35; 32],
    };
    let mut other = response.clone();
    other.result_signature[2] ^= 1;
    for (envelope, valid) in [
        (RemoteEventPayload::from_event(7, &response), true),
        (RemoteEventPayload::from_event(8, &response), false),
        (RemoteEventPayload::from_event(7, &other), false),
        (RemoteEventPayload::new(7, "clinical.result", [1, 2]), false),
    ] {
        let (wire, client, mut peer) = tracing::info_span!("arrange", valid).in_scope(|| {
            let (client, peer) = MemoryTransport::pair();
            (
                envelope.expect("event").encode().expect("wire"),
                client,
                peer,
            )
        });
        let (mut slot, outcome) = tracing::info_span!("act").in_scope(|| {
            let received = RemoteEventPayload::decode(&wire).expect("envelope");
            let event = verify_event(&received, &response);
            finish_exchange(client, FormState::Success(response.clone()), &event)
        });
        tracing::info_span!("assert").in_scope(|| {
            assert_eq!(slot.is_some(), valid);
            let next = peer.send_message(MessageType::HeartbeatReq, 9, b"session check");
            if valid {
                assert_eq!(outcome, FormState::Success(response.clone()));
                next.expect("live endpoint");
                let (_, body) = slot
                    .as_mut()
                    .expect("session")
                    .recv_message()
                    .expect("heartbeat");
                assert_eq!(body, b"session check");
            } else {
                assert!(matches!(outcome, FormState::Disconnected(_)));
                assert_eq!(
                    next.expect_err("endpoint dropped").code,
                    ErrorCode::ConnectionClosed
                );
            }
        });
    }
}

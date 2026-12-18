//! Verify the typed event independently of the transport and the page epoch.
use metis_core::error::{ErrorCode, MetisError};
use metis_core::protocol::{ClinicalCalcResponsePayload, RemoteEventPayload};

pub(crate) fn verify_event(
    event: &RemoteEventPayload,
    expected: &ClinicalCalcResponsePayload,
) -> metis_core::Result<Option<String>> {
    let received = event.decode_as::<ClinicalCalcResponsePayload>()?;
    if event.event_id().get() != expected.audit_sequence_id {
        return Err(MetisError::protocol(
            ErrorCode::SequenceMismatch,
            "Remote event identifier differs from its correlated response",
        ));
    }
    if &received != expected {
        return Err(MetisError::protocol(
            ErrorCode::SequenceMismatch,
            "Remote event result differs from its correlated response",
        ));
    }
    Ok(Some(format!(
        "Remote event: {} #{} (audit={} rate={:.6} ml/hr drug={:.6} mg/hr)",
        event.name(),
        event.event_id().get(),
        received.audit_sequence_id,
        received.rate_ml_hr.value(),
        received.drug_rate_mg_hr.value(),
    )))
}

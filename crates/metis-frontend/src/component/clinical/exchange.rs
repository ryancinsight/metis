//! Shared capture and response mapping. Only the host owns the client.
use super::ClinicalForm;
use crate::FormState;
use metis_core::protocol::{
    ClinicalCalcRequestPayload, ClinicalCalcResponsePayload, ErrorResponsePayload, MessageType,
};
use metis_core::{CapabilityToken, ErrorCode, MetisError, Result};

impl ClinicalForm {
    pub(crate) fn encode_request(&self, token: Option<&CapabilityToken>) -> Result<Vec<u8>> {
        let token = token.cloned().ok_or_else(|| {
            MetisError::capability(
                ErrorCode::MissingCapability,
                "Establish a session before submitting",
            )
        })?;
        let infusion = self.inputs.infusion;
        ClinicalCalcRequestPayload {
            token,
            patient_id: self.inputs.patient_id.clone(),
            weight_kg: infusion.weight_kg,
            concentration_mg_ml: infusion.concentration_mg_ml,
            target_dose_mcg_kg_min: infusion.target_dose_mcg_kg_min,
        }
        .encode()
    }
}

impl FormState {
    pub(crate) fn correlated(kind: MessageType, response: &[u8]) -> Result<Self> {
        match kind {
            MessageType::ClinicalCalcResp => {
                ClinicalCalcResponsePayload::decode(response).map(Self::Success)
            }
            MessageType::ErrorResp => ErrorResponsePayload::decode(response).map(Self::Rejected),
            other => Err(MetisError::protocol(
                ErrorCode::UnexpectedMessageType,
                format!("Unexpected response type: {other:?}"),
            )),
        }
    }
}

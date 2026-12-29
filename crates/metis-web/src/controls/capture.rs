//! Complete form capture and value-free feedback in document order.
use super::InputField;
use metis_core::error::{ErrorCode, MetisError};
use metis_frontend::{FormInputs, FormState, InfusionInputs, component::FormMessage};

#[derive(Clone, Copy, Debug)]
pub(crate) enum CaptureError {
    Weight,
    Concentration,
    Dose,
    Unreadable,
}

impl CaptureError {
    pub(crate) fn field(self) -> Option<&'static str> {
        match self {
            Self::Weight => Some(InputField::Weight.id()),
            Self::Concentration => Some(InputField::Concentration.id()),
            Self::Dose => Some(InputField::Dose.id()),
            Self::Unreadable => None,
        }
    }

    pub(crate) fn guidance(self) -> &'static str {
        match self {
            Self::Weight => "Enter a number for Weight (kg).",
            Self::Concentration => "Enter a number for Drug concentration (mg/mL).",
            Self::Dose => "Enter a number for Target dose (mcg/kg/min).",
            Self::Unreadable => "Unable to read the clinical form.",
        }
    }

    pub(crate) fn code(self) -> ErrorCode {
        match self {
            Self::Unreadable => ErrorCode::MalformedPayload,
            _ => ErrorCode::NumericInstability,
        }
    }

    pub(crate) fn outcome(self) -> FormMessage {
        let error = match self {
            Self::Unreadable => MetisError::protocol(self.code(), self.guidance()),
            _ => MetisError::clinical(self.code(), self.guidance()),
        };
        FormMessage::Outcome(FormState::Failed(error))
    }
}

/// Reading every field prevents an edit elsewhere from admitting an old
/// value for a blank numeric control. A repair reveals the next error.
pub(crate) fn capture(
    patient: String,
    weight: &str,
    concentration: &str,
    dose: &str,
) -> Result<FormInputs, CaptureError> {
    let finite = |value: &str, error| {
        value
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite())
            .ok_or(error)
    };
    Ok(FormInputs::new(
        patient,
        InfusionInputs {
            weight_kg: finite(weight, CaptureError::Weight)?,
            concentration_mg_ml: finite(concentration, CaptureError::Concentration)?,
            target_dose_mcg_kg_min: finite(dose, CaptureError::Dose)?,
        },
    ))
}

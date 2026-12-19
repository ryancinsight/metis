//! Clinical inputs and their associated outcome, shared by both hosts.
mod exchange;
use super::Component;
use crate::{FormInputs, FormState};
use metis_core::units::{
    MicrogramsPerKilogramMinute, drug_concentration_mg_per_ml, patient_mass_kg,
};

/// One clinical form. Domain validation and calculations belong to the backend.
pub struct ClinicalForm {
    inputs: FormInputs,
    state: FormState,
}

/// Typed changes to a clinical form.
#[derive(Debug, Clone, PartialEq)]
pub enum FormMessage {
    /// Replacing the capture invalidates every earlier outcome.
    Inputs(FormInputs),
    /// A session or calculation transition reported by the host.
    Outcome(FormState),
}

/// A read-only snapshot borrowed for one projection.
pub struct ClinicalView<'a> {
    /// The complete committed capture.
    pub inputs: &'a FormInputs,
    /// Current request state for that capture.
    pub state: &'a FormState,
}

impl Default for ClinicalForm {
    fn default() -> Self {
        Self {
            inputs: FormInputs::new(
                "PT-9042-ALPHA",
                patient_mass_kg(72.5),
                drug_concentration_mg_per_ml(4.0),
                MicrogramsPerKilogramMinute::new(0.5),
            ),
            state: FormState::Idle,
        }
    }
}

impl ClinicalForm {
    /// The exact captured inputs.
    #[must_use]
    pub const fn inputs(&self) -> &FormInputs {
        &self.inputs
    }

    /// Current session or calculation outcome.
    #[must_use]
    pub const fn state(&self) -> &FormState {
        &self.state
    }
}

impl Component for ClinicalForm {
    type Message = FormMessage;
    type View<'a> = ClinicalView<'a>;

    #[inline]
    fn update(&mut self, message: Self::Message) {
        match message {
            FormMessage::Inputs(inputs) => {
                self.inputs = inputs;
                self.state = FormState::Idle;
            }
            FormMessage::Outcome(state) => self.state = state,
        }
    }

    #[inline]
    fn view(&self) -> ClinicalView<'_> {
        ClinicalView {
            inputs: self.inputs(),
            state: self.state(),
        }
    }
}

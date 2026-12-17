//! Bounded edits of the authored patient identifier.
//!
//! Reject invalid suffixes before allocation or mutation. An admitted edit
//! uses [`FrontendApp::set_inputs`], which retains its new inputs on render
//! failure. Such errors propagate and terminate the native session.

use metis_core::error::{ErrorCode, MetisError, Result};
use metis_frontend::FrontendApp;
use metis_ipc::IpcTransport;
use metis_platform::native::controls::last_grapheme_start;

/// Maximum UTF-8 bytes a native patient identifier may hold.
pub(super) const MAX_PATIENT_ID_BYTES: usize = 128;

pub(super) fn append_patient_character<T: IpcTransport>(
    app: &mut FrontendApp<T>,
    patient_id: &mut String,
    character: char,
) -> Result<bool> {
    let mut encoded = [0; 4];
    let text = character.encode_utf8(&mut encoded);
    append_patient_text(app, patient_id, text)
}

pub(super) fn append_patient_text<T: IpcTransport>(
    app: &mut FrontendApp<T>,
    patient_id: &mut String,
    text: &str,
) -> Result<bool> {
    replace_patient_suffix(app, patient_id, patient_id.len(), text)
}

/// The caret is always at the end of this field. As in the native panel,
/// segment the whole prefix so paired flags and joiners retain their context.
pub(super) fn remove_patient_grapheme<T: IpcTransport>(
    app: &mut FrontendApp<T>,
    patient_id: &mut String,
) -> Result<bool> {
    let Some(start) = last_grapheme_start(patient_id) else {
        return Ok(false);
    };
    replace_patient_suffix(app, patient_id, start, "")
}

pub(super) fn set_patient_value<T: IpcTransport>(
    app: &mut FrontendApp<T>,
    patient_id: &mut String,
    value: &str,
) -> Result<bool> {
    replace_patient_suffix(app, patient_id, 0, value)
}

// The retained prefix ends at a grapheme boundary (start, end or last cluster).
// The existing identifier is valid, so only the new suffix needs scanning.
// Check by subtraction before addition to bound both allocation and copying.
fn replace_patient_suffix<T: IpcTransport>(
    app: &mut FrontendApp<T>,
    patient_id: &mut String,
    start: usize,
    text: &str,
) -> Result<bool> {
    if text.len() > MAX_PATIENT_ID_BYTES.saturating_sub(start)
        || text.chars().any(char::is_control)
        || &patient_id[start..] == text
    {
        return Ok(false);
    }
    let mut updated = String::new();
    updated.try_reserve(start + text.len()).map_err(|_| {
        MetisError::ui(
            ErrorCode::SurfaceAllocationError,
            "Patient identifier storage reservation failed",
        )
    })?;
    updated.push_str(&patient_id[..start]);
    updated.push_str(text);
    let weight = app.inputs().weight_kg;
    let concentration = app.inputs().concentration_mg_ml;
    let dose = app.inputs().target_dose_mcg_kg_min;
    app.set_inputs(&updated, weight, concentration, dose)?;
    *patient_id = updated;
    Ok(true)
}

//! Closed, byte-bounded automation language. The parent and child both validate it.

use super::{Invocation, InvocationError};
use metis_ui_lang::{MAX_SEMANTIC_ID_BYTES, MAX_SEMANTIC_TEXT_BYTES};
use serde::Deserialize;

pub(crate) const DRIVE_ROLE: &str = "--metis-native-drive";
pub(crate) const DRIVE_FRONTEND_ROLE: &str = "--metis-native-drive-frontend";

pub(crate) const WINDOW_DRIVE_ROLE: &str = "--metis-native-window-drive";
pub(crate) const WINDOW_DRIVE_FRONTEND_ROLE: &str = "--metis-native-window-drive-frontend";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Target {
    Offscreen,
    Window,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Step {
    Focus { id: String },
    Activate { id: String },
    Click { id: String },
    PressEnter { id: String },
    SetValue { id: String, value: String },
    ExpectValue { id: String, value: String },
    ExpectName { id: String, name: String },
    ExpectExpanded { id: String, expanded: bool },
}

impl Step {
    pub(crate) fn id(&self) -> &str {
        match self {
            Self::Focus { id }
            | Self::Activate { id }
            | Self::Click { id }
            | Self::PressEnter { id }
            | Self::SetValue { id, .. }
            | Self::ExpectValue { id, .. }
            | Self::ExpectName { id, .. }
            | Self::ExpectExpanded { id, .. } => id,
        }
    }
}

pub(super) fn parse(
    role: &str,
    arguments: &mut impl Iterator<Item = Result<String, InvocationError>>,
) -> Result<Invocation, InvocationError> {
    let plan = arguments.next().ok_or(InvocationError)??;
    // Limit the entire argument before decoding, so even the total number
    // of requests is bounded by the budget for one accessibility string.
    if plan.len() > MAX_SEMANTIC_TEXT_BYTES {
        return Err(InvocationError);
    }
    let steps: Vec<Step> = serde_json::from_str(&plan).map_err(|_| InvocationError)?;
    if steps.is_empty()
        || steps.iter().any(|step| {
            let id = step.id();
            id.is_empty() || id.len() > MAX_SEMANTIC_ID_BYTES || id.chars().any(char::is_control)
        })
    {
        return Err(InvocationError);
    }
    let weight = arguments.next().ok_or(InvocationError)??;
    let inputs = super::parse_inputs(weight, arguments)?;
    let target = match role {
        DRIVE_ROLE | DRIVE_FRONTEND_ROLE => Target::Offscreen,
        WINDOW_DRIVE_ROLE | WINDOW_DRIVE_FRONTEND_ROLE => Target::Window,
        _ => return Err(InvocationError),
    };
    Ok(if matches!(role, DRIVE_ROLE | WINDOW_DRIVE_ROLE) {
        Invocation::NativeDrive {
            target,
            plan,
            inputs,
        }
    } else {
        Invocation::NativeDriveFrontend {
            target,
            steps,
            inputs,
        }
    })
}

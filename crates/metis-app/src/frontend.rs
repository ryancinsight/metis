//! One headless form submission over inherited pipes; stdout is wire bytes only.
use crate::invocation::WebViewMode;
use metis_frontend::{FormState, FrontendApp, InfusionInputs};
use metis_ipc::{MemoryTransport, transport::StreamTransport};
use metis_ui_lang::{SemanticAction, SemanticNode, SemanticRole, SemanticTree};
use serde::Serialize;
use std::{
    fs,
    io::{stdin, stdout},
    path::Path,
};

pub(crate) mod native;
mod native_accessibility;
#[cfg(all(windows, feature = "webview2"))]
mod webview;
#[cfg(any(all(windows, feature = "webview2"), test))]
#[path = "frontend/webview/protocol.rs"]
mod webview_protocol;
#[cfg(any(all(windows, feature = "webview2"), test))]
#[path = "frontend/webview/scale.rs"]
mod webview_scale;

/// Runs the visible native host on supported desktop targets.
pub(crate) fn run_native(inputs: [String; 3]) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    {
        native::run(inputs)
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        drop(inputs);
        Err("native windows require Windows, macOS or Linux".into())
    }
}

/// Start only the selected embedded page. A native build embeds no page assets.
pub(crate) fn run_webview(
    page: WebViewMode,
    inputs: [String; 3],
) -> Result<(), Box<dyn std::error::Error>> {
    // The executable boundary reports distinct WebView and transport errors.
    #[cfg(all(windows, feature = "webview2"))]
    {
        webview::run(page, inputs)
    }
    #[cfg(not(all(windows, feature = "webview2")))]
    {
        drop((page, inputs));
        Err(crate::WEBVIEW_REQUIREMENT.into())
    }
}

/// Names the role arguments `WEIGHT_KG CONCENTRATION_MG_ML DOSE_MCG_KG_MIN`.
///
/// This is the only place where position decides which number is which.
fn infusion_inputs(arguments: [String; 3]) -> Result<InfusionInputs, std::num::ParseFloatError> {
    let [weight, concentration, dose] = arguments.map(|value| value.parse());
    Ok(InfusionInputs {
        weight_kg: weight?,
        concentration_mg_ml: concentration?,
        target_dose_mcg_kg_min: dose?,
    })
}

/// Writes the bounded host-neutral semantic projection for the authored form.
///
/// The capture is a native executable artifact for accessibility consumers;
/// it does not claim a screen-reader or operating-system bridge. A memory
/// transport keeps this probe independent of a backend process while the
/// presentation still runs through the production `FrontendApp` renderer.
pub(crate) fn run_semantic_capture(
    output: &Path,
    inputs: [String; 3],
) -> Result<(), Box<dyn std::error::Error>> {
    let (transport, _peer) = MemoryTransport::pair();
    let mut app = FrontendApp::new(transport, 800, 600)?;
    app.set_inputs("demo", infusion_inputs(inputs)?)?;
    let tree = app.semantic_tree()?;
    let capture = SemanticCapture::try_from(&tree)?;
    let bytes = serde_json::to_vec_pretty(&capture)?;
    fs::write(output, &bytes)?;
    eprintln!(
        "semantic_capture_path={} semantic_capture_bytes={} semantic_elements={}",
        output.display(),
        bytes.len(),
        tree.element_count
    );
    Ok(())
}

const SEMANTIC_CAPTURE_SCHEMA: u8 = 1;

#[derive(Debug, Serialize)]
struct SemanticCapture {
    schema: u8,
    element_count: usize,
    root: SemanticCaptureNode,
}

impl TryFrom<&SemanticTree> for SemanticCapture {
    type Error = std::io::Error;

    fn try_from(tree: &SemanticTree) -> Result<Self, Self::Error> {
        Ok(Self {
            schema: SEMANTIC_CAPTURE_SCHEMA,
            element_count: tree.element_count,
            root: SemanticCaptureNode::try_from(&tree.root)?,
        })
    }
}

#[derive(Debug, Serialize)]
struct SemanticCaptureNode {
    id: Option<String>,
    role: &'static str,
    name: String,
    description: Option<String>,
    value: Option<String>,
    disabled: bool,
    hidden: bool,
    expanded: Option<bool>,
    selected: Option<bool>,
    checked: Option<bool>,
    focusable: bool,
    actions: Vec<&'static str>,
    children: Vec<Self>,
}

impl TryFrom<&SemanticNode> for SemanticCaptureNode {
    type Error = std::io::Error;

    fn try_from(node: &SemanticNode) -> Result<Self, Self::Error> {
        let mut actions = Vec::new();
        actions
            .try_reserve(node.actions.len())
            .map_err(|_| std::io::Error::other("semantic action capture allocation failed"))?;
        actions.extend(node.actions.iter().copied().map(semantic_action_name));

        let mut children = Vec::new();
        children
            .try_reserve(node.children.len())
            .map_err(|_| std::io::Error::other("semantic child capture allocation failed"))?;
        for child in &node.children {
            children.push(Self::try_from(child)?);
        }

        Ok(Self {
            id: node.id.clone(),
            role: semantic_role_name(node.role),
            name: node.name.clone(),
            description: node.description.clone(),
            value: node.value.clone(),
            disabled: node.disabled,
            hidden: node.hidden,
            expanded: node.expanded,
            selected: node.selected,
            checked: node.checked,
            focusable: node.focusable,
            actions,
            children,
        })
    }
}

fn semantic_role_name(role: SemanticRole) -> &'static str {
    match role {
        SemanticRole::Application => "application",
        SemanticRole::Main => "main",
        SemanticRole::Navigation => "navigation",
        SemanticRole::Complementary => "complementary",
        SemanticRole::Group => "group",
        SemanticRole::Toolbar => "toolbar",
        SemanticRole::Menu => "menu",
        SemanticRole::MenuItem => "menuitem",
        SemanticRole::Button => "button",
        SemanticRole::Text => "text",
        SemanticRole::TextBox => "textbox",
        SemanticRole::CheckBox => "checkbox",
        SemanticRole::Radio => "radio",
        SemanticRole::Slider => "slider",
        SemanticRole::ComboBox => "combobox",
        SemanticRole::Dialog => "dialog",
        SemanticRole::Status => "status",
        SemanticRole::Table => "table",
        _ => "unknown",
    }
}

fn semantic_action_name(action: SemanticAction) -> &'static str {
    match action {
        SemanticAction::Activate => "activate",
        SemanticAction::SetValue => "set_value",
        SemanticAction::Toggle => "toggle",
        SemanticAction::AdjustValue => "adjust_value",
        SemanticAction::Open => "open",
        _ => "unknown",
    }
}

pub(crate) fn run(inputs: [String; 3]) -> Result<(), Box<dyn std::error::Error>> {
    // Binary error reporter is the non-hot type-erasure boundary.
    let transport = StreamTransport::new(stdin(), stdout());
    let mut app = FrontendApp::new(transport, 800, 600)?;
    let pid = std::process::id();
    let mut principal_id = [0; 16];
    principal_id[..4].copy_from_slice(&pid.to_be_bytes());
    app.init(pid, principal_id)?;
    app.set_inputs("demo", infusion_inputs(inputs)?)?;
    app.submit_calculation()?;
    match app.state() {
        FormState::Success(response) => eprintln!(
            "frontend_pid={pid} rate_ml_hr={} drug_rate_mg_hr={} audit_sequence={}",
            response.rate_ml_hr, response.drug_rate_mg_hr, response.audit_sequence_id
        ),
        FormState::Rejected(error) => {
            return Err(format!(
                "Backend rejected request [0x{:04X}]: {}",
                error.error_code, error.message
            )
            .into());
        }
        state => return Err(format!("Submission completed without a result: {state:?}").into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::infusion_inputs;

    #[test]
    fn role_arguments_are_named_in_usage_order() {
        let inputs = infusion_inputs(["70", "4", "0.5"].map(str::to_owned)).expect("numbers");
        assert_eq!(inputs.weight_kg.to_bits(), 70.0_f64.to_bits());
        assert_eq!(inputs.concentration_mg_ml.to_bits(), 4.0_f64.to_bits());
        assert_eq!(inputs.target_dose_mcg_kg_min.to_bits(), 0.5_f64.to_bits());
        infusion_inputs(["70", "4", "half"].map(str::to_owned)).expect_err("not a number");
    }
}

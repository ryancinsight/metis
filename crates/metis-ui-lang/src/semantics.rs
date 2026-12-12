//! Bounded semantic projection for the format-neutral UI document.
//!
//! The projection gives native and software-rendered hosts one deterministic
//! description of roles, names, states and actions. It is not an operating
//! system accessibility bridge; a host still has to translate this tree to
//! UIA, `NSAccessibility`, AT-SPI or another platform contract.

use crate::dom::{DomDocument, DomElement};
use metis_core::error::{ErrorCode, MetisError, Result};

mod refresh;
mod types;

pub use types::{
    MAX_SEMANTIC_ID_BYTES, MAX_SEMANTIC_TEXT_BYTES, SemanticAction, SemanticNode, SemanticRole,
    SemanticTree,
};

impl SemanticTree {
    /// Builds a deterministic semantic projection from a bounded DOM.
    ///
    /// IDs are checked for uniqueness before references are resolved. The
    /// parser's depth and node limits are retained for application-built DOMs
    /// so a host cannot turn semantic extraction into an unbounded traversal.
    ///
    /// # Errors
    /// Returns a UI error for duplicate IDs, unresolved ARIA references,
    /// unknown roles, malformed state values, or a semantic text/depth bound.
    pub fn from_document(document: &DomDocument) -> Result<Self> {
        refresh::project(document)
    }
}

fn role_for(element: &DomElement) -> Result<SemanticRole> {
    if let Some(role) = element.attributes.get("role") {
        return role_from_name(role);
    }
    let tag = element.tag.to_ascii_lowercase();
    Ok(match tag.as_str() {
        "screen" | "application" => SemanticRole::Application,
        "main" => SemanticRole::Main,
        "nav" => SemanticRole::Navigation,
        "aside" => SemanticRole::Complementary,
        "toolbar" => SemanticRole::Toolbar,
        "menu" => SemanticRole::Menu,
        "menuitem" => SemanticRole::MenuItem,
        "button" => SemanticRole::Button,
        "input" | "textarea" | "text-input" => SemanticRole::TextBox,
        "checkbox" => SemanticRole::CheckBox,
        "radio" => SemanticRole::Radio,
        "range" | "slider" => SemanticRole::Slider,
        "select" | "combobox" => SemanticRole::ComboBox,
        "dialog" => SemanticRole::Dialog,
        "status" | "output" => SemanticRole::Status,
        "table" | "grid" => SemanticRole::Table,
        "text" | "label" | "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => SemanticRole::Text,
        _ => SemanticRole::Group,
    })
}

fn role_from_name(value: &str) -> Result<SemanticRole> {
    match value.trim().to_ascii_lowercase().as_str() {
        "application" => Ok(SemanticRole::Application),
        "main" => Ok(SemanticRole::Main),
        "navigation" => Ok(SemanticRole::Navigation),
        "complementary" => Ok(SemanticRole::Complementary),
        "group" => Ok(SemanticRole::Group),
        "toolbar" => Ok(SemanticRole::Toolbar),
        "menu" => Ok(SemanticRole::Menu),
        "menuitem" => Ok(SemanticRole::MenuItem),
        "button" => Ok(SemanticRole::Button),
        "text" | "label" => Ok(SemanticRole::Text),
        "textbox" => Ok(SemanticRole::TextBox),
        "checkbox" => Ok(SemanticRole::CheckBox),
        "radio" => Ok(SemanticRole::Radio),
        "slider" => Ok(SemanticRole::Slider),
        "combobox" => Ok(SemanticRole::ComboBox),
        "dialog" => Ok(SemanticRole::Dialog),
        "status" => Ok(SemanticRole::Status),
        "table" | "grid" => Ok(SemanticRole::Table),
        _ => Err(markup_error(
            "Semantic role is outside the admitted vocabulary",
        )),
    }
}

fn actions_for(role: SemanticRole) -> Vec<SemanticAction> {
    match role {
        SemanticRole::Button | SemanticRole::MenuItem => vec![SemanticAction::Activate],
        SemanticRole::TextBox => vec![SemanticAction::SetValue],
        SemanticRole::CheckBox | SemanticRole::Radio => vec![SemanticAction::Toggle],
        SemanticRole::Slider => vec![SemanticAction::AdjustValue],
        SemanticRole::ComboBox => vec![SemanticAction::Open],
        _ => Vec::new(),
    }
}

/// Appends already-normalized `text`, separated by one space.
///
/// Normalized text has no leading, trailing or repeated whitespace, so the
/// joined result is normalized too.
fn append_normalized(output: &mut String, text: &str) -> Result<()> {
    if text.is_empty() {
        return Ok(());
    }
    let separator = usize::from(!output.is_empty());
    if output
        .len()
        .checked_add(separator)
        .and_then(|length| length.checked_add(text.len()))
        .is_none_or(|length| length > MAX_SEMANTIC_TEXT_BYTES)
    {
        return Err(limit_error("Semantic text exceeds its byte limit"));
    }
    if separator != 0 {
        output.push(' ');
    }
    output.push_str(text);
    Ok(())
}

fn normalize_text(value: &str) -> Result<String> {
    let mut output = String::new();
    let mut pending_space = false;
    for character in value.chars() {
        if character.is_whitespace() {
            pending_space = !output.is_empty();
            continue;
        }
        if pending_space {
            output.push(' ');
            pending_space = false;
        }
        if output.len() + character.len_utf8() > MAX_SEMANTIC_TEXT_BYTES {
            return Err(limit_error("Semantic text exceeds its byte limit"));
        }
        output.push(character);
    }
    Ok(output)
}

fn boolean_attribute(element: &DomElement, name: &str) -> Result<Option<bool>> {
    element
        .attributes
        .get(name)
        .map(|value| {
            if value.is_empty() {
                return Ok(true);
            }
            match value.trim().to_ascii_lowercase().as_str() {
                "true" | "1" => Ok(true),
                "false" | "0" => Ok(false),
                _ => Err(markup_error("Semantic boolean attribute is malformed")),
            }
        })
        .transpose()
}

fn optional_boolean(element: &DomElement, name: &str) -> Result<Option<bool>> {
    boolean_attribute(element, name)
}

fn bounded_id(id: &str) -> Result<()> {
    if id.is_empty() || id.len() > MAX_SEMANTIC_ID_BYTES || id.chars().any(char::is_whitespace) {
        return Err(markup_error(
            "Semantic IDs must be non-empty bounded tokens",
        ));
    }
    Ok(())
}

fn markup_error(message: &'static str) -> MetisError {
    MetisError::ui(ErrorCode::MalformedMarkup, message)
}

fn limit_error(message: &'static str) -> MetisError {
    MetisError::ui(ErrorCode::LayoutOverflow, message)
}

#[cfg(test)]
mod tests;

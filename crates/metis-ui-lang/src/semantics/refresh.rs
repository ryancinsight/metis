//! Rebuilding the semantic projection after an edit.
//!
//! A projection is a pure function of the document, so the previous projection
//! answers most of it: an edit changes one element, the ancestors whose content
//! aggregates it, and any element whose name references it. Everything else is
//! reused, so an edit costs memory in proportion to what it touched rather than
//! to the form it did not.
//!
//! Reuse is only sound while the tree's shape is unchanged, because a node does
//! not record the structure it came from. [`SemanticTree::refresh`] therefore
//! counts the document's elements and compares the count with the projection's,
//! and it compares each reused node's child count with the element's. A document
//! that changed shape falls back to [`SemanticTree::from_document`].

use super::{
    MAX_SEMANTIC_TEXT_BYTES, SemanticNode, SemanticRole, SemanticTree, actions_for,
    append_normalized, boolean_attribute, bounded_id, limit_error, markup_error, normalize_text,
    optional_boolean, role_for,
};
use crate::dom::{DomDocument, DomElement, DomNode};
use crate::parser::{MAX_DEPTH, MAX_NODES};
use metis_core::error::Result;
use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};

pub(super) fn project(document: &DomDocument) -> Result<SemanticTree> {
    let scan = Scan::index(document, &[], 0)?;
    Ok(SemanticTree {
        root: rebuild(&document.root, None, &scan, 1, false)?,
        element_count: scan.elements,
    })
}

impl SemanticTree {
    /// Rebuilds the projection after `changed` elements were edited.
    ///
    /// `changed` holds the authored identifiers whose text or attributes the
    /// caller changed since this projection was built. The result is the
    /// projection [`Self::from_document`] returns for `document`; the previous
    /// tree supplies every node the edit could not have affected.
    ///
    /// # Errors
    /// Returns every error [`Self::from_document`] returns, including the
    /// duplicate-identity, unresolved-reference and bound errors an edit can
    /// introduce.
    #[must_use = "the refreshed projection replaces the one it was called on"]
    pub fn refresh(self, document: &DomDocument, changed: &[String]) -> Result<Self> {
        if changed.is_empty() {
            return Ok(self);
        }
        let scan = Scan::index(document, changed, self.element_count)?;
        if scan.elements != self.element_count {
            return Self::from_document(document);
        }
        if scan.invalid.is_empty() {
            return Ok(self);
        }
        let Self {
            root,
            element_count,
        } = self;
        let root = rebuild(&document.root, Some(root), &scan, 1, false)?;
        Ok(Self {
            root,
            element_count,
        })
    }
}

/// Compute a referenced alternative at most once per target per projection.
/// A new scan never reuses cached text from a previous document.
struct Target<'a> {
    element: &'a DomElement,
    hidden: bool,
    content: OnceCell<Result<String>>,
}

/// What one edit invalidates, and what the document now holds.
#[derive(Default)]
struct Scan<'a> {
    /// Elements whose projection the edit can change: the edited elements, the
    /// elements naming them, and the ancestors whose content aggregates both.
    invalid: HashSet<*const DomElement>,
    /// Every authored identifier, for uniqueness and reference resolution.
    ids: HashMap<&'a str, Target<'a>>,
    /// Elements the document holds, compared with the projection's count.
    elements: usize,
    /// Elements and text nodes the document holds, bounded like a fresh
    /// projection bounds them.
    nodes: usize,
}

impl<'a> Scan<'a> {
    fn index(document: &'a DomDocument, changed: &[String], previous_count: usize) -> Result<Self> {
        // A refresh normally retains every element. Reserve at most one
        // identity per element and bound even a deserialized count.
        let mut scan = Self {
            ids: HashMap::with_capacity(previous_count.min(MAX_NODES)),
            ..Self::default()
        };
        let mut path = Vec::new();
        scan.element(&document.root, 1, &mut path, changed, false, false)?;
        scan.references(&document.root, &mut path)?;
        Ok(scan)
    }

    /// Indexes the identifiers and marks what `changed` invalidates.
    fn element(
        &mut self,
        element: &'a DomElement,
        depth: usize,
        path: &mut Vec<*const DomElement>,
        changed: &[String],
        inherited_hidden: bool,
        ancestor_edited: bool,
    ) -> Result<()> {
        if depth > MAX_DEPTH {
            return Err(limit_error("Semantic tree depth limit exceeded"));
        }
        self.count_node()?;
        let address = pointer(element);
        let hidden = inherited_hidden || locally_hidden(element)?;
        let mut edited = ancestor_edited;
        if let Some(id) = element.id() {
            bounded_id(id)?;
            let target = Target {
                element,
                hidden,
                content: OnceCell::new(),
            };
            if self.ids.insert(id, target).is_some() {
                return Err(markup_error("Semantic element IDs must be unique"));
            }
            if changed.iter().any(|changed| changed == id) {
                self.invalid.extend(path.iter().copied());
                edited = true;
            }
        }
        // An edit above a referenced ID can change whether its descendants
        // contribute via the hidden-target exception, even outside this branch.
        if edited {
            self.invalid.insert(address);
        }
        self.elements += 1;
        path.push(address);
        for child in &element.children {
            match child {
                DomNode::Element(child) => {
                    self.element(child, depth + 1, path, changed, hidden, edited)?;
                }
                DomNode::Text(text) => {
                    if text.len() > MAX_SEMANTIC_TEXT_BYTES {
                        return Err(limit_error("Semantic text node exceeds its byte limit"));
                    }
                    self.count_node()?;
                }
            }
        }
        path.pop();
        Ok(())
    }

    /// Resolves every reference, and marks the elements whose name or
    /// description the edit changes through one.
    fn references(
        &mut self,
        element: &'a DomElement,
        path: &mut Vec<*const DomElement>,
    ) -> Result<()> {
        for attribute in ["aria-labelledby", "aria-describedby"] {
            let Some(value) = element.attributes.get(attribute) else {
                continue;
            };
            let mut touched = false;
            for id in value.split_whitespace() {
                let Some(target) = self.ids.get(id) else {
                    return Err(markup_error(
                        "Semantic ARIA reference does not resolve to an ID",
                    ));
                };
                // The target's content also changes when one of its children
                // changes, even when the target ID is absent from the edit.
                touched |= self.invalid.contains(&pointer(target.element));
            }
            if touched {
                self.invalid.extend(path.iter().copied());
                self.invalid.insert(pointer(element));
            }
        }
        path.push(pointer(element));
        for child in &element.children {
            if let DomNode::Element(child) = child {
                self.references(child, path)?;
            }
        }
        path.pop();
        Ok(())
    }

    fn count_node(&mut self) -> Result<()> {
        self.nodes = self
            .nodes
            .checked_add(1)
            .ok_or_else(|| limit_error("Semantic source node count overflow"))?;
        if self.nodes > MAX_NODES {
            return Err(limit_error("Semantic source node limit exceeded"));
        }
        Ok(())
    }
}

/// The projection of `element`, reusing `previous` when the edit left it alone.
fn rebuild(
    element: &DomElement,
    previous: Option<SemanticNode>,
    scan: &Scan<'_>,
    depth: usize,
    inherited_hidden: bool,
) -> Result<SemanticNode> {
    if depth > MAX_DEPTH {
        return Err(limit_error("Semantic tree depth limit exceeded"));
    }
    let previous = match previous {
        Some(previous)
            if !scan.invalid.contains(&pointer(element))
                && previous.id.as_deref() == element.id()
                && previous.children.len() == element_elements(element).count() =>
        {
            return Ok(previous);
        }
        other => other,
    };
    let role = role_for(element)?;
    let hidden = inherited_hidden || locally_hidden(element)?;
    let disabled = element.attributes.contains_key("disabled")
        || boolean_attribute(element, "aria-disabled")?.unwrap_or(false);
    let mut name = String::new();
    if !hidden {
        alternative(element, scan, Source::Name(role), &mut name)?;
    }
    let description = match element.attributes.get("aria-description") {
        Some(value) => Some(normalize_text(value)?),
        None => element
            .attributes
            .get("aria-describedby")
            .map(|value| referenced_text(value, scan))
            .transpose()?,
    };
    let value = element
        .attributes
        .get("value")
        .map(|value| normalize_text(value))
        .transpose()?;
    let keyboard_shortcuts = element
        .attributes
        .get("aria-keyshortcuts")
        .map(|value| normalize_text(value))
        .transpose()?;
    let expanded = optional_boolean(element, "aria-expanded")?;
    let selected = optional_boolean(element, "aria-selected")?;
    let checked = optional_boolean(element, "aria-checked")?
        .or_else(|| element.attributes.contains_key("checked").then_some(true));
    let tabindex = element
        .attributes
        .get("tabindex")
        .map(|value| {
            value
                .parse::<i32>()
                .map_err(|_| markup_error("Semantic tabindex must be a signed decimal integer"))
        })
        .transpose()?;
    let focusable =
        !hidden && !disabled && (role.is_interactive() || tabindex.is_some_and(|value| value >= 0));
    let actions = if hidden || disabled {
        Vec::new()
    } else {
        actions_for(role)
    };
    // A descendant's projection is reusable only while the visibility it
    // inherits is the one it was built with.
    let mut previous_children = match previous {
        Some(previous) if previous.hidden == hidden => previous.children.into_iter(),
        _ => Vec::new().into_iter(),
    };
    let mut children = Vec::new();
    children
        .try_reserve(element_elements(element).count())
        .map_err(|_| limit_error("Semantic child allocation failed"))?;
    for child in element_elements(element) {
        children.push(rebuild(
            child,
            previous_children.next(),
            scan,
            depth + 1,
            hidden,
        )?);
    }
    Ok(SemanticNode {
        id: element.id().map(str::to_owned),
        role,
        name,
        description,
        value,
        keyboard_shortcuts,
        disabled,
        hidden,
        expanded,
        selected,
        checked,
        focusable,
        actions,
        children,
    })
}

/// The address of `element`, which identifies it while the document is read.
///
/// A projection is refreshed in one pass over an immutable document, so an
/// element's address is stable for the whole refresh and names it exactly.
fn pointer(element: &DomElement) -> *const DomElement {
    std::ptr::from_ref(element)
}

/// The child elements of `element`, in document order.
fn element_elements(element: &DomElement) -> impl Iterator<Item = &DomElement> {
    element.children.iter().filter_map(|child| match child {
        DomNode::Element(child) => Some(&**child),
        DomNode::Text(_) => None,
    })
}

fn locally_hidden(element: &DomElement) -> Result<bool> {
    Ok(element.attributes.contains_key("hidden")
        || boolean_attribute(element, "aria-hidden")?.unwrap_or(false))
}

#[derive(Clone, Copy)]
enum Source {
    Name(SemanticRole),
    Descendant,
    Reference { include_hidden: bool },
}

/// [Text alternative computation](https://www.w3.org/TR/accname-1.2/#computation-steps) for the admitted roles.
/// Only a direct ID reference can enter a hidden subtree. Once inside a
/// reference traversal, further labelledby edges are ignored. Thus even a
/// self-reference takes at most one ID edge and two bounded DOM descents.
fn alternative(
    element: &DomElement,
    scan: &Scan<'_>,
    source: Source,
    output: &mut String,
) -> Result<()> {
    if !matches!(source, Source::Reference { .. })
        && let Some(ids) = element.attributes.get("aria-labelledby")
        && !ids.trim().is_empty()
    {
        return append_normalized(output, &referenced_text(ids, scan)?);
    }
    if let Some(label) = element.attributes.get("aria-label")
        && !label.trim().is_empty()
    {
        return append_text(output, label);
    }
    let next = match source {
        Source::Name(role)
            if !matches!(
                role,
                SemanticRole::Text
                    | SemanticRole::Button
                    | SemanticRole::CheckBox
                    | SemanticRole::Radio
                    | SemanticRole::MenuItem
            ) =>
        {
            return Ok(());
        }
        Source::Reference { .. } => source,
        _ => Source::Descendant,
    };
    for child in &element.children {
        match child {
            DomNode::Element(child) => {
                if matches!(
                    next,
                    Source::Reference {
                        include_hidden: true
                    }
                ) || !locally_hidden(child)?
                {
                    alternative(child, scan, next, output)?;
                }
            }
            DomNode::Text(text) => append_text(output, text)?,
        }
    }
    Ok(())
}

/// Every nonempty text node is a separate part, including a text node
/// following a nested element. Delay the separator until the next scalar so
/// empty parts and trailing whitespace never consume the byte budget.
fn append_text(content: &mut String, text: &str) -> Result<()> {
    let mut space = !content.is_empty();
    for word in text.split_whitespace() {
        let added = word.len() + usize::from(space);
        if added > MAX_SEMANTIC_TEXT_BYTES - content.len() {
            return Err(limit_error("Semantic text exceeds its byte limit"));
        }
        if space {
            content.push(' ');
        }
        content.push_str(word);
        space = true;
    }
    Ok(())
}

/// The content of every element `value` references, joined by single spaces.
fn referenced_text(value: &str, scan: &Scan<'_>) -> Result<String> {
    let mut result = String::new();
    for id in value.split_whitespace() {
        let target = &scan.ids[id]; // Scan::references validated every token.
        let part = target.content.get_or_init(|| {
            let mut text = String::new();
            alternative(
                target.element,
                scan,
                Source::Reference {
                    include_hidden: target.hidden,
                },
                &mut text,
            )?;
            Ok(text)
        });
        append_normalized(&mut result, part.as_deref().map_err(Clone::clone)?)?;
    }
    Ok(result)
}

#[cfg(test)]
mod tests;

//! Public control declarations and typed notifications.
use super::{
    Slider,
    choice::{Choice, Style},
    editor::Editor,
};
use crate::Rect;

/// The command or current value of an individual control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Value {
    /// A stateless button.
    Button,
    /// State of a checkbox or switch.
    Checked(bool),
    /// Current slider value in application units.
    Level(i32),
    /// A single-line field. Read its committed content via [`Controls::text`](super::Controls::text).
    Text,
    /// Zero-based committed index of a dropdown, radio group or tab strip.
    Selection(usize),
}

/// A user activation or a changed value, delivered once per accepted input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Change {
    /// Stable application identity.
    pub id: u64,
    /// The new state, or [`Value::Button`] for an activation.
    pub value: Value,
}

#[derive(Debug, Clone)]
pub(super) enum Kind {
    Button,
    Binary { checked: bool, switch: bool },
    Slider(Slider),
    Field(Editor),
    Choice(Choice),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ButtonStyle {
    Primary,
    Section,
}

/// A single named control. IDs are stable across resizing and must be
/// unique in the panel. Zero and `u64::MAX` are unavailable as control IDs.
#[derive(Debug, Clone)]
pub struct Control {
    pub(super) id: u64,
    pub(super) label: String,
    pub(super) kind: Kind,
    pub(super) enabled: bool,
    pub(super) visible: bool,
    pub(super) button_style: ButtonStyle,
    pub(super) bounds: Rect,
    pub(super) dirty: bool,
}

impl Control {
    fn new(id: u64, label: impl Into<String>, kind: Kind) -> Self {
        Self {
            id,
            label: label.into(),
            kind,
            enabled: true,
            visible: false,
            button_style: ButtonStyle::Primary,
            bounds: Rect::default(),
            dirty: true,
        }
    }

    /// A command button, activated on click, Space or Enter.
    #[must_use]
    pub fn button(id: u64, label: impl Into<String>) -> Self {
        Self::new(id, label, Kind::Button)
    }

    /// A compact, left-aligned button for a collapsible section.
    #[must_use]
    pub fn section(id: u64, label: impl Into<String>) -> Self {
        let mut control = Self::button(id, label);
        control.button_style = ButtonStyle::Section;
        control
    }

    /// A binary choice rendered as a check mark.
    #[must_use]
    pub fn checkbox(id: u64, label: impl Into<String>, checked: bool) -> Self {
        Self::new(
            id,
            label,
            Kind::Binary {
                checked,
                switch: false,
            },
        )
    }

    /// A binary choice rendered as a sliding switch.
    #[must_use]
    pub fn switch(id: u64, label: impl Into<String>, checked: bool) -> Self {
        Self::new(
            id,
            label,
            Kind::Binary {
                checked,
                switch: true,
            },
        )
    }

    /// A bounded horizontal slider with a numeric readout.
    #[must_use]
    pub fn slider(id: u64, label: impl Into<String>, slider: Slider) -> Self {
        Self::new(id, label, Kind::Slider(slider))
    }

    /// Single-line UTF-8 input with an initial caret at the end.
    #[must_use]
    pub fn text_input(id: u64, label: impl Into<String>, initial: impl Into<String>) -> Self {
        Self::new(id, label, Kind::Field(Editor::new(initial.into())))
    }

    /// A collapsed selector. Opening it previews choices until commit or cancel.
    #[must_use]
    pub fn dropdown(
        id: u64,
        label: impl Into<String>,
        options: impl IntoIterator<Item = impl Into<String>>,
        selected: usize,
    ) -> Self {
        Self::new(
            id,
            label,
            Kind::Choice(Choice::new(Style::Dropdown, options, selected)),
        )
    }

    /// Mutually exclusive radio buttons with a single Tab stop.
    #[must_use]
    pub fn radio_group(
        id: u64,
        label: impl Into<String>,
        options: impl IntoIterator<Item = impl Into<String>>,
        selected: usize,
    ) -> Self {
        Self::new(
            id,
            label,
            Kind::Choice(Choice::new(Style::Radio, options, selected)),
        )
    }

    /// Tab strip for application-managed content. Use [`Layout::tabs`](super::Layout::tabs)
    /// to show and hide associated pages automatically.
    #[must_use]
    pub fn tabs(
        id: u64,
        label: impl Into<String>,
        options: impl IntoIterator<Item = impl Into<String>>,
        selected: usize,
    ) -> Self {
        Self::new(
            id,
            label,
            Kind::Choice(Choice::new(Style::Tabs, options, selected)),
        )
    }

    /// Start disabled. The control remains visible and skips input and focus.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }

    pub(super) fn value(&self) -> Value {
        match self.kind {
            Kind::Field(_) => Value::Text,
            Kind::Choice(ref choice) => Value::Selection(choice.selected),
            Kind::Button => Value::Button,
            Kind::Binary { checked, .. } => Value::Checked(checked),
            Kind::Slider(slider) => Value::Level(slider.value()),
        }
    }
}

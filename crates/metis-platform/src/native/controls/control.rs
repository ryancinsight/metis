//! Public control declarations and typed notifications.
use super::Slider;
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
}

/// A user activation or a changed value, delivered once per accepted input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Change {
    /// Stable application identity.
    pub id: u64,
    /// The new state, or [`Value::Button`] for an activation.
    pub value: Value,
}

#[derive(Debug, Clone, Copy)]
pub(super) enum Kind {
    Button,
    Binary { checked: bool, switch: bool },
    Slider(Slider),
}

/// A single named control. IDs are stable across resizing and must be
/// unique in the panel. Zero and `u64::MAX` are unavailable as control IDs.
#[derive(Debug, Clone)]
pub struct Control {
    pub(super) id: u64,
    pub(super) label: String,
    pub(super) kind: Kind,
    pub(super) enabled: bool,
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
            bounds: Rect::default(),
            dirty: true,
        }
    }

    /// A command button, activated on click, Space or Enter.
    #[must_use]
    pub fn button(id: u64, label: impl Into<String>) -> Self {
        Self::new(id, label, Kind::Button)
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

    /// Start disabled. The control remains visible and skips input and focus.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }

    pub(super) fn value(&self) -> Value {
        match self.kind {
            Kind::Button => Value::Button,
            Kind::Binary { checked, .. } => Value::Checked(checked),
            Kind::Slider(slider) => Value::Level(slider.value()),
        }
    }
}

//! Exact decimal drafts for the software form. Only complete captures reach IPC.

use super::{FormInputs, FrontendApp};
use crate::component::{Component, FormMessage};
use crate::presentation::format::{NUMBER_GLYPHS, write_input_number};
use metis_core::Result;
use metis_core::input::{Accelerator, Key, Modifiers};
use metis_ipc::IpcTransport;
use std::ops::Range;

/// The editable numerical controls in document order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberField {
    /// Weight in kilograms.
    Weight,
    /// Concentration in milligrams per milliliter.
    Concentration,
    /// Dose in micrograms per kilogram per minute.
    Dose,
}

impl NumberField {
    /// Every numerical control.
    pub const ALL: [Self; 3] = [Self::Weight, Self::Concentration, Self::Dose];

    /// Auxiliary buttons, paired with their editor and increment direction.
    pub const STEPS: [(&'static str, Self, bool); 6] = [
        ("weight-down", Self::Weight, false),
        ("weight-up", Self::Weight, true),
        ("conc-down", Self::Concentration, false),
        ("conc-up", Self::Concentration, true),
        ("dose-down", Self::Dose, false),
        ("dose-up", Self::Dose, true),
    ];

    /// Returns the editor and direction for an authored step button.
    #[must_use]
    pub fn from_step(id: &str) -> Option<(Self, bool)> {
        Self::STEPS
            .into_iter()
            .find(|step| step.0 == id)
            .map(|(_, field, up)| (field, up))
    }

    /// Stable authored control identifier shared by pointer and accessibility routing.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Weight => "label-weight",
            Self::Concentration => "label-conc",
            Self::Dose => "label-dose",
        }
    }

    /// Resolves a control identity without inspecting localized text.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|field| field.id() == id)
    }

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Weight => "Weight",
            Self::Concentration => "Drug Concentration",
            Self::Dose => "Target Dose",
        }
    }

    pub(crate) const fn unit(self) -> &'static str {
        match self {
            Self::Weight => "kg",
            Self::Concentration => "mg/mL",
            Self::Dose => "mcg/kg/min",
        }
    }

    pub(crate) const fn diagnostic(self) -> &'static str {
        match self {
            Self::Weight => "Enter a finite number for weight (kg)",
            Self::Concentration => "Enter a finite number for concentration (mg/mL)",
            Self::Dose => "Enter a finite number for target dose (mcg/kg/min)",
        }
    }
}

/// Byte offsets are also character offsets because all drafts are ASCII.
/// Without an explicit caret, entering a field selects its entire value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Selection {
    anchor: usize,
    caret: usize,
}

impl Selection {
    fn range(self) -> Range<usize> {
        self.anchor.min(self.caret)..self.anchor.max(self.caret)
    }
}

#[derive(Default)]
pub(crate) struct Numbers {
    text: [String; 3],
    pub(crate) selection: Option<Selection>,
    pub(crate) invalid: Option<NumberField>,
}

impl Numbers {
    /// A typed capture is already authoritative, including values supplied
    /// programmatically to test backend rejection. Do not parse it back.
    pub(crate) fn reset(&mut self, inputs: &FormInputs) -> Result<()> {
        for (out, (value, decimals)) in self.text.iter_mut().zip([
            (inputs.weight_kg, 2),
            (inputs.concentration_mg_ml, 2),
            (inputs.target_dose_mcg_kg_min, 3),
        ]) {
            out.clear();
            crate::presentation::written(write_input_number(out, value, decimals))?;
        }
        self.selection = None;
        self.invalid = None;
        Ok(())
    }

    pub(crate) fn text(&self, field: NumberField) -> &str {
        &self.text[field as usize]
    }

    fn selected(&self, field: NumberField) -> Selection {
        self.selection.unwrap_or(Selection {
            anchor: 0,
            caret: self.text(field).len(),
        })
    }

    pub(crate) fn range(&self, field: NumberField) -> Range<usize> {
        self.selected(field).range()
    }

    fn capture(&self, patient: &str) -> std::result::Result<FormInputs, NumberField> {
        let parse = |field| {
            self.text(field)
                .parse::<f64>()
                .ok()
                .filter(|n| n.is_finite())
                .ok_or(field)
        };
        Ok(FormInputs::new(
            patient,
            parse(NumberField::Weight)?,
            parse(NumberField::Concentration)?,
            parse(NumberField::Dose)?,
        ))
    }
}

impl<T: IpcTransport> FrontendApp<T> {
    /// The first draft blocking submission, in tab order.
    #[must_use]
    pub const fn invalid_number(&self) -> Option<NumberField> {
        self.numbers.invalid
    }

    /// Updates only the identifier, preserving partial numerical edits.
    ///
    /// # Errors
    /// Returns a presentation error after the capture has changed.
    pub fn set_patient_id(&mut self, patient: &str) -> Result<()> {
        let inputs = self.inputs();
        let capture = FormInputs::new(
            patient,
            inputs.weight_kg,
            inputs.concentration_mg_ml,
            inputs.target_dose_mcg_kg_min,
        );
        self.form.update(FormMessage::Inputs(capture));
        if self.focused_control() == crate::focus::INITIAL_FOCUS {
            self.composition = None;
        }
        self.render()
    }

    /// Step the displayed number in decimal units, bounded below by zero.
    /// Incomplete drafts and non-representable unit steps are left intact.
    ///
    /// # Errors
    /// Reports the same presentation errors as a typed replacement.
    pub fn step_number(&mut self, field: NumberField, up: bool) -> Result<bool> {
        if self.composition.is_some() {
            return Ok(false);
        }
        let Ok(value) = self.numbers.text(field).parse::<f64>() else {
            return Ok(false);
        };
        if !value.is_finite() || value < 0.0 {
            return Ok(false);
        }
        // Split the shortest round-trip decimal at the radix point. Adding
        // one affects only the integral part. This avoids subtractive
        // cancellation (1.2 - 1), including after exponent entry.
        let decimal = value.abs().to_string();
        let (whole, fraction) = decimal.split_once('.').unwrap_or((&decimal, ""));
        let Ok(whole) = whole.parse::<u64>() else {
            return Ok(false);
        };
        // Consecutive integers are exactly representable through 2^53.
        if whole > (1 << f64::MANTISSA_DIGITS) || (up && whole == 1 << f64::MANTISSA_DIGITS) {
            return Ok(false);
        }
        let mut next = if !up && whole == 0 {
            String::from("0")
        } else {
            let mut number = if up { whole + 1 } else { whole - 1 }.to_string();
            if !fraction.is_empty() {
                number.push('.');
                number.push_str(fraction);
            }
            number
        };
        let Ok(result) = next.parse::<f64>() else {
            return Ok(false);
        };
        if result.to_bits() == value.abs().to_bits() {
            return Ok(false);
        }
        next.clear();
        crate::presentation::written(write_input_number(&mut next, result, 0))?;
        self.set_number_text(field, &next)
    }

    /// Replaces a whole field through the same bounded edit as typing.
    ///
    /// # Errors
    /// Returns a presentation error if the new state cannot be painted.
    pub fn set_number_text(&mut self, field: NumberField, text: &str) -> Result<bool> {
        self.replace_number(field, 0..self.numbers.text(field).len(), text)
    }

    /// Commits text at the focused selection. Preedit uses `set_composition`.
    ///
    /// # Errors
    /// Returns a presentation error if the new state cannot be painted.
    pub fn insert_number_text(&mut self, text: &str) -> Result<bool> {
        let Some(field) = NumberField::from_id(self.focused_control()) else {
            return Ok(false);
        };
        if text.is_empty() {
            return Ok(false);
        }
        self.replace_number(field, self.numbers.range(field), text)
    }

    fn replace_number(
        &mut self,
        field: NumberField,
        range: Range<usize>,
        text: &str,
    ) -> Result<bool> {
        let draft = &mut self.numbers.text[field as usize];
        // Never truncate a commit, or discard a bad character in the middle
        // of a value. Keep even malformed printable drafts visible for repair.
        if text.len() > NUMBER_GLYPHS.saturating_sub(draft.len() - range.len())
            || !text.bytes().all(|b| b.is_ascii_graphic())
        {
            return Ok(false);
        }
        let changed = &draft[range.clone()] != text;
        let caret = range.start + text.len();
        if changed {
            draft.replace_range(range, text);
            match self.numbers.capture(&self.form.inputs().patient_id) {
                Ok(inputs) => {
                    self.numbers.invalid = None;
                    self.form.update(FormMessage::Inputs(inputs));
                }
                Err(field) => {
                    self.numbers.invalid = Some(field);
                    self.form
                        .update(FormMessage::Outcome(super::FormState::Idle));
                }
            }
        }
        let focused = self.focused_control() == field.id();
        if focused {
            self.numbers.selection = Some(Selection {
                anchor: caret,
                caret,
            });
            self.composition = None;
        }
        if changed || focused {
            self.render()?;
        }
        Ok(changed || focused)
    }

    /// Moves or extends the selection, selects all, or deletes in a numeric field.
    ///
    /// # Errors
    /// Returns a presentation error if the new state cannot be painted.
    pub fn number_key(&mut self, key: Accelerator) -> Result<bool> {
        let Some(field) = NumberField::from_id(self.focused_control()) else {
            return Ok(false);
        };
        if self.composition.is_some() {
            return Ok(false);
        }
        let len = self.numbers.text(field).len();
        let selection = self.numbers.selected(field);
        let range = selection.range();
        let extend = key.modifiers() == Modifiers::SHIFT;
        let left = selection.caret.saturating_sub(1);
        let right = (selection.caret + 1).min(len);
        let next = match (key.modifiers(), key.key()) {
            (Modifiers::NONE, Key::ArrowUp | Key::ArrowDown) => {
                return self.step_number(field, key.key() == Key::ArrowUp);
            }
            (Modifiers::CTRL | Modifiers::META, Key::Letter(l)) if l.byte() == b'A' => Selection {
                anchor: 0,
                caret: len,
            },
            (Modifiers::NONE | Modifiers::SHIFT, key) => {
                let caret = match key {
                    Key::Home => 0,
                    Key::End => len,
                    Key::ArrowLeft if !extend && !range.is_empty() => range.start,
                    Key::ArrowRight if !extend && !range.is_empty() => range.end,
                    Key::ArrowLeft => left,
                    Key::ArrowRight => right,
                    Key::Backspace | Key::Delete => {
                        let remove = if !range.is_empty() {
                            range
                        } else if key == Key::Backspace {
                            left..selection.caret
                        } else {
                            selection.caret..right
                        };
                        return self.replace_number(field, remove, "");
                    }
                    _ => return Ok(false),
                };
                Selection {
                    anchor: if extend { selection.anchor } else { caret },
                    caret,
                }
            }
            _ => return Ok(false),
        };
        if next == selection {
            return Ok(false);
        }
        self.numbers.selection = Some(next);
        self.render()?;
        Ok(true)
    }
}

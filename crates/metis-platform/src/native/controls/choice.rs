//! One committed index per group, with a separate optional dropdown preview.
use super::{Change, Control, Controls, Value, collection::invalid, control::Kind};
use crate::{Rect, native::MAX_ACCESSIBILITY_NODES};
use metis_core::input::Key;
use std::io;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Style {
    Dropdown,
    Radio,
    Tabs,
}

#[derive(Debug, Clone)]
pub(super) struct Choice {
    pub(super) style: Style,
    pub(super) labels: Vec<String>,
    pub(super) ids: Vec<u64>,
    pub(super) selected: usize,
    pub(super) preview: Option<usize>,
}

impl Choice {
    pub(super) fn new(
        style: Style,
        labels: impl IntoIterator<Item = impl Into<String>>,
        selected: usize,
    ) -> Self {
        Self {
            style,
            labels: labels
                .into_iter()
                .take(MAX_ACCESSIBILITY_NODES)
                .map(Into::into)
                .collect(),
            ids: Vec::new(),
            selected,
            preview: None,
        }
    }

    pub(super) fn exposed(&self) -> bool {
        self.style != Style::Dropdown || self.preview.is_some()
    }
}

impl Control {
    pub(super) fn choice(&self) -> Option<&Choice> {
        if let Kind::Choice(choice) = &self.kind {
            Some(choice)
        } else {
            None
        }
    }

    pub(super) fn dismiss(&mut self) -> bool {
        match &mut self.kind {
            Kind::Choice(c) => c.preview.take().is_some(),
            Kind::Field(field) => field.preedit.take().is_some(),
            _ => false,
        }
    }
}

impl Controls {
    /// Currently committed option, including on an inactive page.
    #[must_use]
    pub fn selected_label(&self, id: u64) -> Option<&str> {
        let choice = self.rows[self.index(id)?].choice()?;
        Some(&choice.labels[choice.selected])
    }

    /// Whether a dropdown has a pending selection. Other controls return `None`.
    #[must_use]
    pub fn is_expanded(&self, id: u64) -> Option<bool> {
        let choice = self.rows[self.index(id)?].choice()?;
        (choice.style == Style::Dropdown).then_some(choice.preview.is_some())
    }

    /// Stable accessibility identity for an option, even while collapsed.
    #[must_use]
    pub fn option_id(&self, id: u64, index: usize) -> Option<u64> {
        self.rows[self.index(id)?].choice()?.ids.get(index).copied()
    }

    /// Client rectangle of a displayed option. Collapsed or hidden options have none.
    #[must_use]
    pub fn option_bounds(&self, id: u64, index: usize) -> Option<Rect> {
        let row = &self.rows[self.index(id)?];
        if !row.visible {
            return None;
        }
        row.choice()?.rect(row.bounds, self.unit, index)
    }

    /// Set a committed selection without firing a callback. Closes an open dropdown.
    ///
    /// # Errors
    /// Rejects a missing group or an option index outside its list.
    pub fn set_selected(&mut self, id: u64, index: usize) -> io::Result<()> {
        let i = self.require(id)?;
        let choice = self.rows[i]
            .choice()
            .ok_or_else(|| invalid("expected a choice group"))?;
        if index >= choice.labels.len() {
            return Err(invalid("option outside choice group"));
        }
        self.select(i, index);
        Ok(())
    }

    pub(super) fn select(&mut self, i: usize, index: usize) -> Option<Change> {
        let row = &mut self.rows[i];
        let Kind::Choice(choice) = &mut row.kind else {
            return None;
        };
        let changed = choice.selected != index;
        let closed = choice.preview.take().is_some();
        let reflow = row.visible && (closed || (changed && choice.style == Style::Tabs));
        choice.selected = index;
        let change = changed.then_some(Change {
            id: row.id,
            value: Value::Selection(index),
        });
        if changed || closed {
            self.changed(i);
        }
        if reflow {
            self.layout(self.viewport);
        }
        change
    }

    pub(super) fn preview(&mut self, i: usize, index: usize) {
        let Kind::Choice(choice) = &mut self.rows[i].kind else {
            return;
        };
        if choice.style != Style::Dropdown || choice.preview == Some(index) {
            return;
        }
        let opening = choice.preview.replace(index).is_none();
        self.changed(i);
        if opening {
            self.layout(self.viewport);
        }
    }

    pub(super) fn choice_key(&mut self, i: usize, key: Key, repeated: bool) -> Option<Change> {
        let choice = self.rows[i].choice()?;
        let n = choice.labels.len();
        let current = choice.preview.unwrap_or(choice.selected);
        let dropdown = choice.style == Style::Dropdown;
        let index = match key {
            Key::Home => 0,
            Key::End => n - 1,
            Key::ArrowLeft | Key::ArrowUp => (current + n - 1) % n,
            Key::ArrowRight | Key::ArrowDown => (current + 1) % n,
            Key::Space | Key::Enter if dropdown && !repeated => {
                if choice.preview.is_some() {
                    return self.select(i, current);
                }
                current
            }
            _ => return None,
        };
        let change = if dropdown {
            self.preview(i, index);
            None
        } else {
            self.select(i, index)
        };
        self.reveal();
        change
    }
}

//! Project and route the same bounded control identities used for painting.
use super::{
    Change, Controls,
    choice::{Choice, Style},
    collection::ROOT,
    control::Kind,
    editor::valid_line,
};
use crate::native::{
    AccessibilityAction as Action, AccessibilityActionRequest, AccessibilityNode,
    AccessibilityRole as Role, AccessibilityTree,
};
use std::io;

impl Choice {
    fn project(
        &self,
        node: &mut AccessibilityNode,
        enabled: bool,
        nodes: &mut Vec<AccessibilityNode>,
    ) -> io::Result<()> {
        node.set_value(Some(self.labels[self.selected].clone()))?;
        if self.style == Style::Dropdown {
            node.set_expanded(Some(self.exposed()));
        }
        if !self.exposed() {
            return Ok(());
        }
        node.set_children(self.ids.clone())?;
        let role = match self.style {
            Style::Dropdown => Role::MenuItem,
            Style::Radio => Role::Radio,
            Style::Tabs => Role::Button,
        };
        for (index, (&id, label)) in self.ids.iter().zip(&self.labels).enumerate() {
            let mut child = AccessibilityNode::new(id, role, label)?;
            child.set_disabled(!enabled);
            child.set_focusable(enabled);
            if enabled {
                child.add_action(Action::Activate);
            }
            if self.style == Style::Radio {
                child.set_checked(Some(index == self.selected));
            } else {
                child.set_selected(Some(index == self.selected));
            }
            nodes.push(child);
        }
        Ok(())
    }
}

impl Controls {
    pub(super) fn tree(&self) -> io::Result<AccessibilityTree> {
        let mut nodes = Vec::with_capacity(self.rows.len() + 1);
        let mut root = AccessibilityNode::new(ROOT, Role::Application, &self.title)?;
        let visible = self.rows.iter().filter(|row| row.visible);
        root.set_children(visible.clone().map(|row| row.id).collect())?;
        nodes.push(root);
        let mut focus = self.focused().unwrap_or(ROOT);
        for row in visible {
            let (role, action) = match &row.kind {
                Kind::Button => (Role::Button, Some(Action::Activate)),
                Kind::Binary { .. } => (Role::CheckBox, Some(Action::Toggle)),
                Kind::Slider(_) => (Role::Slider, Some(Action::AdjustValue)),
                Kind::Field(_) => (Role::TextInput, Some(Action::SetValue)),
                Kind::Choice(c) => match c.style {
                    Style::Radio => (Role::Group, None),
                    Style::Tabs => (Role::Navigation, None),
                    Style::Dropdown => (Role::ComboBox, Some(Action::Open)),
                },
            };
            let mut node = AccessibilityNode::new(row.id, role, &row.label)?;
            node.set_disabled(!row.enabled);
            node.set_focusable(row.enabled);
            if row.enabled
                && let Some(action) = action
            {
                node.add_action(action);
                if action == Action::Open {
                    // AXPress and AT-SPI's default action enter via Click.
                    node.add_action(Action::Activate);
                }
            }
            match &row.kind {
                Kind::Binary { checked, .. } => node.set_checked(Some(*checked)),
                Kind::Slider(slider) => node.set_value(Some(slider.value().to_string()))?,
                Kind::Button => {}
                Kind::Field(field) => node.set_value(Some(field.text.clone()))?,
                Kind::Choice(choice) => {
                    if focus == row.id && choice.exposed() {
                        focus = choice.ids[choice.preview.unwrap_or(choice.selected)];
                    }
                    choice.project(&mut node, row.enabled, &mut nodes)?;
                }
            }
            nodes.push(node);
        }
        AccessibilityTree::from_nodes(ROOT, focus, nodes)
    }

    fn assist_option(&mut self, request: &AccessibilityActionRequest) -> Option<Change> {
        if request.value.is_some()
            || request.delta.is_some()
            || !matches!(request.action, Action::Activate | Action::Focus)
        {
            return None;
        }
        let (i, index) = self.rows.iter().enumerate().find_map(|(i, row)| {
            let c = row.choice()?;
            if !row.enabled || !row.visible || !c.exposed() {
                return None;
            }
            c.ids
                .iter()
                .position(|&id| id == request.target_node)
                .map(|index| (i, index))
        })?;
        self.cancel();
        self.focus_on(Some(i));
        let change =
            if request.action == Action::Focus && self.rows[i].choice()?.style == Style::Dropdown {
                self.preview(i, index);
                None
            } else {
                // Radio buttons and tabs follow focus just as they do on arrow keys.
                self.select(i, index)
            };
        self.reveal();
        change
    }

    pub(super) fn assist(&mut self, request: &AccessibilityActionRequest) -> Option<Change> {
        let Some(i) = self.index(request.target_node) else {
            return self.assist_option(request);
        };
        let row = &self.rows[i];
        if !row.enabled || !row.visible {
            return None;
        }
        // Admit the entire request before changing focus or canceling a press.
        // The Windows provider maps both Expand and Collapse to Open, and
        // decodes Click for a checkbox as Activate.
        let action = match (request.action, &row.kind) {
            (Action::Activate, Kind::Choice(c)) if c.style == Style::Dropdown => Action::Open,
            (other, _) => other,
        };
        let accepted = match (action, request.delta, request.value.as_deref(), &row.kind) {
            (Action::Focus, None, None, _)
            | (Action::Activate, None, None, Kind::Binary { .. } | Kind::Button)
            | (Action::Toggle, None, None, Kind::Binary { .. }) => true,
            (Action::SetValue, None, Some(s), Kind::Field(_)) => valid_line(s),
            (Action::AdjustValue, Some(delta), None, Kind::Slider(_)) => delta != 0,
            (Action::Open, None, None, Kind::Choice(c)) => c.style == Style::Dropdown,
            _ => false,
        };
        if !accepted {
            return None;
        }
        self.cancel();
        self.focus_on(Some(i));
        self.reveal();
        match action {
            Action::Activate | Action::Toggle => self.activate(i),
            Action::AdjustValue => {
                let Kind::Slider(slider) = self.rows[i].kind else {
                    unreachable!("validated slider")
                };
                self.level(i, slider.adjust(request.delta?))
            }
            Action::SetValue => self.replace_line(i, request.value.as_deref()?),
            Action::Open => {
                let c = self.rows[i].choice()?;
                if c.exposed() {
                    self.dismiss(i);
                } else {
                    self.preview(i, c.selected);
                }
                None
            }
            _ => None,
        }
    }
}

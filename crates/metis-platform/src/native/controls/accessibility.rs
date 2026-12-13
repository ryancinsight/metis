//! Project and route the same bounded control identities used for painting.
use super::{Change, Controls, collection::ROOT, control::Kind};
use crate::native::{
    AccessibilityAction as Action, AccessibilityActionRequest, AccessibilityNode,
    AccessibilityRole as Role, AccessibilityTree,
};
use std::io;

impl Controls {
    pub(super) fn tree(&self) -> io::Result<AccessibilityTree> {
        let mut nodes = Vec::with_capacity(self.rows.len() + 1);
        let mut root = AccessibilityNode::new(ROOT, Role::Application, &self.title)?;
        root.set_children(self.rows.iter().map(|row| row.id).collect())?;
        nodes.push(root);
        for row in &self.rows {
            let (role, action) = match row.kind {
                Kind::Button => (Role::Button, Action::Activate),
                Kind::Binary { .. } => (Role::CheckBox, Action::Toggle),
                Kind::Slider(_) => (Role::Slider, Action::AdjustValue),
            };
            let mut node = AccessibilityNode::new(row.id, role, &row.label)?;
            node.set_disabled(!row.enabled);
            node.set_focusable(row.enabled);
            if row.enabled {
                node.add_action(action);
            }
            match row.kind {
                Kind::Binary { checked, .. } => node.set_checked(Some(checked)),
                Kind::Slider(slider) => node.set_value(Some(slider.value().to_string()))?,
                Kind::Button => {}
            }
            nodes.push(node);
        }
        AccessibilityTree::from_nodes(ROOT, self.focused().unwrap_or(ROOT), nodes)
    }

    pub(super) fn assist(&mut self, request: &AccessibilityActionRequest) -> Option<Change> {
        let i = self.index(request.target_node)?;
        let row = &self.rows[i];
        if !row.enabled || request.value.is_some() {
            return None;
        }
        // The Windows provider decodes the Click action for a checkbox
        // as Activate. The portable action also admits Toggle directly.
        let level = match (request.action, request.delta, row.kind) {
            (Action::Focus, None, _)
            | (Action::Activate, None, Kind::Binary { .. } | Kind::Button)
            | (Action::Toggle, None, Kind::Binary { .. }) => None,
            (Action::AdjustValue, Some(delta), Kind::Slider(slider)) if delta != 0 => {
                Some(slider.adjust(delta))
            }
            _ => return None,
        };
        self.cancel();
        self.focus_on(Some(i));
        self.reveal();
        match level {
            None if request.action == Action::Focus => None,
            Some(level) => self.level(i, level),
            None => self.activate(i),
        }
    }
}

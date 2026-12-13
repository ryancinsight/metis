//! Compile declarations once, retaining each page's independent control state.
use super::super::{
    Control,
    collection::{ROOT, invalid, valid_name},
    control::Kind,
    editor::valid_line,
};
use crate::native::MAX_ACCESSIBILITY_NODES;
use std::{collections::HashSet, io};

/// A reusable declaration. Cloning creates independent state. All controls
/// across all pages must have unique IDs within each constructed panel.
#[derive(Debug, Clone)]
pub struct Layout(Node);

#[derive(Debug, Clone)]
enum Node {
    Item(Control),
    Grid(usize, Vec<Layout>),
    Pages(Control, Vec<Layout>),
}

impl From<Control> for Layout {
    fn from(control: Control) -> Self {
        Self(Node::Item(control))
    }
}

impl Layout {
    /// Stack cells vertically in declaration order.
    #[must_use]
    pub fn column(items: impl IntoIterator<Item = impl Into<Self>>) -> Self {
        Self::grid(1, items)
    }

    /// Place cells side by side, wrapping as the window narrows.
    #[must_use]
    pub fn row(items: impl IntoIterator<Item = impl Into<Self>>) -> Self {
        Self::grid(usize::MAX, items)
    }

    /// Arrange up to `columns` equally sized cells per band, in row-major order.
    #[must_use]
    pub fn grid(columns: usize, items: impl IntoIterator<Item = impl Into<Self>>) -> Self {
        let children: Vec<_> = items
            .into_iter()
            .take(MAX_ACCESSIBILITY_NODES)
            .map(Into::into)
            .collect();
        Self(Node::Grid(columns.min(children.len()), children))
    }

    /// Bind a strip to named pages. Switching pages retains committed values.
    #[must_use]
    pub fn tabs(
        id: u64,
        label: impl Into<String>,
        pages: impl IntoIterator<Item = (impl Into<String>, Self)>,
        selected: usize,
    ) -> Self {
        let (labels, pages): (Vec<_>, Vec<_>) =
            pages.into_iter().take(MAX_ACCESSIBILITY_NODES).unzip();
        Self(Node::Pages(
            Control::tabs(id, label, labels, selected),
            pages,
        ))
    }

    pub(in super::super) fn compile(self) -> io::Result<(Plan, Vec<Control>)> {
        let mut rows = Vec::new();
        let plan = self.resolve(&mut rows, 0)?;
        let mut ids = HashSet::with_capacity(rows.len());
        let mut remaining = MAX_ACCESSIBILITY_NODES - 1 - rows.len();
        for row in &rows {
            if matches!(row.id, 0 | ROOT) || !ids.insert(row.id) || !valid_name(&row.label) {
                return Err(invalid("invalid control identity or name"));
            }
            match &row.kind {
                Kind::Field(field) if !valid_line(&field.text) => {
                    return Err(invalid("invalid initial text"));
                }
                Kind::Choice(choice) => {
                    remaining = remaining
                        .checked_sub(choice.labels.len())
                        .ok_or_else(|| invalid("too many option nodes"))?;
                    if choice.selected >= choice.labels.len()
                        || !choice.labels.iter().all(|s| valid_name(s))
                    {
                        return Err(invalid("invalid option name or selection"));
                    }
                }
                _ => {}
            }
        }
        // Allocate once after reserving every caller ID, including inactive pages.
        let mut free = (1..ROOT).rev().filter(|id| !ids.contains(id));
        for row in &mut rows {
            if let Kind::Choice(choice) = &mut row.kind {
                choice.ids = free.by_ref().take(choice.labels.len()).collect();
            }
        }
        Ok((plan, rows))
    }

    fn resolve(self, rows: &mut Vec<Control>, depth: usize) -> io::Result<Plan> {
        if depth > 32 || rows.len() >= MAX_ACCESSIBILITY_NODES - 1 {
            return Err(invalid("layout nesting or node limit exceeded"));
        }
        let index = rows.len();
        match self.0 {
            Node::Item(control) => {
                rows.push(control);
                Ok(Plan::Item(index))
            }
            Node::Grid(0, _) => Err(invalid("a grid needs cells and a positive column count")),
            Node::Grid(columns, children) => {
                let plans = children
                    .into_iter()
                    .map(|cell| cell.resolve(rows, depth + 1))
                    .collect::<io::Result<_>>()?;
                Ok(Plan::Grid(columns, plans))
            }
            Node::Pages(strip, pages) => {
                rows.push(strip);
                let plans = pages
                    .into_iter()
                    .map(|page| page.resolve(rows, depth + 1))
                    .collect::<io::Result<_>>()?;
                Ok(Plan::Pages(index, plans))
            }
        }
    }
}

pub(in super::super) enum Plan {
    Item(usize),
    Grid(usize, Vec<Plan>),
    Pages(usize, Vec<Plan>),
}

//! Ordered ownership, checked model writes and visual invalidation.
use super::{
    Control, ControlTheme, Layout, Value, control::Kind, editor::valid_line, layout::Plan,
};
use crate::Rect;
use std::io;

pub(super) const ROOT: u64 = u64::MAX;

pub(super) fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

pub(super) fn valid_name(name: &str) -> bool {
    valid_line(name) && !name.trim().is_empty()
}

/// State of a panel's controls. A change callback may edit dependent values
/// here without firing additional callbacks. Immutable queries return `None`
/// for a missing identity.
pub struct Controls {
    pub(super) title: String,
    pub(super) rows: Vec<Control>,
    pub(super) plan: Plan,
    pub(super) pressed_option: Option<usize>,
    pub(super) focus: Option<usize>,
    pub(super) hover: Option<usize>,
    pub(super) pointer: Option<(i32, i32)>,
    pub(super) pending: std::ops::Range<usize>,
    pub(super) capture: Option<usize>,
    pub(super) theme: ControlTheme,
    pub(super) dpi: u32,
    pub(super) unit: i32,
    pub(super) viewport: Rect,
    pub(super) header: Rect,
    pub(super) scroll: i32,
    pub(super) max_scroll: i32,
    pub(super) ordered: bool,
    pub(super) full: bool,
    pub(super) semantic: bool,
}

impl Controls {
    pub(super) fn new(title: String, layout: Layout, theme: ControlTheme) -> io::Result<Self> {
        if !valid_name(&title) {
            return Err(invalid("invalid panel title"));
        }
        theme.validate()?;
        let unit = Self::scaled_unit(theme.metrics.base_unit, 96)?;
        let (plan, rows) = layout.compile()?;
        Ok(Self {
            title,
            rows,
            plan,
            pressed_option: None,
            focus: None,
            hover: None,
            pointer: None,
            pending: 0..0,
            capture: None,
            theme,
            dpi: 96,
            unit,
            viewport: Rect::default(),
            header: Rect::default(),
            scroll: 0,
            max_scroll: 0,
            ordered: false,
            full: true,
            semantic: true,
        })
    }

    /// Active visual palette and layout density configuration.
    #[must_use]
    pub fn theme(&self) -> &ControlTheme {
        &self.theme
    }

    /// Replace the visual palette and layout density, reflowing and invalidating the frame.
    ///
    /// # Errors
    /// Rejects invalid metrics or a base unit whose scaled heading exceeds the font size limit.
    pub fn set_theme(&mut self, theme: ControlTheme) -> io::Result<()> {
        theme.validate()?;
        let unit = Self::scaled_unit(theme.metrics.base_unit, self.dpi)?;
        self.theme = theme;
        self.unit = unit;
        self.layout(self.viewport);
        Ok(())
    }

    pub(super) fn index(&self, id: u64) -> Option<usize> {
        self.rows.iter().position(|row| row.id == id)
    }

    pub(super) fn require(&self, id: u64) -> io::Result<usize> {
        self.index(id).ok_or_else(|| invalid("unknown control"))
    }

    /// Current command or state.
    #[must_use]
    pub fn value(&self, id: u64) -> Option<Value> {
        self.index(id).map(|i| self.rows[i].value())
    }

    /// Configured enablement, retained even while a page is hidden.
    #[must_use]
    pub fn is_enabled(&self, id: u64) -> Option<bool> {
        self.index(id).map(|i| self.rows[i].enabled)
    }

    /// Identity of the currently focused control.
    #[must_use]
    pub fn focused(&self) -> Option<u64> {
        self.focus.map(|i| self.rows[i].id)
    }

    /// Row rectangle in client pixels, including any part outside the viewport.
    #[must_use]
    pub fn bounds(&self, id: u64) -> Option<Rect> {
        self.index(id)
            .filter(|&i| self.rows[i].visible)
            .map(|i| self.rows[i].bounds)
    }

    /// Slider track in device pixels. Its first and last columns correspond
    /// to the extrema. Returns `None` for other controls or a collapsed track.
    #[must_use]
    pub fn track(&self, id: u64) -> Option<Rect> {
        self.index(id).and_then(|i| self.rows[i].track(self.unit))
    }

    /// Set enablement, releasing focus and capture if the owner is disabled.
    ///
    /// # Errors
    /// Rejects an unknown ID.
    pub fn set_enabled(&mut self, id: u64, enabled: bool) -> io::Result<()> {
        let i = self.require(id)?;
        if self.rows[i].enabled != enabled {
            self.rows[i].enabled = enabled;
            if !enabled {
                if self.focus == Some(i) {
                    self.focus_on(None);
                }
                if self.hover == Some(i) {
                    self.hover = None;
                }
                if self.capture == Some(i) {
                    self.cancel();
                }
            }
            self.changed(i);
        }
        Ok(())
    }

    /// Set the state of a checkbox or switch, including a disabled one.
    ///
    /// # Errors
    /// Rejects a missing or non-binary control.
    pub fn set_checked(&mut self, id: u64, checked: bool) -> io::Result<()> {
        let i = self.require(id)?;
        let Kind::Binary {
            checked: current, ..
        } = &mut self.rows[i].kind
        else {
            return Err(invalid("expected a checkbox or switch"));
        };
        if *current != checked {
            *current = checked;
            self.changed(i);
        }
        Ok(())
    }

    /// Set a slider without rounding or clamping.
    ///
    /// # Errors
    /// Rejects a missing slider or a value outside its selectable steps.
    pub fn set_level(&mut self, id: u64, value: i32) -> io::Result<()> {
        let i = self.require(id)?;
        let Kind::Slider(slider) = &mut self.rows[i].kind else {
            return Err(invalid("expected a slider"));
        };
        if !slider.admits(value) {
            return Err(invalid("off-grid slider value"));
        }
        if slider.value() != value {
            slider.set(value);
            self.changed(i);
        }
        Ok(())
    }

    pub(super) fn changed(&mut self, i: usize) {
        self.mark(Some(i));
        self.semantic = true;
    }

    pub(super) fn mark(&mut self, index: Option<usize>) {
        if let Some(i) = index {
            self.rows[i].dirty = true;
            self.pending = if self.pending.is_empty() {
                i..i + 1
            } else {
                self.pending.start.min(i)..self.pending.end.max(i + 1)
            };
        }
    }
}

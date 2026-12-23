//! Keyboard focus ring painted over the laid-out form.

use super::theme::ThemePalette;
use crate::app::{FrontendApp, NumberField};
use metis_core::{ErrorCode, MetisError, Result};
use metis_ipc::IpcTransport;
use metis_platform::rasterizer::CornerRadius;
use metis_platform::{Rect, whole_pixels};
use metis_ui_lang::{DisplayCommand, DisplayList};

/// Ring stroke width in authored pixels; display scaling never rounds a
/// positive extent to zero, so the ring stays visible at every scale.
const RING_WIDTH: i32 = 2;
/// Authored gap between the control's border box and the ring, so the ring
/// stays distinct from the control's own fill and border.
const RING_GAP: i32 = 2;

impl<T: IpcTransport> FrontendApp<T> {
    /// Derive the selection underline or insertion caret from the precise
    /// font, origin and text run used to paint this number, including DPI.
    fn append_number_selection(&self, display: &mut DisplayList, field: NumberField) -> Result<()> {
        let Some(bounds) = display.element_rect(field.id()) else {
            return Ok(());
        };
        let range = self.numbers.range(field);
        let prefix = field.label().len() + ": ".len();
        for command in display.commands() {
            let DisplayCommand::DrawText { text, x, y, style } = command else {
                continue;
            };
            if !bounds.contains(*x, *y) || !text.starts_with(field.label()) {
                continue;
            }
            let edge = |offset| -> Result<i32> {
                let part = text.get(..prefix + offset).ok_or_else(ring_overflow)?;
                x.checked_add(whole_pixels(style.advance(part))?)
                    .ok_or_else(ring_overflow)
            };
            let left = edge(range.start)?;
            let right = edge(range.end)?;
            let bottom = y
                .checked_add(whole_pixels(style.line_height())? - 1)
                .ok_or_else(ring_overflow)?;
            let top = if range.is_empty() { *y } else { bottom };
            return display.append_line(
                (left, top),
                (right, bottom),
                ThemePalette::focus_color(self.effective_theme()),
            );
        }
        Ok(())
    }

    /// Appends the focus ring around the focused control when focus is
    /// visible and the control is laid out.
    ///
    /// The ring follows the control's corner rounding, grown by its offset,
    /// and paints after the document so nothing covers it.
    pub(super) fn append_focus_overlays(&self, display: &mut DisplayList) -> Result<()> {
        if let Some(field) = NumberField::from_id(self.focused_control()) {
            self.append_number_selection(display, field)?;
        }
        if !self.focus_visible() {
            return Ok(());
        }
        let Some(control) = display.element_rect(self.focused_control()) else {
            return Ok(());
        };
        let width = self.display_scale.scale_extent(RING_WIDTH)?;
        let reach = width + self.display_scale.scale_extent(RING_GAP)?;
        let grow = |value: i32, by: i32| value.checked_add(by).ok_or_else(ring_overflow);
        let span = reach.checked_mul(2).ok_or_else(ring_overflow)?;
        let ring = Rect::new(
            grow(control.x, -reach)?,
            grow(control.y, -reach)?,
            grow(control.width, span)?,
            grow(control.height, span)?,
        );
        let authored_radius = self
            .doc
            .find_element_by_id(self.focused_control())
            .map_or(0, |element| element.computed_style.border_radius);
        let radius = grow(self.display_scale.scale_extent(authored_radius)?, reach)?;
        display.append_border(
            ring,
            width,
            CornerRadius::clamped(radius, ring),
            ThemePalette::focus_color(self.effective_theme()),
        )
    }
}

fn ring_overflow() -> MetisError {
    MetisError::ui(
        ErrorCode::LayoutOverflow,
        "Focus ring exceeds the layout coordinate range",
    )
}

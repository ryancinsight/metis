//! The device region a display list changes relative to the one painted
//! before it.
//!
//! A pixel's value depends only on the commands covering it, in painter
//! order. When two lists have the same length, every pixel outside the paint
//! bounds of the commands that differ is covered by identical commands and
//! keeps its value, so repainting both lists' bounds of those commands, with
//! every command clipped to that region, reproduces a full repaint.

use super::display::{DisplayCommand, DisplayList};
use metis_platform::framebuffer::{Damage, Rect};
use metis_platform::rasterizer::polyline_extent;

impl DisplayCommand {
    /// A conservative bound on every device pixel this command can change.
    ///
    /// This is the single definition of a command's paint extent: damage
    /// classification and a paint-time recolor both report it, so a transition
    /// claims exactly the area a full repaint would dirty.
    pub(super) fn paint_damage(&self) -> Damage {
        let bounds = match self {
            Self::ElementRect { .. } => None,
            Self::DrawShadow { rect, shadow, .. } => Some(shadow.extent(*rect)),
            Self::FillRect { rect, .. }
            | Self::FillGradient { rect, .. }
            | Self::DrawBorder { rect, .. } => Some(*rect),
            Self::DrawLine { start, end, .. } => {
                // Line endpoints are inclusive. Even the difference of
                // two i32 coordinates plus one fits in i64.
                let span = |a: i32, b: i32| i32::try_from(i64::from(a.abs_diff(b)) + 1);
                let (Ok(w), Ok(h)) = (span(start.0, end.0), span(start.1, end.1)) else {
                    return Damage::Full;
                };
                Some(Rect::new(start.0.min(end.0), start.1.min(end.1), w, h))
            }
            Self::DrawPolyline {
                points,
                width,
                join,
                ..
            } => polyline_extent(points, *width, *join),
            Self::DrawText { text, x, y, style } => style.extent(*x, *y, text),
            Self::DrawImage { placement } => Some(placement.destination()),
        };
        let Some(rect) = bounds else {
            return Damage::Unchanged;
        };
        // Expanded extents saturate before reaching the display list.
        // At the limit we cannot distinguish an exact span from truncation.
        if (rect.width == i32::MAX || rect.height == i32::MAX)
            && matches!(
                self,
                Self::DrawShadow { .. } | Self::DrawPolyline { .. } | Self::DrawText { .. }
            )
        {
            return Damage::Full;
        }
        Damage::Region(rect)
    }
}

impl DisplayList {
    /// The region repainting `self` over `surface` showing `painted` must
    /// cover.
    ///
    /// Once the changed commands cover the whole surface the answer is
    /// [`Damage::Full`] and the remaining commands are not examined, so a
    /// change that recolors everything costs no more to classify than the
    /// first command that covers the surface.
    ///
    /// # Examples
    ///
    /// ```
    /// use metis_platform::framebuffer::Damage;
    /// use metis_platform::rasterizer::CornerRadius;
    /// use metis_ui_lang::{Color, DisplayCommand, DisplayList, Rect};
    ///
    /// let fill = |x, color| DisplayCommand::FillRect {
    ///     rect: Rect::new(x, 0, 10, 10),
    ///     radius: CornerRadius::SQUARE,
    ///     color,
    /// };
    /// let surface = Rect::new(0, 0, 40, 10);
    /// let painted = DisplayList::from_commands(vec![fill(0, Color::BLACK), fill(20, Color::BLACK)]);
    /// let next = DisplayList::from_commands(vec![fill(0, Color::BLACK), fill(20, Color::WHITE)]);
    /// assert_eq!(next.damage_since(&painted, surface), Damage::Region(Rect::new(20, 0, 10, 10)));
    /// assert_eq!(painted.damage_since(&painted, surface), Damage::Unchanged);
    /// let recolored = DisplayList::from_commands(vec![fill(0, Color::WHITE), fill(20, Color::WHITE)]);
    /// assert_eq!(recolored.damage_since(&painted, Rect::new(0, 0, 10, 10)), Damage::Full);
    /// ```
    #[must_use]
    pub fn damage_since(&self, painted: &Self, surface: Rect) -> Damage {
        if self.commands.len() != painted.commands.len() {
            return Damage::Full;
        }
        let mut damage = Damage::Unchanged;
        for (next, before) in self.commands.iter().zip(&painted.commands) {
            if next == before {
                continue;
            }
            for command in [next, before] {
                let change = command.paint_damage();
                if matches!(change, Damage::Region(r) if r.width <= 0 || r.height <= 0) {
                    continue;
                }
                damage = damage.merge(change);
                if damage == Damage::Full
                    || matches!(damage, Damage::Region(r) if r.covers(surface))
                {
                    return Damage::Full;
                }
            }
        }
        damage
    }
}

#[cfg(test)]
#[path = "damage_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "damage_limits.rs"]
mod limits;

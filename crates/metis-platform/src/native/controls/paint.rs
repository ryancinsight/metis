//! Opaque row replacements. The row clip also bounds glyph overhang and focus ink.
use super::{
    Control, ControlPalette, ControlTheme, Controls,
    control::{ButtonStyle, Kind},
};
use crate::{
    Color, Damage, Framebuffer, Rect, draw_rect_outline, fill_rect,
    rasterizer::CornerRadius,
    typeface::{GlyphWeight, TextSize, TextStyle, draw_text},
    whole_pixels,
};
use std::io;

mod choice;
mod field;
mod indicator;

fn fill(fb: &mut Framebuffer, bounds: Rect, radius: i32, color: Color) {
    fill_rect(fb, bounds, CornerRadius::clamped(radius, bounds), color);
}

fn outline(fb: &mut Framebuffer, bounds: Rect, radius: i32, width: i32, color: Color) {
    draw_rect_outline(
        fb,
        bounds,
        width.max(1),
        CornerRadius::clamped(radius, bounds),
        color,
    );
}

fn style(color: Color, px: i32) -> TextStyle {
    let size = TextSize::new(f64::from(px)).expect("validated scale and positive text size");
    TextStyle::new(color, size)
}

fn label(
    fb: &mut Framebuffer,
    bounds: Rect,
    text: &str,
    style: TextStyle,
    center: bool,
) -> io::Result<()> {
    if bounds.width <= 0 {
        return Ok(());
    }
    let x = if center {
        let width = whole_pixels(style.advance(text)).map_err(io::Error::other)?;
        bounds.x + (bounds.width - width).max(0) / 2
    } else {
        bounds.x
    };
    let top = style
        .centered_line_box_top(bounds)
        .map_err(io::Error::other)?;
    fb.render_clipped(bounds, |fb| draw_text(fb, x, top, text, style));
    Ok(())
}

impl Controls {
    pub(super) fn paint(&mut self, frame: &mut Framebuffer) -> io::Result<Damage> {
        let theme = &self.theme;
        let mut damage = Damage::Unchanged;
        if self.full {
            frame.clear(theme.palette.paper);
            label(
                frame,
                self.header,
                &self.title,
                style(theme.palette.ink, 3 * self.unit).with_weight(GlyphWeight::Bold),
                false,
            )?;
            damage = Damage::Full;
            self.pending = 0..self.rows.len();
        }
        for i in std::mem::take(&mut self.pending) {
            let row = &mut self.rows[i];
            if !row.visible || (!self.full && !row.dirty) {
                continue;
            }
            row.dirty = false;
            let bounds = row.bounds;
            if bounds.y >= self.viewport.height || bounds.y + bounds.height <= 0 {
                continue;
            }
            if let Kind::Field(field) = &mut row.kind {
                field.follow(bounds, self.unit, theme.palette.ink);
            }
            let hovered = self.hover == Some(i);
            let pressed =
                self.capture == Some(i) && (hovered || matches!(row.kind, Kind::Slider(_)));
            frame.render_clipped(bounds, |frame| {
                row.paint(
                    frame,
                    self.unit,
                    theme,
                    RowState {
                        focused: self.focus == Some(i),
                        hovered,
                        pressed,
                    },
                )
            })?;
            damage = damage.merge(Damage::Region(bounds));
        }
        self.full = false;
        Ok(damage)
    }
}

#[derive(Clone, Copy)]
struct RowState {
    focused: bool,
    hovered: bool,
    pressed: bool,
}

fn surface_color(
    palette: &ControlPalette,
    button: bool,
    section: bool,
    enabled: bool,
    state: RowState,
) -> Color {
    match (button, section, enabled, state.pressed, state.hovered) {
        (true, false, false, ..) => palette.button_disabled,
        (true, false, _, true, _) => palette.button_pressed,
        (true, false, .., true) => palette.button_hovered,
        (true, false, ..) => palette.button,
        (true, true, false, ..) => palette.section_disabled,
        (true, true, _, true, _) => palette.section_pressed,
        (true, true, .., true) => palette.section_hovered,
        (true, true, ..) => palette.section,
        (false, _, false, ..) => palette.surface_disabled,
        (false, _, _, true, _) => palette.surface_pressed,
        (false, .., true) => palette.surface_hovered,
        (false, ..) => palette.surface,
    }
}

impl Control {
    fn paint_border(
        &self,
        fb: &mut Framebuffer,
        u: i32,
        radius: i32,
        palette: &ControlPalette,
        focused: bool,
    ) {
        let button = matches!(self.kind, Kind::Button);
        let section = button && self.button_style == ButtonStyle::Section;
        if focused {
            let color = if button && !section {
                // An inset ring touches the changing button fill. Put paper
                // behind one additional grid-scaled stroke so both edges of
                // the ring meet the same surround, even on hover or press.
                let width = (u / 3).max(1);
                outline(fb, self.bounds, radius, 2 * width, palette.paper);
                palette.button_focus
            } else {
                palette.accent
            };
            outline(fb, self.bounds, radius, u / 3, color);
        } else {
            let draw_outline = if !button || section {
                self.enabled || palette.outline_disabled
            } else {
                palette.outline_buttons && (self.enabled || palette.outline_disabled)
            };
            if draw_outline {
                outline(fb, self.bounds, radius, u / 8, palette.edge);
            }
        }
    }

    fn paint(
        &self,
        fb: &mut Framebuffer,
        u: i32,
        theme: &ControlTheme,
        state: RowState,
    ) -> io::Result<()> {
        let palette = &theme.palette;
        let b = self.bounds;
        fb.clear(palette.paper);
        let button = matches!(self.kind, Kind::Button);
        let section = button && self.button_style == ButtonStyle::Section;
        let base = surface_color(palette, button, section, self.enabled, state);
        let radius = theme.metrics.corner_radius(u);
        fill(fb, b, radius, base);
        let ink = if self.enabled {
            palette.ink
        } else {
            palette.dim
        };
        let tint = if self.enabled {
            palette.accent
        } else {
            palette.dim
        };
        let text = style(ink, 2 * u);
        let left = b.x + 2 * u;
        if matches!(self.kind, Kind::Field(_) | Kind::Choice(_))
            && !self
                .choice()
                .is_some_and(|c| c.style == super::choice::Style::Tabs)
        {
            let caption = style(palette.dim, 7 * u / 4).with_weight(GlyphWeight::Bold);
            label(
                fb,
                Rect::new(left, b.y + u, b.width - 4 * u, 4 * u),
                &self.label,
                caption,
                false,
            )?;
        }
        match self.kind {
            Kind::Field(ref editor) => editor.paint(fb, b, u, text, palette, state.focused)?,
            Kind::Choice(ref choice) => choice.paint(fb, b, u, text, tint, palette)?,
            Kind::Button => {
                let label_bounds = Rect::new(left, b.y, b.width - 4 * u, b.height);
                if section {
                    label(
                        fb,
                        label_bounds,
                        &self.label,
                        text.with_weight(GlyphWeight::Bold),
                        false,
                    )?;
                } else {
                    let button_ink = if self.enabled {
                        palette.button_ink
                    } else {
                        palette.button_ink_disabled
                    };
                    let button_text = if palette.button_bold {
                        style(button_ink, 2 * u).with_weight(GlyphWeight::Bold)
                    } else {
                        style(button_ink, 2 * u)
                    };
                    label(fb, label_bounds, &self.label, button_text, true)?;
                }
            }
            Kind::Binary { checked, switch } => {
                let size = 3 * u;
                let width = if switch { 5 * u } else { size };
                let rect = Rect::new(b.x + b.width - 2 * u - width, b.y + 2 * u, width, size);
                let content = Rect::new(left, b.y, rect.x - left - u, b.height);
                label(fb, content, &self.label, text, false)?;
                if switch {
                    indicator::switch(fb, rect, checked, tint, palette);
                } else {
                    indicator::checkbox(fb, rect, checked, tint, palette)?;
                }
            }
            Kind::Slider(slider) => {
                let value = slider.value().to_string();
                let readout = style(tint, 2 * u).with_weight(GlyphWeight::Bold);
                let width = whole_pixels(readout.advance(&value)).map_err(io::Error::other)?;
                let x = b.x + b.width - 2 * u - width;
                label(
                    fb,
                    Rect::new(left, b.y, x - left - u, 6 * u),
                    &self.label,
                    text,
                    false,
                )?;
                label(fb, Rect::new(x, b.y, width, 6 * u), &value, readout, false)?;
                if let Some(track) = self.track(u) {
                    indicator::slider(fb, track, slider, tint, palette);
                }
            }
        }
        self.paint_border(fb, u, radius, palette, state.focused);
        Ok(())
    }
}

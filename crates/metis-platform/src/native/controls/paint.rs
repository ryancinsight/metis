//! Opaque row replacements. The row clip also bounds glyph overhang and focus ink.
use super::{
    Control, Controls,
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

const PAPER: Color = Color::rgb(240, 244, 249);
const INK: Color = Color::rgb(25, 38, 61);
const DIM: Color = Color::rgb(106, 119, 139);
const ACCENT: Color = Color::rgb(29, 84, 203);
const EDGE: Color = Color::rgb(210, 220, 233);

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
        let mut damage = Damage::Unchanged;
        if self.full {
            frame.clear(PAPER);
            label(
                frame,
                self.header,
                &self.title,
                style(INK, 3 * self.unit).with_weight(GlyphWeight::Bold),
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
                field.follow(bounds, self.unit);
            }
            let hovered = self.hover == Some(i);
            let pressed =
                self.capture == Some(i) && (hovered || matches!(row.kind, Kind::Slider(_)));
            frame.render_clipped(bounds, |frame| {
                row.paint(frame, self.unit, self.focus == Some(i), hovered, pressed)
            })?;
            damage = damage.merge(Damage::Region(bounds));
        }
        self.full = false;
        Ok(damage)
    }
}

impl Control {
    fn paint(
        &self,
        fb: &mut Framebuffer,
        u: i32,
        focused: bool,
        hovered: bool,
        pressed: bool,
    ) -> io::Result<()> {
        let b = self.bounds;
        fb.clear(PAPER);
        let button = matches!(self.kind, Kind::Button);
        let section = button && self.button_style == ButtonStyle::Section;
        let solid_button = button && !section;
        let base = match (solid_button, self.enabled, pressed, hovered) {
            (true, false, ..) => DIM,
            (true, _, true, _) => Color::rgb(19, 52, 134),
            (true, .., true) => Color::rgb(22, 69, 179),
            (true, ..) => ACCENT,
            (false, false, ..) => Color::rgb(232, 237, 243),
            (false, _, true, _) => Color::rgb(222, 234, 255),
            (false, .., true) => Color::rgb(246, 250, 255),
            (false, ..) => Color::WHITE,
        };
        let radius = u * 3 / 2;
        fill(fb, b, radius, base);
        let ink = if self.enabled { INK } else { DIM };
        let tint = if self.enabled { ACCENT } else { DIM };
        let text = style(ink, 2 * u);
        let left = b.x + 2 * u;
        if matches!(self.kind, Kind::Field(_) | Kind::Choice(_))
            && !self
                .choice()
                .is_some_and(|c| c.style == super::choice::Style::Tabs)
        {
            let caption = style(DIM, 7 * u / 4).with_weight(GlyphWeight::Bold);
            label(
                fb,
                Rect::new(left, b.y + u, b.width - 4 * u, 4 * u),
                &self.label,
                caption,
                false,
            )?;
        }
        match self.kind {
            Kind::Field(ref editor) => editor.paint(fb, b, u, text, focused)?,
            Kind::Choice(ref choice) => choice.paint(fb, b, u, text, tint)?,
            Kind::Button => {
                if section {
                    label(
                        fb,
                        Rect::new(left, b.y, b.width - 4 * u, b.height),
                        &self.label,
                        text.with_weight(GlyphWeight::Bold),
                        false,
                    )?;
                } else {
                    label(
                        fb,
                        b,
                        &self.label,
                        style(Color::WHITE, 2 * u).with_weight(GlyphWeight::Bold),
                        true,
                    )?;
                }
            }
            Kind::Binary { checked, switch } => {
                let size = 3 * u;
                let width = if switch { 5 * u } else { size };
                let rect = Rect::new(b.x + b.width - 2 * u - width, b.y + 2 * u, width, size);
                let content = Rect::new(left, b.y, rect.x - left - u, b.height);
                label(fb, content, &self.label, text, false)?;
                if switch {
                    indicator::switch(fb, rect, checked, tint);
                } else {
                    indicator::checkbox(fb, rect, checked, tint)?;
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
                    indicator::slider(fb, track, slider, tint);
                }
            }
        }
        if focused {
            let color = if button && !section {
                Color::rgb(7, 25, 66)
            } else {
                ACCENT
            };
            outline(fb, b, radius, u / 3, color);
        } else if !button || section {
            outline(fb, b, radius, u / 8, EDGE);
        }
        Ok(())
    }
}

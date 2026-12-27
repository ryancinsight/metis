//! Option ink uses the same client rectangles as hit tests and automation.
use super::{fill, label, outline, style};
use crate::{
    Color, Framebuffer, LineCap, LineJoin, Rect, StrokeWidth, draw_polyline,
    native::controls::{
        ControlPalette,
        choice::{Choice, Style},
    },
    typeface::{GlyphWeight, TextStyle},
};
use std::io;

impl Choice {
    fn dropdown_value(
        &self,
        fb: &mut Framebuffer,
        bounds: Rect,
        unit: i32,
        font: TextStyle,
        tint: Color,
    ) -> io::Result<()> {
        let value = Rect::new(
            bounds.x + 2 * unit,
            bounds.y + 4 * unit,
            bounds.width - 8 * unit,
            5 * unit,
        );
        label(fb, value, &self.labels[self.selected], font, false)?;
        let x = bounds.x + bounds.width - 4 * unit;
        let y = value.y + value.height / 2;
        let rise = if self.exposed() { -unit } else { unit };
        let width = u32::try_from((unit / 3).max(1)).expect("positive stroke");
        draw_polyline(
            fb,
            &[
                (x - unit, y - rise / 2),
                (x, y + rise / 2),
                (x + unit, y - rise / 2),
            ],
            StrokeWidth::new(width).map_err(io::Error::other)?,
            LineCap::Round,
            LineJoin::Round,
            tint,
        );
        Ok(())
    }

    pub(super) fn paint(
        &self,
        fb: &mut Framebuffer,
        bounds: Rect,
        unit: i32,
        font: TextStyle,
        tint: Color,
        palette: &ControlPalette,
    ) -> io::Result<()> {
        if self.style == Style::Dropdown {
            self.dropdown_value(fb, bounds, unit, font, tint)?;
            if !self.exposed() {
                return Ok(());
            }
            fill(
                fb,
                Rect::new(
                    bounds.x + unit,
                    bounds.y + 10 * unit - 1,
                    bounds.width - 2 * unit,
                    1,
                ),
                0,
                palette.edge,
            );
        }
        let clip = fb.clip().rect();
        for (index, text) in self.labels.iter().enumerate() {
            let rect = self.rect(bounds, unit, index).expect("exposed option");
            if rect.y >= clip.y + clip.height {
                break;
            }
            if rect.y + rect.height <= clip.y {
                continue;
            }
            let selected = self.selected == index;
            let x = rect.x;
            let y = rect.y;
            let cell_width = rect.width;
            let cell_height = rect.height;
            match self.style {
                Style::Radio => {
                    radio_indicator(fb, rect, unit, selected, tint, palette.dim);
                    label(
                        fb,
                        Rect::new(x + 7 * unit, y, cell_width - 9 * unit, cell_height),
                        text,
                        font,
                        false,
                    )?;
                }
                Style::Dropdown => {
                    if self.preview == Some(index) {
                        fill(
                            fb,
                            Rect::new(x + unit, y, cell_width - 2 * unit, cell_height),
                            unit,
                            palette.choice_preview,
                        );
                    }
                    let ink = if selected {
                        style(tint, 2 * unit).with_weight(GlyphWeight::Bold)
                    } else {
                        font
                    };
                    label(
                        fb,
                        Rect::new(x + 2 * unit, y, cell_width - 4 * unit, cell_height),
                        text,
                        ink,
                        false,
                    )?;
                }
                Style::Tabs => {
                    let pad = (unit / 2).min(cell_width / 2);
                    let cell = Rect::new(
                        x + pad,
                        y + pad,
                        cell_width - 2 * pad,
                        cell_height - 2 * pad,
                    );
                    if selected {
                        fill(fb, cell, unit, tint);
                    }
                    let ink = if selected {
                        style(palette.surface, 2 * unit).with_weight(GlyphWeight::Bold)
                    } else {
                        font
                    };
                    label(
                        fb,
                        Rect::new(cell.x + unit, y, cell.width - 2 * unit, cell_height),
                        text,
                        ink,
                        true,
                    )?;
                }
            }
        }
        Ok(())
    }
}

fn radio_indicator(
    fb: &mut Framebuffer,
    rect: Rect,
    unit: i32,
    selected: bool,
    tint: Color,
    dim: Color,
) {
    let ring = Rect::new(rect.x + 2 * unit, rect.y + unit, 3 * unit, 3 * unit);
    outline(
        fb,
        ring,
        3 * unit / 2,
        unit / 4,
        if selected { tint } else { dim },
    );
    if selected {
        let inset = 3 * unit / 4;
        let size = 3 * unit - 2 * inset;
        fill(
            fb,
            Rect::new(ring.x + inset, ring.y + inset, size, size),
            size / 2,
            tint,
        );
    }
}

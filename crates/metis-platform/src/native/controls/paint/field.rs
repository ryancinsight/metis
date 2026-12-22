//! Horizontal text viewport shared by caret, selection, preedit and pointer placement.
use super::{fill, style};
use crate::{
    Color, Framebuffer, Rect,
    native::controls::{ControlPalette, Controls, control::Kind, editor::Editor},
    typeface::{TextStyle, draw_text},
    whole_pixels,
};
use std::{borrow::Cow, io};
use unicode_segmentation::UnicodeSegmentation;

fn inset(b: Rect, u: i32) -> Rect {
    Rect::new(b.x + 2 * u, b.y + 4 * u, (b.width - 4 * u).max(0), 5 * u)
}

fn advance(font: TextStyle, line: &str) -> i32 {
    // At most 4096 glyphs at a size of 682px, using the bounded embedded face.
    whole_pixels(font.advance(line)).expect("validated field length and scale")
}

// Keep the current viewport whenever the caret remains visible. Re-anchoring
// it at the right edge on every click would change the index under a still pointer.
fn offset(previous: i32, b: Rect, u: i32, font: TextStyle, line: &str, caret: i32) -> i32 {
    let available = (b.width - (u / 4).max(1)).max(0);
    let start = previous.clamp((caret - available).max(0), caret);
    if start == 0 || caret - start == available {
        start
    } else {
        start.min((advance(font, line) - available).max(0))
    }
}

impl Controls {
    pub(in crate::native::controls) fn position_field(
        &mut self,
        i: usize,
        x: i32,
        extend: bool,
    ) -> bool {
        let ink = self.theme.palette.ink;
        let row = &mut self.rows[i];
        let Kind::Field(field) = &mut row.kind else {
            return false;
        };
        let font = style(ink, 2 * self.unit);
        let bounds = inset(row.bounds, self.unit);
        field.follow(row.bounds, self.unit, ink);
        let mut pen = f64::from(bounds.x - field.offset);
        let mut at = field.text.len();
        for (byte, cluster) in field.text.grapheme_indices(true) {
            let width = font.advance(cluster);
            if f64::from(x) < pen + width / 2.0 {
                at = byte;
                break;
            }
            pen += width;
        }
        field.position(at, extend);
        self.mark(Some(i));
        true
    }
}

impl Editor {
    pub(super) fn follow(&mut self, bounds: Rect, u: i32, ink: Color) {
        let font = style(ink, 2 * u);
        let caret = advance(font, &self.text[..self.cursor]);
        self.offset = offset(self.offset, inset(bounds, u), u, font, &self.text, caret);
    }

    pub(super) fn paint(
        &self,
        fb: &mut Framebuffer,
        bounds: Rect,
        u: i32,
        font: TextStyle,
        palette: &ControlPalette,
        focused: bool,
    ) -> io::Result<()> {
        let b = inset(bounds, u);
        if b.width == 0 {
            return Ok(());
        }
        let mut range = self.selection();
        // Starting a composition has no visible replacement yet.
        let preview = self.preedit.as_deref().filter(|text| !text.is_empty());
        let (line, cursor) = if let Some(preedit) = preview {
            let mut line = self.text.clone();
            line.replace_range(range.clone(), preedit);
            range.end = range.start + preedit.len();
            (Cow::Owned(line), range.end)
        } else {
            (Cow::Borrowed(self.text.as_str()), self.cursor)
        };
        let caret = advance(font, &line[..cursor]);
        // Only the preview viewport is temporary. Cancel restores the exact scroll.
        let x = b.x
            - if preview.is_some() {
                offset(self.offset, b, u, font, &line, caret)
            } else {
                self.offset
            };
        let top = font.centered_line_box_top(b).map_err(io::Error::other)?;
        fb.render_clipped(b, |fb| {
            if focused && !range.is_empty() {
                let left = advance(font, &line[..range.start]);
                let right = advance(font, &line[..range.end]);
                if preview.is_some() {
                    fill(
                        fb,
                        Rect::new(x + left, b.y + 4 * u, right - left, (u / 4).max(1)),
                        0,
                        palette.accent,
                    );
                } else {
                    fill(
                        fb,
                        Rect::new(x + left, b.y + u, right - left, 3 * u),
                        u / 4,
                        palette.field_selection,
                    );
                }
            }
            draw_text(fb, x, top, &line, font);
            if focused {
                fill(
                    fb,
                    Rect::new(x + caret, b.y + u, (u / 4).max(1), 3 * u),
                    0,
                    palette.accent,
                );
            }
        });
        Ok(())
    }
}

//! Binary indicators and slider rail.
use super::{fill, outline};
use crate::{
    Color, Framebuffer, LineCap, LineJoin, Rect, StrokeWidth, draw_polyline,
    native::controls::{ControlPalette, Slider},
};
use std::io;

pub(super) fn switch(
    fb: &mut Framebuffer,
    b: Rect,
    on: bool,
    tint: Color,
    palette: &ControlPalette,
) {
    let inset = (b.height / 8).max(1);
    let diameter = b.height - 2 * inset;
    let offset = if on { b.width - b.height } else { 0 };
    fill(fb, b, b.height / 2, if on { tint } else { palette.dim });
    fill(
        fb,
        Rect::new(b.x + inset + offset, b.y + inset, diameter, diameter),
        diameter / 2,
        palette.surface,
    );
}

pub(super) fn checkbox(
    fb: &mut Framebuffer,
    b: Rect,
    on: bool,
    tint: Color,
    palette: &ControlPalette,
) -> io::Result<()> {
    let side = b.width;
    if on {
        fill(fb, b, side / 4, tint);
        let point = |x: i32, y: i32| (b.x + side * x / 12, b.y + side * y / 12);
        let width = u32::try_from((side / 8).max(1)).expect("positive indicator width");
        draw_polyline(
            fb,
            &[point(3, 6), point(5, 8), point(9, 4)],
            StrokeWidth::new(width).map_err(io::Error::other)?,
            LineCap::Round,
            LineJoin::Round,
            palette.surface,
        );
    } else {
        outline(fb, b, side / 4, side / 12, palette.dim);
    }
    Ok(())
}

pub(super) fn slider(
    fb: &mut Framebuffer,
    track: Rect,
    value: Slider,
    tint: Color,
    palette: &ControlPalette,
) {
    let span = u32::try_from(track.width - 1).expect("positive track");
    let x = track.x + i32::try_from(value.offset(span)).expect("within track");
    let y = track.y + track.height / 2;
    let radius = track.height / 8;
    let rail = Rect::new(track.x, y - radius, track.width, radius * 2);
    fill(fb, rail, radius, palette.edge);
    fill(
        fb,
        Rect {
            width: x - track.x + 1,
            ..rail
        },
        radius,
        tint,
    );
    let r = track.height / 4;
    let thumb = Rect::new(x - r, y - r, 2 * r, 2 * r);
    fill(fb, thumb, r, palette.surface);
    outline(fb, thumb, r, r / 2, tint);
}

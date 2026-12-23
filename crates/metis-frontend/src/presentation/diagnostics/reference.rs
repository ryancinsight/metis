//! Unconditional software redraw and an independent blend for solid layers.
use super::super::render::BACKDROP;
use metis_platform::{Color, Framebuffer};
use metis_ui_lang::{DisplayList, LayoutViewport};

/// Callers compute a new layout from the document. Start with a new surface
/// and unconditional clear so a cached list, clip, or damage decision cannot
/// also decide which reference pixels get painted.
pub(in crate::presentation) fn draw(list: &DisplayList, viewport: LayoutViewport) -> Framebuffer {
    let mut fresh = Framebuffer::new(
        u32::try_from(viewport.width()).expect("width"),
        u32::try_from(viewport.height()).expect("height"),
    )
    .expect("fresh surface");
    fresh.clear(BACKDROP);
    list.render_to(&mut fresh);
    fresh
}

/// Opaque destination, straight channels. The denominator 255 is odd, so
/// nearest is unique and adding 127 before integer division rounds exactly.
pub(super) fn over(src: Color, dst: Color) -> Color {
    assert_eq!(dst.a, 255);
    let a = u16::from(src.a);
    let channel = |s, d| {
        let weighted = u16::from(s) * a + u16::from(d) * (255 - a);
        u8::try_from((weighted + 127) / 255).expect("convex combination")
    };
    Color::rgb(
        channel(src.r, dst.r),
        channel(src.g, dst.g),
        channel(src.b, dst.b),
    )
}

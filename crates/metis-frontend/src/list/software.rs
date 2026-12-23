//! Software viewport projection, including partial first and final rows.
use super::{Frame, Row};
use metis_core::{ErrorCode, MetisError};
use metis_platform::{Framebuffer, Rect};

impl<K: Ord + Clone, B> Frame<'_, K, B> {
    /// Paint at the framebuffer origin, one logical pixel per pixel. Each
    /// raster operation is clipped to its row, viewport and enclosing damage.
    /// Callbacks must keep the surface in place and avoid whole-buffer writes
    /// via [`Framebuffer::pixels_mut`].
    /// Paint the background separately to erase vacated space.
    ///
    /// # Errors
    /// Rejects a viewport taller than the framebuffer before drawing.
    ///
    /// # Panics
    /// If `draw` panics or an internal coordinate exceeds its construction bounds.
    pub fn paint(
        &self,
        fb: &mut Framebuffer,
        mut draw: impl FnMut(&mut Framebuffer, Row<'_, K, B>, Rect),
    ) -> metis_core::Result<()> {
        if self.height() > fb.height() {
            return Err(MetisError::ui(
                ErrorCode::LayoutOverflow,
                "List viewport exceeds the surface",
            ));
        }
        let coordinate =
            |x| i32::try_from(x).expect("framebuffer dimensions fit signed coordinates");
        let width = coordinate(fb.width());
        let bounds = Rect::new(0, 0, width, coordinate(self.height()));
        fb.render_clipped(bounds, |surface| {
            for row in self.rows() {
                // The first top is greater than -MAX_ITEM_EXTENT. Every
                // other top is inside this framebuffer.
                let top = i32::try_from(row.top).expect("intersecting row");
                let rect = Rect::new(0, top, width, coordinate(row.extent));
                surface.render_clipped(rect, |target| draw(target, row, rect));
            }
        });
        Ok(())
    }
}

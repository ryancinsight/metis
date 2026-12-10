//! Transfer visible framebuffer pixels into persistent presenter storage.

use super::{Clip, Damage, Framebuffer};
use metis_core::error::{ErrorCode, MetisError, Result};

impl Framebuffer {
    /// Required bytes for a tightly packed, top-to-bottom RGBA8 copy.
    #[must_use]
    pub fn rgba8_byte_count(&self) -> usize {
        size_of_val(self.pixels())
    }

    /// Writes a tightly packed copy of the full frame without allocating.
    ///
    /// Channel order and alpha match [`Self::write_rgba8`]. Any suffix after
    /// the last pixel is untouched.
    ///
    /// # Errors
    ///
    /// Returns an error without writing if fewer than [`Self::rgba8_byte_count`]
    /// bytes are available.
    pub fn write_rgba8_tight(&self, bytes: &mut [u8]) -> Result<()> {
        let packed = bytes
            .get_mut(..self.rgba8_byte_count())
            .ok_or_else(layout_error)?;
        write_pixels(self.pixels(), packed);
        Ok(())
    }

    /// Writes top-to-bottom, straight (unpremultiplied) RGBA8 bytes into a
    /// caller-owned backing plane without allocating.
    ///
    /// Each destination row starts `bytes_per_row` bytes after the previous
    /// one, with at least four bytes per pixel. Bytes between rows and after
    /// the final pixel are never modified. Only pixels within `damage`,
    /// clipped to the framebuffer, are replaced; the rendering clip does not
    /// restrict presentation. A new or resized backing needs [`Damage::Full`]
    /// before the first regional update.
    ///
    /// # Errors
    ///
    /// Returns an error without writing any bytes if the row stride is too
    /// short, the last row would overflow, or a full plane would not fit
    /// (even for [`Damage::Unchanged`]).
    pub fn write_rgba8(
        &self,
        bytes: &mut [u8],
        bytes_per_row: usize,
        damage: Damage,
    ) -> Result<()> {
        let width = pixel_index(self.width)?;
        let height = pixel_index(self.height)?;
        let row_bytes = width * 4; // Framebuffer::new bounds pixel count.
        let required = (height - 1)
            .checked_mul(bytes_per_row)
            .and_then(|offset| offset.checked_add(row_bytes));
        if bytes_per_row < row_bytes || required.is_none_or(|length| length > bytes.len()) {
            return Err(layout_error());
        }

        let region = match damage {
            Damage::Unchanged => return Ok(()),
            Damage::Full if bytes_per_row == row_bytes => {
                return self.write_rgba8_tight(bytes);
            }
            Damage::Full => self.surface(),
            Damage::Region(rect) => Clip::from_rect(rect, self.width, self.height),
        };
        if region.is_empty() {
            return Ok(());
        }
        let left = pixel_index(region.left())?;
        let right = pixel_index(region.right())?;
        let top = pixel_index(region.top())?;
        let bottom = pixel_index(region.bottom())?;
        for y in top..bottom {
            let source_row = y * width;
            let destination_row = y * bytes_per_row;
            write_pixels(
                &self.pixels[source_row + left..source_row + right],
                &mut bytes[destination_row + left * 4..destination_row + right * 4],
            );
        }
        Ok(())
    }
}

fn pixel_index(value: u32) -> Result<usize> {
    usize::try_from(value).map_err(|_| layout_error())
}

fn layout_error() -> MetisError {
    MetisError::ui(
        ErrorCode::SurfaceAllocationError,
        "RGBA8 presentation storage does not fit framebuffer",
    )
}

fn write_pixels(pixels: &[u32], bytes: &mut [u8]) {
    let (quads, _) = bytes.as_chunks_mut::<4>();
    for (&argb, rgba) in pixels.iter().zip(quads) {
        *rgba = argb.rotate_left(8).to_be_bytes();
    }
}

#[cfg(test)]
mod tests;

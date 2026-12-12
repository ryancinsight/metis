//! Admission limits match the native Windows provider.
use std::{io, time::Duration};

/// Largest allowed client or frame dimension.
pub const MAX_FRAME_DIMENSION: u32 = 16_384;
/// Maximum number of packed pixels per frame.
pub const MAX_FRAME_PIXELS: usize = crate::framebuffer::MAX_PIXELS;
/// Maximum window title length in UTF-16 code units.
pub const MAX_TITLE_UNITS: usize = 256;
/// Upper bound on a single native wait.
pub const MAX_WAIT_MILLISECONDS: u32 = 30_000;

pub(super) fn validate_size(width: u32, height: u32) -> io::Result<()> {
    if !(1..=MAX_FRAME_DIMENSION).contains(&width)
        || !(1..=MAX_FRAME_DIMENSION).contains(&height)
        || u64::from(width) * u64::from(height) > MAX_FRAME_PIXELS as u64
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "native frame exceeds dimension or area limits",
        ));
    }
    Ok(())
}

pub(super) fn validate_wait(wait: Duration) -> io::Result<()> {
    if wait > Duration::from_millis(u64::from(MAX_WAIT_MILLISECONDS)) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "native event wait exceeds limit",
        ));
    }
    Ok(())
}

/// Validated initial logical client size and title for a visible desktop window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowConfig {
    title: String,
    width: u32,
    height: u32,
}

impl WindowConfig {
    /// Bound the title, dimensions and area before contacting the display.
    ///
    /// # Errors
    /// Rejects empty, zero-containing or overlong titles and invalid sizes.
    pub fn new(title: impl AsRef<str>, width: u32, height: u32) -> io::Result<Self> {
        let title = title.as_ref();
        if title.is_empty()
            || title.contains('\0')
            || title.encode_utf16().nth(MAX_TITLE_UNITS).is_some()
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid native window title",
            ));
        }
        validate_size(width, height)?;
        Ok(Self {
            title: title.to_owned(),
            width,
            height,
        })
    }
    /// Initial logical client width.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }
    /// Initial logical client height.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }
    /// Window title.
    #[must_use]
    pub fn title(&self) -> String {
        self.title.clone()
    }
}

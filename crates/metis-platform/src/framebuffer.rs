//! Bounded RGBA software framebuffer and integer rectangle geometry.

use metis_core::error::{ErrorCode, MetisError, Result};

mod clip;
mod composite;
mod damage;
mod presentation;

pub use clip::Clip;
use clip::ClipScope;
pub(crate) use composite::SourceOver;
pub use damage::Damage;

/// Maximum storage: 16,777,216 pixels, or 64 MiB of packed RGBA.
pub const MAX_PIXELS: usize = 16 * 1024 * 1024;

/// Straight (unpremultiplied) RGBA channels: Iris's shared 8-bit display
/// color.
///
/// The layout is four contiguous bytes in `r, g, b, a` order with no padding,
/// so a decoded RGBA8 byte buffer and a pixel buffer are the same allocation
/// viewed through [`eunomia::layout`]. Iris owns its byte laws (source-over,
/// premultiplication, the packed `0xAARRGGBB` word, hex parsing); the
/// framebuffer's span kernels are held to them.
pub type Color = iris::color::Rgba8;

/// The Metis theme palette.
pub mod palette {
    use super::Color;

    /// Red palette color.
    pub const RED: Color = Color::rgb(229, 62, 62);
    /// Green palette color.
    pub const GREEN: Color = Color::rgb(56, 161, 105);
    /// Blue palette color.
    pub const BLUE: Color = Color::rgb(49, 130, 206);
    /// Gray palette color.
    pub const GRAY: Color = Color::rgb(113, 128, 150);
    /// Light gray palette color.
    pub const LIGHT_GRAY: Color = Color::rgb(226, 232, 240);
    /// Dark blue palette color.
    pub const DARK_BLUE: Color = Color::rgb(26, 54, 93);
}

/// Half-open integer rectangle; nonpositive dimensions describe an empty area.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    /// Left coordinate.
    pub x: i32,
    /// Top coordinate.
    pub y: i32,
    /// Horizontal extent.
    pub width: i32,
    /// Vertical extent.
    pub height: i32,
}

impl Rect {
    /// Constructs a rectangle without restricting off-screen coordinates.
    #[must_use]
    pub const fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Tests containment with widened integer endpoints to avoid overflow.
    #[must_use]
    pub fn contains(&self, px: i32, py: i32) -> bool {
        self.width > 0
            && self.height > 0
            && i64::from(px) >= i64::from(self.x)
            && i64::from(px) < i64::from(self.x) + i64::from(self.width)
            && i64::from(py) >= i64::from(self.y)
            && i64::from(py) < i64::from(self.y) + i64::from(self.height)
    }
}

/// Packed ARGB storage with immutable dimensions and checked allocation.
///
/// Writes land only inside the current [`Clip`], the whole surface unless a
/// [`Self::render_clipped`] call narrows it; reads see every pixel.
#[derive(Debug, Clone)]
pub struct Framebuffer {
    width: u32,
    height: u32,
    pixels: Vec<u32>,
    clip: Clip,
}

impl Framebuffer {
    /// Allocates transparent storage bounded by [`MAX_PIXELS`].
    ///
    /// # Errors
    /// Rejects zero or non-coordinate-sized dimensions, excessive area, or allocation failure.
    pub fn new(width: u32, height: u32) -> Result<Self> {
        let count = u64::from(width) * u64::from(height);
        if width == 0
            || height == 0
            || width > i32::MAX as u32
            || height > i32::MAX as u32
            || count > MAX_PIXELS as u64
        {
            return Err(MetisError::ui(
                ErrorCode::SurfaceAllocationError,
                "Framebuffer dimensions exceed storage or coordinate limits",
            ));
        }
        let count = usize::try_from(count).map_err(|_| allocation_error())?;
        let mut pixels = Vec::new();
        pixels
            .try_reserve_exact(count)
            .map_err(|_| allocation_error())?;
        pixels.resize(count, 0);
        Ok(Self {
            width,
            height,
            pixels,
            clip: Clip::new(0, 0, width, height),
        })
    }

    pub(crate) const fn surface(&self) -> Clip {
        Clip::new(0, 0, self.width, self.height)
    }

    pub(crate) const fn set_clip(&mut self, clip: Clip) {
        self.clip = clip;
    }

    /// The region writes may currently change.
    #[must_use]
    pub const fn clip(&self) -> Clip {
        self.clip
    }

    /// Intersects the active clip with `region` for the duration of `draw`,
    /// then restores the enclosing clip within the surface bounds.
    ///
    /// Use clip-aware raster operations in `draw`. Replacing the framebuffer
    /// or writing through [`Self::pixels_mut`] bypasses this contract.
    /// Every pixel outside the intersection keeps its value. Each pixel inside
    /// it receives exactly what an unclipped draw would give it: rasterizers
    /// evaluate pixels independently, so narrowing the clip changes which
    /// pixels are computed, never their values.
    ///
    /// # Panics
    ///
    /// Panics only if `draw` does; the enclosing clip is restored first.
    pub fn render_clipped<R>(&mut self, region: Rect, draw: impl FnOnce(&mut Self) -> R) -> R {
        let clip = Clip::from_rect(region, self.width, self.height);
        let scope = ClipScope::narrow(self, clip);
        draw(scope.surface)
    }

    /// Reports whether `rect` contains every pixel writes may currently
    /// change; an empty clip is contained by any rectangle.
    ///
    /// A square, opaque fill of such a rectangle overwrites every writable
    /// pixel, so it leaves no trace of anything painted before it.
    #[must_use]
    pub fn clip_within(&self, rect: Rect) -> bool {
        self.clip.is_empty() || rect.covers(self.clip.rect())
    }

    /// Horizontal pixel count.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }
    /// Vertical pixel count.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }
    /// Contiguous row-major pixels packed as `0xAARRGGBB`.
    #[must_use]
    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    /// Mutable view of the same contiguous storage.
    ///
    /// A whole-frame producer — a software renderer writing every pixel — can
    /// then fill this buffer directly instead of rendering into a scratch
    /// buffer and copying per pixel through [`Self::set_pixel`], which would
    /// cost one bounds-checked call and one clip test per pixel. Dimensions are
    /// not reachable from this view, so a caller cannot resize the buffer
    /// underneath the surface; only the pixel values can change.
    pub fn pixels_mut(&mut self) -> &mut [u32] {
        &mut self.pixels
    }

    /// Replaces every pixel inside the clip with the supplied straight RGBA
    /// color.
    pub fn clear(&mut self, color: Color) {
        let packed = color.to_argb32();
        if self.clip == self.surface() {
            self.pixels.fill(packed);
            return;
        }
        let clip = self.clip;
        for row in clip.top()..clip.bottom() {
            self.row_span_mut(row, clip.left(), clip.right())
                .fill(packed);
        }
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let x = u32::try_from(x).ok()?;
        let y = u32::try_from(y).ok()?;
        if x >= self.width || y >= self.height {
            return None;
        }
        usize::try_from(u64::from(y) * u64::from(self.width) + u64::from(x)).ok()
    }

    /// The storage index of a pixel writes may change.
    fn writable_index(&self, x: i32, y: i32) -> Option<usize> {
        let index = self.index(x, y)?;
        let fits = "invariant: an indexed pixel's coordinates are nonnegative";
        self.clip
            .contains(u32::try_from(x).expect(fits), u32::try_from(y).expect(fits))
            .then_some(index)
    }

    /// Overwrites a pixel inside the clip; other writes are dropped.
    pub fn set_pixel(&mut self, x: i32, y: i32, color: Color) {
        if let Some(index) = self.writable_index(x, y) {
            self.pixels[index] = color.to_argb32();
        }
    }

    /// Composites straight RGBA using source-over, rounding to the nearest channel.
    ///
    /// The output alpha numerator is `sa * 255 + da * (255 - sa)`.
    /// Each color numerator includes destination alpha before normalization.
    /// Span filling shares this arithmetic through the same precomputed
    /// source terms, so a single pixel and a filled run composite identically.
    pub fn blend_pixel(&mut self, x: i32, y: i32, src: Color) {
        let Some(index) = self.writable_index(x, y) else {
            return;
        };
        let source = SourceOver::new(src);
        if source.is_transparent() {
            return;
        }
        self.pixels[index] = source.apply(self.pixels[index]);
    }

    /// Borrows the writable pixels of row `y` between the `left` and `right`
    /// column bounds.
    ///
    /// The span is clamped to the clip, and a row outside it yields an empty
    /// slice, so the pixel loop needs no per-pixel bounds test. A caller that
    /// pairs columns with the returned pixels bounds `left` by the clip first.
    pub(crate) fn row_span_mut(&mut self, y: u32, left: u32, right: u32) -> &mut [u32] {
        if y < self.clip.top() || y >= self.clip.bottom() {
            return &mut [];
        }
        let left = left.clamp(self.clip.left(), self.clip.right());
        let right = right.clamp(left, self.clip.right());
        if right <= left {
            return &mut [];
        }
        let fits = "invariant: bounded framebuffer offsets fit usize";
        let stride = usize::try_from(self.width).expect(fits);
        let start = usize::try_from(y).expect(fits) * stride + usize::try_from(left).expect(fits);
        let end = start + usize::try_from(right - left).expect(fits);
        &mut self.pixels[start..end]
    }

    /// Composites one precomputed source over the visible part of a row span.
    ///
    /// A span lying wholly on opaque pixels, the common case once a surface
    /// is cleared, takes the branch-free opaque kernel; the check is one
    /// read pass the compiler vectorizes.
    pub(crate) fn composite_span(&mut self, y: u32, left: u32, right: u32, source: SourceOver) {
        let span = self.row_span_mut(y, left, right);
        if span.iter().all(|pixel| pixel >> 24 == 0xFF) {
            source.over_opaque_span(span);
        } else {
            for pixel in span {
                *pixel = source.apply(*pixel);
            }
        }
    }

    /// Reads a pixel, returning transparent black for clipped coordinates.
    #[must_use]
    pub fn get_pixel(&self, x: i32, y: i32) -> Color {
        self.index(x, y).map_or(Color::TRANSPARENT, |index| {
            Color::from_argb32(self.pixels[index])
        })
    }
}

pub(crate) fn allocation_error() -> MetisError {
    MetisError::ui(
        ErrorCode::SurfaceAllocationError,
        "Unable to reserve bounded pixel or presentation storage",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_color_is_irises_and_round_trips_its_packed_word() {
        assert_eq!(
            Color::from_hex("#f08c"),
            Some(Color::rgba(255, 0, 136, 204))
        );
        let color = Color::rgba(0x11, 0x22, 0x33, 0x44);
        let mut fb = Framebuffer::new(1, 1).expect("one pixel");
        fb.set_pixel(0, 0, color);
        assert_eq!(fb.pixels()[0], 0x4411_2233);
        assert_eq!(fb.get_pixel(0, 0), color);
    }

    #[test]
    fn clip_within_compares_the_writable_region_not_the_surface() {
        let mut fb = Framebuffer::new(10, 8).expect("small surface");
        assert!(fb.clip_within(Rect::new(0, 0, 10, 8)));
        assert!(fb.clip_within(Rect::new(-3, -3, 99, 99)));
        assert!(!fb.clip_within(Rect::new(0, 0, 9, 8)), "last column");
        assert!(!fb.clip_within(Rect::new(0, 1, 10, 7)), "first row");
        assert!(!fb.clip_within(Rect::new(1, 0, 10, 8)), "first column");
        assert!(!fb.clip_within(Rect::new(0, 0, 10, 7)), "last row");
        fb.render_clipped(Rect::new(2, 2, 4, 3), |narrowed| {
            assert!(narrowed.clip_within(Rect::new(2, 2, 4, 3)));
            assert!(narrowed.clip_within(Rect::new(1, 1, 6, 5)));
            assert!(!narrowed.clip_within(Rect::new(3, 2, 3, 3)));
            assert!(!narrowed.clip_within(Rect::new(2, 2, 4, 2)));
        });
        fb.render_clipped(Rect::new(20, 20, 4, 4), |outside| {
            assert!(outside.clip().is_empty());
            assert!(outside.clip_within(Rect::new(0, 0, 0, 0)));
        });
    }

    #[test]
    fn only_full_alpha_replaces_its_destination() {
        assert!(palette::RED.is_opaque());
        assert!(!Color::rgba(1, 2, 3, 254).is_opaque());
        assert!(!Color::TRANSPARENT.is_opaque());
    }

    #[test]
    fn allocation_rejects_unbounded_or_empty_surfaces() {
        for (width, height) in [(0, 1), (1, 0), (u32::MAX, u32::MAX), (4097, 4096)] {
            assert_eq!(
                Framebuffer::new(width, height)
                    .expect_err("invalid dimensions")
                    .code,
                ErrorCode::SurfaceAllocationError
            );
        }
    }

    #[test]
    fn alpha_over_transparent_preserves_straight_color() {
        let mut fb = Framebuffer::new(2, 2).expect("small surface");
        fb.blend_pixel(0, 0, Color::rgba(200, 80, 10, 128));
        assert_eq!(fb.get_pixel(0, 0), Color::rgba(200, 80, 10, 128));
        fb.set_pixel(1, 0, Color::WHITE);
        fb.blend_pixel(1, 0, Color::rgba(0, 0, 0, 128));
        assert_eq!(fb.get_pixel(1, 0), Color::rgb(127, 127, 127));
        fb.set_pixel(1, 1, Color::rgba(0, 100, 0, 128));
        fb.blend_pixel(1, 1, Color::rgba(200, 0, 0, 128));
        // Alpha numerator 48896; channel numerators 6528000 and 1625600.
        assert_eq!(fb.get_pixel(1, 1), Color::rgba(134, 33, 0, 192));
        fb.set_pixel(i32::MAX, i32::MIN, palette::RED);
        assert_eq!(fb.get_pixel(0, 1), Color::TRANSPARENT);
        assert!(Rect::new(i32::MAX - 1, 0, 10, 1).contains(i32::MAX, 0));
    }
}

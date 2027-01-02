//! Horizontal text runs in the embedded faces.

use super::Typeface;
use super::faces;
use super::glyf::Transform;
use super::glyph_cache::{GlyphCache, GlyphKey, GlyphMask};
use super::raster::{Canvas, Outline, PixelBounds};
use crate::conversion::{layout_error, whole_pixels};
use crate::framebuffer::{Color, Framebuffer, Rect, SourceOver};
use crate::memo::Lookup;
use std::cell::RefCell;

/// The rendering thread's glyph state: the coverage memo and the outline and
/// rasterization scratch that a memo miss fills.
///
/// Keeping the scratch beside the memo lets every miss reuse the buffers the
/// previous miss grew, so a cold run allocates one mask per glyph it keeps and
/// nothing else once the scratch has met its largest ordinary glyph.
#[derive(Default)]
struct GlyphState {
    memo: GlyphCache,
    outline: Outline,
    canvas: Canvas,
}

thread_local! {
    /// Glyph state for the rendering thread; the memo is bounded by its own
    /// generations, the scratch by [`Outline::trim`] and [`Canvas::trim`], and
    /// none of it is shared, because surfaces are thread-affine.
    static GLYPHS: RefCell<GlyphState> = RefCell::default();
}

/// Releases retained glyph masks and rasterization scratch on the current thread.
pub fn release_glyph_cache() {
    GLYPHS.with_borrow_mut(|state| {
        state.memo.release_idle();
        state.outline = Outline::default();
        state.canvas = Canvas::default();
    });
}

/// The most bytes the rendering thread's rasterization scratch retains
/// between runs.
#[cfg(test)]
pub(super) const fn retained_scratch_bound() -> usize {
    Outline::retained_bound() + Canvas::retained_bound()
}

/// Bytes the rendering thread's rasterization scratch currently retains.
#[cfg(test)]
pub(super) fn retained_scratch_bytes() -> usize {
    GLYPHS.with_borrow(|state| state.outline.retained_bytes() + state.canvas.retained_bytes())
}

#[cfg(test)]
pub(super) fn retained_cache_bytes() -> usize {
    GLYPHS.with_borrow(|state| state.memo.retained_bytes())
}

#[cfg(test)]
pub(super) fn cache_capacity() -> usize {
    GLYPHS.with_borrow(|state| state.memo.capacity())
}

/// Glyph stroke weight, selecting the embedded face.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GlyphWeight {
    /// The regular face.
    #[default]
    Regular,
    /// The bold face.
    Bold,
}

impl GlyphWeight {
    /// The primary Atkinson face for this weight. Text runs also resolve
    /// Hebrew letters and supported East Asian characters in the matching M PLUS face.
    #[must_use]
    pub fn face(self) -> &'static Typeface<'static> {
        match self {
            Self::Regular => faces::regular(),
            Self::Bold => faces::bold(),
        }
    }
}

/// Text size in device pixels per em, finite and within
/// `(0, TextSize::MAX]`.
///
/// # Examples
///
/// ```
/// use metis_platform::typeface::TextSize;
///
/// assert_eq!(TextSize::new(14.0).map(TextSize::pixels), Some(14.0));
/// assert!(TextSize::new(0.0).is_none());
/// assert!(TextSize::new(f64::NAN).is_none());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct TextSize(f64);

impl TextSize {
    /// Largest size in device pixels. A glyph's coverage buffers span its
    /// bounding box, about one million pixels for the largest glyph of the
    /// embedded faces at this size.
    pub const MAX: f64 = 1024.0;

    /// Validates a size, or `None` when it is not a positive finite number
    /// of pixels at most [`Self::MAX`].
    #[must_use]
    pub fn new(pixels: f64) -> Option<Self> {
        (pixels.is_finite() && pixels > 0.0 && pixels <= Self::MAX).then_some(Self(pixels))
    }

    /// Pixels per em.
    #[must_use]
    pub const fn pixels(self) -> f64 {
        self.0
    }
}

/// Color, size and weight of one text run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextStyle {
    /// Straight RGBA text color.
    pub color: Color,
    /// Size in device pixels per em.
    pub size: TextSize,
    /// Face weight.
    pub weight: GlyphWeight,
}

impl TextStyle {
    /// A regular-weight style.
    #[must_use]
    pub const fn new(color: Color, size: TextSize) -> Self {
        Self {
            color,
            size,
            weight: GlyphWeight::Regular,
        }
    }

    /// The same style at `weight`.
    #[must_use]
    pub const fn with_weight(self, weight: GlyphWeight) -> Self {
        Self { weight, ..self }
    }

    /// Device pixels per font unit.
    fn scale(self, face: &Typeface<'_>) -> f64 {
        self.size.pixels() / f64::from(face.units_per_em())
    }

    /// The device pixels [`draw_text`] can change for `text` with its pen at
    /// `(x, y)`, or `None` for a run with no characters.
    ///
    /// The bound is the face's glyph box placed at the first and last pen
    /// positions, widened by one pixel for antialiasing, so it holds every
    /// outline whatever the characters are.
    #[must_use]
    pub fn extent(self, x: i32, y: i32, text: &str) -> Option<Rect> {
        if !text.chars().any(|character| character != '\n') {
            return None;
        }
        let face = self.weight.face();
        let scale = self.scale(face);
        let baseline = f64::from(face.ascender()).mul_add(scale, f64::from(y));
        let left = f64::from(face.min_x().min(0)).mul_add(scale, f64::from(x));
        let right =
            f64::from(face.max_x().max(0)).mul_add(scale, f64::from(x) + self.advance(text));
        let top = f64::from(face.max_y()).mul_add(-scale, baseline);
        let bottom = f64::from(face.min_y()).mul_add(-scale, baseline);
        // A size is at most `TextSize::MAX` and a run's advance is finite, so
        // each edge is a finite device coordinate; saturation keeps it an i32.
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the saturating float-to-int cast is the intended clamp"
        )]
        let pixel = |value: f64| value as i32;
        // Expand before clamping. Binary64 represents every i32 edge and
        // its adjacent integer exactly, including either side of the range.
        let (left, top) = (pixel(left.floor() - 1.0), pixel(top.floor() - 1.0));
        let (right, bottom) = (pixel(right.ceil() + 1.0), pixel(bottom.ceil() + 1.0));
        Some(Rect::new(
            left,
            top,
            right.saturating_sub(left),
            bottom.saturating_sub(top),
        ))
    }

    /// Width of `text` in device pixels: the sum of its glyph advances.
    /// Newlines have no advance.
    #[must_use]
    pub fn advance(self, text: &str) -> f64 {
        let fonts = faces::Cascade::new(self.weight);
        let units: f64 = text
            .chars()
            .filter(|character| *character != '\n')
            .map(|character| f64::from(fonts.resolve(character).advance()))
            .sum();
        units * self.scale(fonts.primary)
    }

    /// Height of one line box in device pixels.
    #[must_use]
    pub fn line_height(self) -> f64 {
        let face = self.weight.face();
        f64::from(face.line_height()) * self.scale(face)
    }

    /// Places this style's line box vertically in `bounds`.
    ///
    /// When the line box is taller than the bounds, the returned coordinate
    /// preserves its center and may lie above `bounds.y`.
    ///
    /// # Errors
    /// Returns [`metis_core::error::ErrorCode::LayoutOverflow`] when either
    /// bounds extent is nonpositive or the centered coordinate leaves the
    /// `i32` range.
    ///
    /// # Examples
    ///
    /// ```
    /// use metis_platform::{Color, Rect};
    /// use metis_platform::typeface::{TextSize, TextStyle};
    ///
    /// let size = TextSize::new(13.0).expect("13 pixels is a valid text size");
    /// let style = TextStyle::new(Color::BLACK, size);
    /// let bounds = Rect::new(20, 40, 100, 30);
    /// assert_eq!(style.centered_line_box_top(bounds)?, 46);
    /// # Ok::<(), metis_core::error::MetisError>(())
    /// ```
    pub fn centered_line_box_top(self, bounds: Rect) -> metis_core::error::Result<i32> {
        if bounds.width <= 0 || bounds.height <= 0 {
            return Err(layout_error("Text control bounds must be positive"));
        }
        let line_height = whole_pixels(self.line_height())?;
        let free_space = i64::from(bounds.height) - i64::from(line_height);
        let centered = i64::from(bounds.y) + free_space.div_euclid(2);
        i32::try_from(centered)
            .map_err(|_| layout_error("Centered text coordinate exceeds layout range"))
    }
}

/// Renders one horizontal text run whose line box has its top-left corner at
/// `(x, y)`; newline characters have no advance.
///
/// Fractional positions use the same advances as [`TextStyle::advance`].
/// Simple Atkinson outlines use signed-area accumulation. Composites and
/// M PLUS use exact horizontal overlaps on 64 midpoint rows per pixel.
/// Hebrew letters and supported East Asian glyphs use the matching M PLUS
/// weight when absent from Atkinson. The caller supplies visual order.
/// Remaining gaps draw the primary missing-glyph box.
///
/// # Panics
///
/// Does not panic: every selected glyph decodes, as the face
/// tests prove, and drawing clips to the surface.
pub fn draw_text(fb: &mut Framebuffer, x: i32, y: i32, text: &str, style: TextStyle) {
    let color = style.color;
    if SourceOver::new(color).is_transparent() {
        return;
    }
    let fonts = faces::Cascade::new(style.weight);
    let face = fonts.primary;
    let scale = style.scale(face);
    let baseline = f64::from(face.ascender()).mul_add(scale, f64::from(y));
    let clip = fb.clip();
    let clip_right = f64::from(clip.right());
    let mut pen = f64::from(x);
    // No glyph reaches further left of its pen than the face's bounding box,
    // so once that edge is past the clip nothing later can be visible.
    let overhang = f64::from(face.min_x()) * scale;
    GLYPHS.with_borrow_mut(|state| {
        let GlyphState {
            memo,
            outline,
            canvas,
        } = state;
        for character in text.chars().filter(|character| *character != '\n') {
            if pen + overhang >= clip_right {
                break;
            }
            let glyph = fonts.resolve(character);
            let key = GlyphKey::new(glyph.source, glyph.id, scale, pen, baseline, color.a);
            let transform = Transform::device(scale, pen, baseline);
            pen += f64::from(glyph.advance()) * scale;
            let lookup = memo.get_or_render(key, || {
                outline.clear();
                glyph
                    .face
                    .outline(glyph.id, &transform, outline)
                    .expect("invariant: every glyph of the embedded faces decodes");
                let Some(bounds) = outline.bounds() else {
                    return Some(GlyphMask {
                        bounds: None,
                        alphas: Box::default(),
                    });
                };
                // A glyph wholly outside the clip is skipped before its
                // outline is rasterized, which is where a glyph's cost lies,
                // and is not retained for a frame that cannot show it.
                let visible = |start: i32, end: i32, low: u32, high: u32| {
                    i64::from(end) > i64::from(low) && i64::from(start) < i64::from(high)
                };
                if !visible(bounds.left, bounds.right, clip.left(), clip.right())
                    || !visible(bounds.top, bounds.bottom, clip.top(), clip.bottom())
                {
                    return None;
                }
                // Only the primary family qualifies for the signed-area
                // optimization on simple outlines. M PLUS 1p Regular 赤
                // has mixed winding even within a single component.
                match glyph.source {
                    faces::FaceId::Atkinson(_) => outline.rasterize(bounds, canvas),
                    faces::FaceId::MPlus(_) => outline.rasterize_nonzero(bounds, canvas),
                }
                Some(GlyphMask {
                    bounds: Some(bounds),
                    alphas: canvas
                        .coverage
                        .iter()
                        .map(|coverage| color.with_coverage(*coverage).a)
                        .collect(),
                })
            });
            if let Some(glyph) = lookup.as_ref().map(Lookup::value)
                && let Some(bounds) = glyph.bounds
            {
                composite(fb, &glyph.alphas, bounds, color);
            }
        }
        // One oversized glyph must not pin its buffers for the thread's life.
        outline.trim();
        canvas.trim();
    });
}

/// Composites a glyph's alpha mask at `bounds`, clipped to the surface's
/// clip.
///
/// Each pixel takes the source `color` at its mask alpha, exactly the source
/// [`SourceOver::covering`] gives its coverage; a zero alpha leaves the pixel
/// unchanged.
fn composite(fb: &mut Framebuffer, alphas: &[u8], bounds: PixelBounds, color: Color) {
    let clip = fb.clip();
    let Ok(width) = i64::try_from(bounds.width()) else {
        return;
    };
    let left = i64::from(bounds.left);
    let start = left.max(i64::from(clip.left()));
    let end = left.saturating_add(width).min(i64::from(clip.right()));
    let (Ok(column), Ok(skip), Ok(count)) = (
        u32::try_from(start),
        usize::try_from(start - left),
        usize::try_from(end - start),
    ) else {
        return;
    };
    for (row, mask) in alphas.chunks_exact(bounds.width()).enumerate() {
        if let Some(y) = surface_coordinate(bounds.top, row, fb.height())
            && (clip.top()..clip.bottom()).contains(&y)
        {
            fb.composite_alpha_row(y, column, &mask[skip..skip + count], color);
        }
    }
}

/// The surface coordinate `origin + index`, if it lies on a surface of
/// `limit` pixels.
fn surface_coordinate(origin: i32, index: usize, limit: u32) -> Option<u32> {
    let coordinate = i64::from(origin) + i64::try_from(index).ok()?;
    u32::try_from(coordinate)
        .ok()
        .filter(|value| *value < limit)
}

#[cfg(test)]
#[path = "text_tests.rs"]
mod tests;

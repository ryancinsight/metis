//! The typefaces embedded in the renderer.
//!
//! Atkinson Hyperlegible, designed by the Braille Institute of America for
//! legibility and distributed under the SIL Open Font License 1.1
//! (`fonts/OFL.txt`). M PLUS 1p supplies Hebrew letters and selected East Asian glyphs under
//! the same license (`fonts/mplus/OFL.txt`). Parse each face on first use.

use std::sync::LazyLock;

use super::{GlyphId, GlyphWeight, Typeface};

static REGULAR: LazyLock<Typeface<'static>> = LazyLock::new(|| {
    Typeface::parse(include_bytes!(
        "../../fonts/AtkinsonHyperlegible-Regular.ttf"
    ))
    .expect("invariant: the embedded regular face parses, as its unit test proves")
});

static BOLD: LazyLock<Typeface<'static>> = LazyLock::new(|| {
    Typeface::parse(include_bytes!("../../fonts/AtkinsonHyperlegible-Bold.ttf"))
        .expect("invariant: the embedded bold face parses, as its unit test proves")
});

/// The embedded regular face.
#[must_use]
pub fn regular() -> &'static Typeface<'static> {
    &REGULAR
}

/// The embedded bold face.
#[must_use]
pub fn bold() -> &'static Typeface<'static> {
    &BOLD
}

static M_PLUS_REGULAR: LazyLock<Typeface<'static>> = LazyLock::new(|| {
    Typeface::parse(include_bytes!("../../fonts/mplus/MPLUS1p-Regular.ttf"))
        .expect("invariant: the embedded M PLUS regular face parses")
});

static M_PLUS_BOLD: LazyLock<Typeface<'static>> = LazyLock::new(|| {
    Typeface::parse(include_bytes!("../../fonts/mplus/MPLUS1p-Bold.ttf"))
        .expect("invariant: the embedded M PLUS bold face parses")
});

/// Glyph indices are local to one face, even when metrics coincide.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum FaceId {
    Atkinson(GlyphWeight),
    MPlus(GlyphWeight),
}

pub(super) struct SelectedGlyph {
    pub(super) source: FaceId,
    pub(super) face: &'static Typeface<'static>,
    pub(super) id: GlyphId,
}

impl SelectedGlyph {
    pub(super) fn advance(&self) -> u16 {
        self.face.advance(self.id)
    }
}

/// Both families use 1000 units/em. The admitted fallback outlines fit
/// inside the corresponding primary bounds, as checked exhaustively in
/// `tests`. Keep the primary scale, ascender and line box across the run.
pub(super) struct Cascade {
    pub(super) primary: &'static Typeface<'static>,
    weight: GlyphWeight,
}

impl Cascade {
    pub(super) fn new(weight: GlyphWeight) -> Self {
        Self {
            primary: weight.face(),
            weight,
        }
    }

    /// One selection for both layout and paint. Only missing primary glyphs
    /// in the verified BMP ranges consult the second face.
    pub(super) fn resolve(&self, ch: char) -> SelectedGlyph {
        let id = self.primary.glyph(ch);
        if id == GlyphId::NOTDEF
            && matches!(ch,
                '\u{05d0}'..='\u{05ea}' |
                '\u{3000}'..='\u{30ff}' | '\u{31f0}'..='\u{31ff}' |
                '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' |
                '\u{f900}'..='\u{faff}' | '\u{ff01}'..='\u{ffef}'
            )
        {
            let face = match self.weight {
                GlyphWeight::Regular => &*M_PLUS_REGULAR,
                GlyphWeight::Bold => &*M_PLUS_BOLD,
            };
            let candidate = face.glyph(ch);
            if candidate != GlyphId::NOTDEF {
                return SelectedGlyph {
                    source: FaceId::MPlus(self.weight),
                    face,
                    id: candidate,
                };
            }
        }
        SelectedGlyph {
            source: FaceId::Atkinson(self.weight),
            face: self.primary,
            id,
        }
    }
}

#[cfg(test)]
mod tests;

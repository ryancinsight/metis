# 0047 — Antialiased TrueType text in the software renderer

Status: Accepted

Date: 2026-09-22

Driver: [METIS-TYPOGRAPHY-TRUETYPE-001](https://github.com/ryancinsight/metis/pull/372).

## Context

The software renderer drew text from an 8 × 16 monospace bitmap, scaled by a
whole number `max(1, font-size / 14)` times the display scale. Every size from
8 to 27 pixels rendered identically, so headings could not be larger than body
text without doubling, and the glyphs had neither proportional widths nor
antialiasing. After rounded surfaces and shadows, the text was the least
finished part of every screen.

No crate in the stack parses fonts or rasterizes outlines, and the pure-Rust
preference rules out binding a C rasterizer.

## Decision

`metis-platform` gains a `typeface` module that parses TrueType fonts and
draws antialiased text; the bitmap font is deleted.

- The parser reads `head`, `hhea`, `maxp`, `hmtx`, `loca`, `glyf` and a
  format 4 `cmap` through a bounds-checked reader, so a malformed font is a
  typed `TypefaceError`, never a panic. Composite glyphs place components
  through their 2 × 2 transforms, with depth bounded at 8 and at most 64
  placements per glyph so a hostile font cannot demand exponential work.
- Outlines flatten quadratics into chords within 1/256 pixel — the chord
  error of a quadratic spanning parameter length `h` is `|p₀ − 2p₁ + p₂|·h²/4`
  — and at most 2¹⁸ segments per outline; past that bound no further curve is
  walked. A glyph's coverage may span at most four million pixels.
- Simple Atkinson outlines use signed-area accumulation. Each edge splits
  at pixel boundaries. A row prefix sum gives the signed area in each cell.
  This requires one winding sign with magnitude at most one. Dense sample
  rows check this premise across both Atkinson weights.
- Composites and all M PLUS outlines use nonzero winding on 64 midpoint
  rows per pixel with exact horizontal overlaps. This counts overlapping
  ink once and handles mixed directions in simple glyphs such as 赤. An
  in-place sweep retains precisely the edges spanning each sample height.
  The error is half a sample interval per unit of vertical variation.
- Glyphs sit at fractional pen positions and composite by coverage. A run's
  layout box is its advance, as in CSS: ink may overhang it by the glyphs'
  side bearings ('j' left of its pen, 'q' and combining marks past their
  advance), and drawing continues while the face's leftmost extent can still
  reach the surface.
- Atkinson Hyperlegible Regular and Bold, designed by the Braille Institute of
  America for legibility, are embedded under the SIL Open Font License 1.1.
  [The fallback design](../../crates/metis-platform/src/typeface/faces/design.md)
  adds M PLUS 1p Regular and Bold under the same license. Drawing and
  measurement use the same selected face, with the primary line metrics.
  The bounded glyph cache distinguishes family, weight and glyph index.
- `TextStyle` carries a validated `TextSize` in device pixels per em; layout
  multiplies the authored CSS size by the display scale, measures runs by the
  sum of their `hmtx` advances and the `hhea` line height, and rounds extents
  up so a box holds what it measures. `DisplayCommand::DrawText` carries the
  style.

Hinting instructions and `GPOS` kerning are not interpreted; text is unhinted
and unkerned.

## Alternatives

A larger or multi-size bitmap font was rejected: it keeps whole-pixel scaling
and monospace advances, which are what made headings and labels look the same.

Binding a C rasterizer (FreeType) was rejected by the pure-Rust preference: its
code is invisible to the lint, test and Miri gates and brings a native build.

Inter, a variable font, was the other candidate; its bold weight needs `gvar`
deltas and the file is eight times larger.

## Verification

- Glyph ids, advances and outline areas for nine characters in each face,
  including the composite `é`, match fontTools 4.61.1; rasterized coverage
  totals match the analytic outline areas within the flattening bound
  (tolerance times the flattened perimeter) at three sizes and three
  fractional origins, and the darkness of drawn text equals those areas
  within that bound plus half a level per inked pixel.
- The composite placements `Å` and `Ç` match a point-sampled winding
  reference on the same sample rows within half a sample column per edge
  crossing; area accumulation, which the review measured up to 0.31 of a
  pixel too dark there, fails it.
- A font assembled byte by byte places components through a 2 × 2 shear, an
  x-and-y scale with a scaled offset, a single scale with byte arguments and a
  nested composite at the hand-derived bounds and |det|-scaled areas, and
  rejects a component past the glyph count and a cyclic composite.
- Ink stays within the declared glyph bounds for runs with left and right
  overhangs and a combining mark, and a glyph overhanging the right edge
  paints its visible part.
- Squares, random triangles in both windings and a counter-wound hole cover
  exactly their areas; flattened chords stay within the tolerance of densely
  sampled curves.
- Every glyph of both faces decodes; truncated and randomly mutated copies of
  the regular face fail with typed errors and never panic.
- Text stays inside its line box, and clipped runs paint exactly the visible
  part.
- Mutations that drop implied midpoints or shift a `cmap` delta fail the area
  and mapping tests; swapping the 2 × 2 matrix entries fails the placement
  test, and routing composites through accumulation fails the union test.

An independent review of the first delivered form found the overlap
overcounting, ink outside the advance box, work continuing past the segment
bound and right-edge glyphs dropped, and verified cmap, advances and outlines
for every glyph against fontTools; all findings are fixed above.

## Limits

The renderer omits hinting, kerning, ligatures, bidirectional text and
shaping. Uncovered characters share the primary missing glyph. The
[coverage table](../../crates/metis-platform/fonts/mplus/README.md) identifies
the selected ranges. A cache miss at large display sizes can still require
substantial scanline and compositing work.

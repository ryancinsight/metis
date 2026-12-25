# Selecting glyphs for native and software text

[Issue 695](https://github.com/ryancinsight/metis/issues/695) records an
identifier collision in the visible frame. Preserve [ADR 0047](../../../../../docs/adr/0047-truetype-text.md)
and its portable TrueType and raster paths. Host font discovery would make
the same input depend on installed fonts. Replacing the primary face would
change existing layout and retained damage across the application.

Use the Atkinson weight first. For a missing character in U+05D0–05EA
or the admitted East Asian blocks, query the matching static M PLUS 1p weight. Leave any uncovered
scalar on the primary missing glyph. This extends coverage of the scalar
renderer. Joining, bidi and shaping need separate qualification under
[#697](https://github.com/ryancinsight/metis/issues/697).

Both families use 1,000 units per em. Every admitted fallback outline fits
inside its primary face's global bounds relative to the same baseline.
The primary line metrics, scale, early clipping bound and damage envelope
therefore remain valid even for a mixed run. Sum the chosen advances in
font units. Identify a cached mask by family and weight as well as glyph
and placement. A font change must pass the full mapping, outline and
bounds checks before integration.

Run the paired identifiers through the form driver. Compare IDs, widths and
analytic areas with independent fontTools readings, test both weights and
check pointer ties and clipped frames on mixed strings.

For [#714](https://github.com/ryancinsight/metis/issues/714) the [gallery](../../../../../docs/VERIFICATION.md#localized-control-gallery)
needs real ink for unpointed Hebrew. The existing M PLUS weights contain
all 27 letters. Their advances vary, unlike the half and full em widths in
the earlier ranges. Check each against the font's horizontal metrics and
compare all rendered letters against one another, a blank and the missing
glyph. Admit no combining marks. Only the gallery knows its lines consist
of a single directional run, so visual ordering stays in its host adapter.
Reversing an entire paragraph would put the last words on the first line.

## Coverage and work bounds

The first contour in M PLUS 1p Regular 赤 has the opposite orientation
from other ink in its single component. Reserve signed accumulation for
simple Atkinson glyphs. All fallback outlines and all composites use
nonzero winding, with 64 midpoint rows per pixel and exact horizontal
overlaps. A flat quadratic coordinate stays equal to its input bits, so
rounding of the Bernstein weights cannot move a flat edge across a whole
pixel boundary (乭).

Testing every segment on every subrow took about 121 ms for a first draw
of regular 態 at 1,024 px locally. Order the winding buffer by each
edge’s lower y coordinate once. At increasing sample heights admit edges with
lower endpoint at or below the sample, retire edges whose upper endpoint
is at or below it, and compute intersections only for the remaining
half-open spans. This preserves endpoint ownership and the original
intersection formula. Keep the original edge ordinal as the secondary
sort key. Otherwise two contours touching at the same x can merge two
spans and shift a rounded alpha from 128 to 127. Reuse the existing
winding buffer for one event per edge, subject to the same retention cap.
Check against a full scan at endpoints, adjacent floats and rotated edge
orders, then compare complete pixel buffers through the public text renderer.
The same two cold placements averaged 18 ms after this change. This result
applies to the local measurement only.

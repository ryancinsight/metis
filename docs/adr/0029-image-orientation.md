# ADR 0029: Pixel-grid image orientation

Status: Accepted

Date: 2026-09-12

Driver: [METIS-GRAPHICS-001](../../backlog.md#METIS-GRAPHICS-001)

Revision 2026-09-20: [METIS-ASSETS-001](../../backlog.md#METIS-ASSETS-001)
extends bounded native PNG admission to JPEG and EXIF orientation. The byte
boundary is `RasterImage::decode`; capability-checked file admission is
`RasterImage::load`. These replace `decode_png` and `load_png` with unchanged
argument and result types; `cargo-semver-checks` confirms the removals are a
major API change, and release versioning remains a separate authorized action.
Browser decoding remains browser-owned. RITK already implements sequential and
lossless JPEG primitives and its file readers use an independent image decoder,
so the shared JPEG and EXIF implementation moves to `consus-raster` under
[Consus ADR 0004](../../../consus/docs/adr/0004-raster-codecs.md). This avoids
a RITK-to-Metis-to-RITK repository cycle and preserves one format provider.
Both consumer suites must pass before duplicates count as removed.

Revision 2026-09-21: Consus
[PR 80](https://github.com/ryancinsight/consus/pull/80) extends
Huffman/arithmetic JPEG process and precision coverage and owns shared display
quantization; Apollo [PR 526](https://github.com/ryancinsight/apollo/pull/526)
owns the DCT used by reconstruction. Consumer code retains only presentation or
clinical interpretation; no consumer duplicates these kernels.

Encoded EXIF orientation is normalized once into immutable raster storage, so
the returned dimensions describe the oriented pixel grid and presentation is
identity unless the caller adds a transform. Metadata is neither omitted nor
applied twice, and no camera metadata enters the framebuffer or platform host.

The independent orientation oracle uses the six row-major cells `A B / C D /
E F`. [CIPA DC-X010-2017, Table 3](https://cipa.jp/std/documents/e/DC-X010-2017.pdf)
defines the corresponding row/column origins:

| EXIF values | Returned rows, in value order | Dimensions |
| --- | --- | --- |
| 1 to 4 | AB / CD / EF; BA / DC / FE; FE / DC / BA; EF / CD / AB | 2 by 3 |
| 5 to 8 | ACE / BDF; ECA / FDB; FDB / ECA; BDF / ACE | 3 by 2 |

PNG admission checks the complete chunk envelope before decompression, then
uses strict CRC and Adler checks and finishes through IEND. `png` 0.18.1's
reader discards remaining compressed bytes after producing its pixel extent,
so a bounded `flate2` pass additionally requires explicit zlib stream end,
full compressed-input consumption and the exact scanline byte count. The Adam7
extent sums the seven nonempty pass extents, including filter bytes, as
specified in [PNG 3 section 8.1](https://www.w3.org/TR/png-3/#8InterlaceMethods).
Static PNG supports samples up to eight bits and complete indexed palettes;
straight RGBA samples retain alpha, and EXIF orientation is read as for JPEG.
Color management and physical pixel spacing are separate contracts;
unsupported color profiles, animation and spacing fail closed.

JPEG reconstruction and strict entropy admission belong to the shared provider.
Terminal-marker checks alone do not establish complete scans, because
permissive decoders can fill missing entropy bits. The shared parser follows
[ITU-T T.81](https://www.w3.org/Graphics/JPEG/itu-t81.pdf): Annex E for scan
and restart structure, Annex F for sequential Huffman coding and Annex G for
progressive coding. During reconstruction it checks the declared scan's
coded-block count, amplitude and refinement bits, restart order and scan
progression. JPEG has no checksum, so changed bytes that form another valid
JPEG cannot be classified as corruption without an external integrity digest.
Arithmetic decoding follows Annex D, including its implicit zero bits after a
physical marker; not every entropy edit followed by a replacement EOI is
detectable truncation, while physical EOF and invalid scan structure still
fail. The premature-marker corpus remains a provider regression oracle, and
Metis contains no separate entropy validator, IDCT or JPEG color conversion.

The provider retains eight- and twelve-bit sequential/progressive DCT gray and
RGB samples plus two- through sixteen-bit single-component lossless gray
samples at their declared precision. Consus maps them into its opaque
eight-bit display contract through the one exact nearest full-range conversion
`(sample * 255 + max / 2) / max`, where `max = (1 << precision) - 1`. This is
display quantization, not clinical windowing or rescaling: samples are not
widened, normalized through a floating type or interpreted as modality values.
Metis assembles the returned pixels with alpha 255 and orients them once.

EXIF parsing checks the TIFF byte order, magic, field types/counts, external
value extents and directory references. Traversal uses a fixed
sixteen-directory budget and rejects cycles. Only the primary image's
orientation changes the returned pixels. Both byte orders and all eight
orientation values have exact asymmetric-grid tests. This is bounded admission,
not a general EXIF editor or TIFF decoder.

`ImagePlacement::contain` fits the full image after its discrete orientation,
centers it in positive bounds and leaves letterboxing untouched. Integer
division floors only the non-limiting extent, with less than one pixel of
rounding loss; a zero result fails rather than stretching. Arbitrary affine
transforms are rejected because they need a different fit contract.

## Context

The raster placement contract scales and clips a validated source crop but
cannot preserve a quarter-turn or mirror without the producer allocating a
second pixel buffer. RITK orients clinically before handing a frame to Métis,
and other Atlas consumers can have the same need. The host keeps one pixel
mapping contract and never inspects DICOM or other format metadata.

## Decision

`metis-ui-lang` adds `ImageTransform` with identity, horizontal flip, vertical
flip, clockwise quarter-turn and counter-clockwise quarter-turn variants.
`ImagePlacement::with_transform` stores the selected transform beside the
validated crop and destination. Existing placements remain identity placements.

Rendering dispatches once at the placement boundary to a zero-sized
`ImageMapper` strategy. Each monomorphized mapper computes nearest-neighbor
source coordinates from destination centers. For extent D and source S,
pixel x selects floor((2x+1)S/(2D)). Quarter-turns swap the source extents
before scaling and reversal acts on the resulting cell index. Identity affine
placement uses the same integer path to preserve ties. The loop clips the destination first, allocates no
intermediate image, and feeds every selected pixel to the source-over
compositor. The transform does not alter the source `Arc`, so views share one
decoded frame.

This is a presentation operation only: RITK keeps DICOM parsing, voxel
geometry, clinical orientation policy and window/level decisions, and a
consumer may pass an already oriented frame or use this seam for format-neutral
pixel-grid presentation without adding DICOM knowledge to Métis.

## Alternatives

Keeping orientation in each consumer duplicates pixel indexing and makes
browser, native and software output diverge. Copying and rotating the source
before every placement adds memory traffic and defeats shared-frame ownership.
A filtered or tessellated affine transform would add interpolation, rounding
and geometry policy beyond the nearest-neighbor image placement contract; those
operations remain separate graphics increments with their own oracles.

## Threat model and limits

Image dimensions, crops and destinations are validated before mapping. Discrete
coordinate products fit `i64` for positive `i32` extents. Clipping bounds the
visited pixels by the framebuffer area.

For arbitrary affine placement, finite binary64 coefficients can span 2,098
bits when aligned as integers. A rounded inverse can misclassify rank or
move an exact boundary outside the crop. [Integer scan conversion](../../crates/metis-ui-lang/src/image/transform/inverse.rs)
uses the already locked `num-bigint` and `num-integer` in
`metis-ui-lang`. It compares the exact inverse with the binary64 overflow
midpoint. One Euclidean division per scan parameter produces integer cell
steps with nonnegative remainders. Use compact counters when the bounds
prove that every sum fits and wide counters otherwise. Both paths advance
by addition, comparison and carry. No intermediate raster is allocated.
[Public tests](../../crates/metis-ui-lang/tests/presentation/affine.rs)
exercise both counter widths and compare signed scans to independent
projected cell inequalities.

The source storage is immutable and never interpreted as a path, file or
format payload. The operation does not establish filtered affine sampling,
arbitrary affine vector paths, GPU acceleration, browser vector parity or
device-loss recovery; width-aware stroke geometry is defined by
[ADR 0030](0030-bounded-polyline-strokes.md).

## Verification

The generic orientation suite renders one asymmetric 2×3 source through all
five transforms and asserts the exact row-major pixel order, including both
axis-swapping rotations. JPEG fixtures cover two-, seven-, twelve- and
sixteen-bit gray samples plus twelve-bit RGB samples against the integer
conversion formula. The native image example presents five PNG transforms, all
eight EXIF orientations, precision conversion and arithmetic JPEG fixtures with
pixel and containment assertions. Focused `metis-ui-lang` nextest, strict
formatting and the full Metis gate apply; the manual links the visual artifact,
and real DICOM evidence stays in the RITK-owned workflow.

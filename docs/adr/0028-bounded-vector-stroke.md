# ADR 0028: Bounded vector stroke

Status: Accepted

Date: 2026-09-12

Driver: [METIS-GRAPHICS-001](../../backlog.md#METIS-GRAPHICS-001)

## Context

The format-neutral software renderer already composes rectangles, text and
validated raster images through one Iris display list. Viewer overlays and
custom application controls also need a line primitive. The operation must keep
the existing framebuffer ownership and clipping contract, remain usable by
RITK without importing DICOM semantics into Métis, and reject no valid image
because an endpoint lies outside the viewport.

## Decision

Add `metis_platform::draw_line` and `DisplayCommand::DrawLine`. The command
accepts two signed endpoint coordinates and one straight RGBA color.
Clipping takes a contiguous range of the ordered
Bresenham path. Each axis is monotone, so binary search on the first
admissible and first excluded indices bounds traversal by visible length
plus logarithmic lookup. Rounding a geometric intersection and starting
another line there can move midpoint ties. Preserve the original deltas
and seed the error by counting horizontal and vertical steps already taken.

A visible endpoint pair does not determine the original slope. Keep
`endpoints()` for the visible range and add `source_endpoints()` for the
original segment. Text placement bounds use the visible endpoints. Its two
sloping constraints use the original line equation. This preserves one
path across painting, hit tests and label exclusion, including reflected,
vertical, singleton and extreme segments. Compare crops of full surfaces
and independently count legal anchors for different glyph dimensions.

Every visited pixel uses the framebuffer's existing
source-over compositor, and no intermediate pixel storage is allocated. The
display-list `append_line` method preserves painter order and the Iris backend
continues to return a borrow of the framebuffer's storage.

This increment admits one-pixel segments. Width-aware paths with explicit caps
and joins are defined separately in [ADR 0030](0030-bounded-polyline-strokes.md)
so this Bresenham contract remains exact. Filtered affine sampling, arbitrary
affine vector paths and device acceleration remain separate operations with
their own geometry and performance evidence. RITK may use these seams for
format-neutral overlay presentation;
DICOM scanning, geometry and clinical meaning remain in RITK.

## Alternatives

Drawing lines in each application would duplicate clipping and alpha behavior
and would make visual parity depend on the caller. A floating-point clip or a
generic path tessellator would add rounding and allocation policy before the
current one-pixel contract requires it. A GPU-only path would remove the
software oracle and leave the WASM and deterministic hosts without a renderer.

## Threat model and limits

Endpoints and colors are application inputs. Widened arithmetic, finite clip
iterations and the visible-surface traversal bound prevent overflow and
off-screen work amplification. The function has no file, network, process or
authority access. The current operation does not establish device-loss
recovery, font/vector parity in a browser, or a performance advantage over
egui, GPUI or Tauri.

## Verification

At the delivery revision, `metis-platform` tests covered diagonal pixels,
translucent source-over blending and `i32`-extreme endpoints, while
`metis-ui-lang` exercised the public display command through the same
framebuffer. The current image example additionally demonstrates the bounded
polyline contract; the inspected artifact is regenerated from that example.
Focused strict Clippy, format and nextest runs now cover the segment and
polyline suites; the Windows-only native test remains skipped on unsupported
hosts.

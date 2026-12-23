# Keyed list projection

[Issue 708](https://github.com/ryancinsight/metis/issues/708) adds an explicit
viewport above the existing extent index. Under [ADR 0013](../../../../docs/adr/0013-strict-style-contract.md)
the software parser still rejects `overflow`. A style alone cannot own wheel
routing, keyboard focus or clipped painting. The host routes events to the
viewport and paints only the resulting frame. A second browser scroll offset
would allow double movement and independent scroll anchoring.

For positive measured strides (including any following gap), define P(i) as
the sum before row i. For height H and request S, clamp the scroll origin to
O = min(S, max(0, P(n) − H)). When H > 0, mount exactly the rows satisfying
P(i) < O + H and P(i+1) > O. Positive strides make the anchor containing O
unique and bound the mount count by H. The first prefix and unused suffix
are spacers. Together with the mounted strides they sum to P(n).
An empty viewport has no mounts. A zero-height content item should be removed
from the projected sequence. The lower-level index still supports zero extents.

Validate unique keys and strides before replacing the index. Preserve the first
intersecting key and its intra-row pixel, clamping that pixel on shrink. On
removal choose the next surviving old key, otherwise the previous survivor,
at its start. With no survivors reset to the start. Clamp again at the end.
Keep selection by key until removal. The focus target is the viewport, with
an active descendant only for a visible selection. Scroll never takes focus.

Use the Fenwick update for a changed measurement. Only structural replacement
scans source keys. Scrolling queries the index, visits mounted keys and
builds bindings for entering keys. Leaving the interval drops bindings,
including subscriptions, before any subsequent remount. Stage new bindings
before committing them. On failure discard staged bindings and report the
failure so the host can retry. No full-list recovery or silent partial frame.

The DOM host validates CSS dimensions and distinct IDs before presentation.
It owns the option boxes. At unit zoom reserve one bit of the 24-bit
single-precision integer range for combined coordinates. Refuse larger
projections before DOM writes. Translate the visible track by P(first) − O
in integer pixels. Position the two spacers against the outside ends of
that track. This avoids cancellation between separately rounded large CSS
coordinates. Compare weak element references in order.
Keep nodes connected while the entire sequence is unchanged. On changes,
reconnect surviving nodes in order. IDs alone would miss a remount between
presentations. Give each option a formatting context so a child margin
cannot move its wrapper or the following rows.

Exercise identical input and mutation sequences on software pixels and DOM
nodes. Compare with an independent linear layout, count builds, key scans and
subscriptions, and check retained identity, removal and empty bounds. Include
a 10,000-row capture and the 20,000-row mixed-height jump.

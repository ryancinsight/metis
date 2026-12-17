# Native controls for retained applications

Additive 0.6.0 implementation of [ADR 0024](../../../../../docs/adr/0024-native-application-host.md).
The standalone toggle previously owned its event handling and paint loop.
A set of controls needs one focus owner, one capture owner, and one ordered
route to the application. Reusing the native host keeps both desktop and
offscreen consumers independent of a browser. An additional toolkit would
bring a second input loop. Independent per-widget event loops would make
release and Tab order depend on delivery order. The general shared
DOM/application lifecycle remains a separate roadmap decision.

A panel owns a bounded ordered list of stable control identities and a
typed change callback. Only user changes invoke it, in input order, before
the next event. Callback writes validate the destination and its domain
without synthesizing input. Errors propagate through the host. An enabled
left press owns the release until cancellation. Focus loss, capture loss,
geometry changes and disabling the owner invalidate the press. Dragging a
slider commits each visited step. Cancellation stops further changes.
Tab cycles through enabled controls and brings the focus into view.
Assistive actions pass through the same enablement and value rules.

For a slider with n equal intervals over a positive span s, the tick at
offset x is floor((x*n + floor(s/2))/s), after clamping x to [0,s].
This is monotone, reaches both endpoints, and breaks half ties upward.
The reverse map interchanges n and s. Between adjacent representable
ticks on a short track, keys still reach every value. Releasing a thumb
without moving it preserves even a value between addressable pixels.

Rows are disjoint half-open rectangles. Repaint first replaces the
complete row with an opaque background, then clips all its ink to that
rectangle. By induction a partial frame therefore equals a fresh rendering.
Geometry changes invalidate the whole frame. An idle batch neither paints
nor rebuilds the native accessibility projection.

Acceptance uses the public driver for exact retained bytes, focus, ordered
updates, invalid configuration, accessibility, extremes and drag loss.
The native example checks the same linked controls in a live session on
AppKit, Win32, X11 and Wayland. Browser apps retain their existing hosts.

## Fields, choices and reusable layouts

This additive 0.6.0 extension keeps one application, event stream, focus,
capture and drawing surface. A layout declaration compiles once into a
tree of indices into the existing control list. Tabs retain every page.
Only visible items participate in traversal, hit testing and accessibility.
The old panel constructor supplies a single column. Nesting rows, columns,
grids and tab pages avoids a separate window per component and allows a
single responsive form definition to run in all desktop adapters.

A grid with available width W, c columns and gap g has usable width
S = W - (c - 1)g. Cell k spans [floor(kS/c), floor((k+1)S/c)) translated
by kg. Widths therefore differ by at most one pixel and the final right
edge is exact. Each next band begins after its tallest child. Reduce c
until each cell can accommodate its minimum width, down to one column.
Tab buttons use the same partition without a gap. An open dropdown
expands its own cell so choices cannot cover or click through a sibling.
Reflow cancels a captured press and repaints the full surface.

One selected index enforces exclusivity in each group. A dropdown has
a separate tentative index. Only a committed change invokes the callback.
Radio buttons and tabs follow arrow focus. The existing portable provider
has radio and combo roles. Tabs use selected buttons inside a navigation
group. Allocate stable child IDs outside the application's set, counting
all options and all pages against the provider's node limit.

Text fields hold a single UTF-8 line within the accessible value limit.
Both selection endpoints use the same UAX #29 segmenter as
[ADR 0014](../../../../../docs/adr/0014-input-controls.md). The direct
dependency belongs to the non-WASM platform target. The browser retains
its own UTF-16 selection policy. Native offsets count UTF-8 bytes. Re-segment
after replacement because adjacent clusters may join across a splice.
A panel passes the prefix ending at its caret to `last_grapheme_start`.
The native form passes its entire identifier. Both use the same boundary
without a second registry dependency or a scalar-only shortcut. A byte
limit still belongs to the field that admits the edit. The paired driver
tests distinguish combining marks, joined emoji, flags and skin tones.
Composition previews leave the value unchanged until commit. Reject
invalid edits atomically. An empty composition keeps the selection visible.
A rejected update keeps both the last accepted preview and the IME's
ownership of editing keys until commit or cancellation. A zero-sized
window cancels the pending press, preview and composition. While suspended,
focus loss still clears focus. Ordinary input and presentation resume
only after a positive resize, which redraws the whole panel.

The copyable change carries a text marker.
The callback reads the committed value by reference. The caret and
pointer use the same font advances as text painting.

Public driver tests check exact changes, composition, selection, cancellation,
geometry, redraws, hidden nodes and invalid declarations. The live form
example runs inside the existing desktop matrix. Browser support remains
on its separate engine and embedded-host checks.

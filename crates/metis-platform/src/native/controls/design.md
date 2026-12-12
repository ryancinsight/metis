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

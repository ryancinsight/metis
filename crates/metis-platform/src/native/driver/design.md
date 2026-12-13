# Native application automation (0.6.0, additive)

An application test needs to deliver a finite sequence of inputs and inspect
the state **between** batches. Waiting on a system window or browser introduces
another event queue, focus owner and clock. A recording surface that substitutes
empty input after exhaustion can spin indefinitely. Instead the caller owns
each synchronous step of a `NativeDriver<A>` for an existing `NativeApplication`.
No automation listener, alternate UI model or browser fallback is involved.

## Contract

The installed loop and the driver share event admission, terminal precedence,
application dispatch, accessibility accounting and damage selection. The driver
owns its application exclusively. A caller may read it, never dispatch around
the driver. A batch above the platform limit changes nothing. Every admitted
batch, including an explicit empty tick, goes to the application exactly once.
No step sleeps or advances a virtual clock. Close, destruction, application
exit and errors after dispatch end the session. A terminal batch publishes
nothing. After a failure only the previous successful presentation is evidence,
since an application may already have mutated its own state.

One tightly packed RGBA plane retains the presentation. For a fixed extent,
let D be reported damage intersected with the frame. The next plane equals
the rendered buffer inside D and the preceding plane outside D. The first
presentation and any change of extent require full coverage. Induction gives
equality with a full redraw whenever the application covers every changed
pixel. Copying the whole application buffer after every input would conceal
underreported damage. The driver retains the latest native tree independently
of paint and leaves selector conventions to the application. The demo uses
its current semantic tree and the same authored IDs as its native bridge.

## Acceptance

Given the real form, compare every channel against its packed pixels after
pointer, text and resize batches. Reject oversized input before mutation and
test terminal precedence, failed transitions and subsequent calls. Replay
semantic actions through the supervised child and require exact values and
audit counts. Keep WebDriver scenarios for actual browser behavior. Physical
input delivery, window composition and browser conformance each require their
own installed host.

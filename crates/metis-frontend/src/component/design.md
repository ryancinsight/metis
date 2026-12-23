# Component state and mount lifetime

[ADR 0065](../../../../docs/adr/0065-keyed-component-ownership.md) defines
the lifetime boundary for [#703](https://github.com/ryancinsight/metis/issues/703).

## Ownership and dispatch

A component owns domain state. Its message type describes accepted inputs.
Its view can borrow that state for the duration of projection. Clinical edits
replace the complete capture and invalidate the prior outcome. Handshake,
calculation and cancellation outcomes remain distinct. Native preedit stays
transient and a failed paint restores the previous preedit. Greeting submission
keeps the exact untrimmed name. Neither view can change a component.

Each mount owns a component, concrete bindings and at most one pending effect.
Bindings may be a tuple of a store subscription and a host listener. Use their
existing drop behavior. Avoid strong cycles from callbacks to their owner.
The host starts work, transferring its cancellation action to the mount.
The effect receives a single-use ticket. Schedule completion after dispatch
returns. No lock, mutable collection borrow or UI borrow crosses an await.
A callback that tears down a host must finish releasing its borrow before
another callback dispatches. Cleanup actions are infallible and non-reentrant.
Dispatch by key alone is synchronous. Delayed work must carry a ticket.
A retained host callback must target its original owner by weak reference
or verify its page epoch before dispatch. Never look up a new owner by an
old callback’s key alone.

## Browser exchange lifetime

The page owns the authenticated client, connection epoch and single task slot.
A submission borrows that slot exclusively until the correlated reply and
any associated result event have been consumed. Fragment dispatch and a
second submission stay excluded throughout. The component owns permission
to publish the result. Any field edit, including invalid input, immediately
cancels that permission and clears the loading indicator. Preserve previous
explorer rows. The page drains the outstanding exchange under its deadline.
On the current page, return the client to its slot or disable the bridge on
transport failure, then release that task’s slot. A superseded ticket cannot
write the outcome, event text or explorer rows. On page teardown, advance
the epoch and cancel the transport task as well. Old tasks must never clear
a new page’s slot. Preserve the existing checks on reply and event identity.

## Invariants

Let M map live keys to mounts, O be display order and F be optional focus.
O contains every key of M exactly once. F is absent or belongs to M.
Keys must have stable, consistent ordering and equality throughout membership.

- Mount checks absence before creating a binding and appends its key once.
  An unavailable key cannot receive a message or focus. A failed lookup or
  duplicate leaves the previous state unchanged. A fallible factory stages
  bindings before publishing membership. Store subscription calls back
  immediately. Capture that value locally without re-entering the collection.
  Reject an inactive handle at the subscriber limit or a failed DOM attach.
  Drop staged handles on failure, leaving M, O and F unchanged.
- A reorder first verifies equal cardinality, membership and uniqueness.
  Injection between equal finite sets is a bijection. Only then replace O.
  Keep M, F, bindings and pending work unchanged.
- Focus is local to one collection. The host projects F to a real control.
  Removing a different key preserves focus. Removing F clears it before
  cleanup. A remount starts unfocused. Preserve the exact focused child
  across reorder, reconciling actual browser focus outside the mutable
  borrow. No reorder may steal focus from outside the collection.
- Starting work replaces and cancels any earlier work. An ordinary update
  invalidates work before changing state. A fresh strong allocation identifies
  each effect. The ticket holds only a weak identity. An outstanding weak
  reference prevents reuse of that allocation even after cancellation.
  Equality with the current allocation is necessary and sufficient for
  ownership freshness. Wire and epoch checks remain independent. Consume the ticket and disarm cancellation on success. A stale
  ticket cannot consume a newer action or change the view.
- Removal erases membership, retires the effect before cancellation and
  drops bindings once. Dropping the collection also disposes remaining mounts.
  The browser epoch still rejects work from an earlier page.

## Host observations

Test immediate store delivery and refused attachment at capacity. Attempt
a delivery from another owner and a late one with a replacement in flight.
Neither may disarm the replacement. In the real browser, delay an authorized
calculation, edit before reply and verify that no obsolete result, event or
row appears. Submit again on that session and observe the new result. Also
stop and remount with a request outstanding. Keep the native adapter in
`metis-app` above `metis-platform` to preserve dependency direction.

Given distinct form inputs or greeting names at two keys, focus one component,
start work and reverse their order. Verify projected order, values and focus.
Remove the focused component, notify the source, remount its key and deliver
the old result. Check the replacement stays fresh and receives its own result.
Count actual notifications, detachments and cancellations. Drop the collection
with work outstanding. Verify silence on the next source change.

Use the same traces with real software layout and raster output and with
browser nodes, listeners and active focus. Check the shipping starter submit
and clinical request paths separately so fixture behavior cannot mask a
disconnected host. A full list projection is tracked by
[#708](https://github.com/ryancinsight/metis/issues/708).

## Reproduce

Run `cargo nextest run --locked -p metis-starter --example ownership`
for the software renderer. Use the same invocation with `--release` for
the optimized build. The order test enumerates 341 candidate sequences of
length zero through four on three live keys and one absent key. Exactly
3! = 6 preserve the live set with no duplicates.

For the DOM run `python scripts/browser_components.py --build`, then
`python scripts/browser_components.py --engine chromium --driver-url http://127.0.0.1:9515 --headless`
with ChromeDriver listening there. The script runs the shipping starter and
the ownership example in separate documents. CI also exercises Firefox and
WebKit. The additional [exchange check](../../../../scripts/browser_component_exchange.py)
uses `python scripts/browser.py build`, `cargo build --locked -p metis-app` and
`python scripts/browser_component_exchange.py --app target/debug/metis-app --driver-url http://127.0.0.1:9515`.
It launches a fresh service at the WebSocket port admitted by the workbench
content security policy.

## Numerical drafts in the native demo

The software frontend owns the exact text of the three numerical controls.
One decimal point or an incomplete exponent can be a useful editing state.
Formatting a parsed number after each keystroke would discard that state
and trailing zeros. The existing binary64 request stays unchanged.

- Given a new capture, seed each draft with the round-trip input formatter.
  A focus change selects the new field and cancels the previous preedit.
  Selections index ASCII number text, so every byte boundary is a character
  boundary. The maximum accommodates a signed round-trip scientific value.
- Given any changed draft, invalidate the result before repaint. Only a
  complete finite triple replaces the captured numbers. Patient edits keep
  every draft. Reject incomplete submissions locally without using the prior
  capture or closing the session. The backend retains all domain bounds.
- Given an accessibility replacement, keyboard edit or IME commit, project
  the same text into the value and pixels. Units belong to the name.
  Preedit stays outside the value and cannot submit.

The public native process and window plans check edits against independent
rates, a fresh audit sequence, rejection, correction and result invalidation.
The native driver checks focus, selection, paint and composition.

### Native control parity

A theme selection and a numerical capture are independent. The selector owns
one of the four WebView2 values. Resolve System against the most recent host
appearance, with Light for no preference. Explicit choices ignore host changes.
Only one popup may be open. Cancellation restores focus without selecting a
different value. Theme changes preserve drafts, selection and audit results.

The WebView2 fields have a minimum of zero and accept arbitrary fractions.
Mirror the unit increment on arrow keys and adjacent buttons. Do the edit
in decimal to avoid binary cancellation when decrementing 1.2 to 0.2.
Parse the written coefficient before rounding. For example,
`10000000000000001e-16` minus one is `1e-16`, even though parsing the
draft as binary64 first would yield one. The 24-byte limit bounds the
coefficient. Round the stepped result once at the capture boundary.
In an empty field Up starts at 1 and Down at 0. Up from below the
minimum returns to 0. Preserve a malformed nonempty draft and refuse a
unit step outside the consecutive integer range of binary64. These last
two guards differ from Chromium, which can reset a partial exponent to
1 or display a decimal step that the binary64 request cannot distinguish.
Incomplete drafts never recover a hidden previous value. Every changed step
uses the same atomic capture and invalidation path as typing. The supervised
window test checks edits interleaved with selection and repeat submission.

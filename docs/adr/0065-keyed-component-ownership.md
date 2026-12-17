# 0065 — Keyed component ownership

Status: Accepted

## Context

[METIS-COMPONENT-001](https://github.com/ryancinsight/metis/blob/01b90d2eac64a5c58da16bae7344f3fd87164383/backlog.md#METIS-COMPONENT-001) and
[#703](https://github.com/ryancinsight/metis/issues/703) require clinical and
starter applications to share a lifecycle. The [earlier proposal](https://github.com/ryancinsight/metis/pull/487)
left browser projection and keyed children open. Its proposed number now
belongs to [property transitions](0060-bounded-property-transitions.md).

## Decision

Use one Rust component per mounted key. A component owns its fields, applies
a typed message with exclusive access and exposes a borrowed view. The host
owns transport, effect scheduling and projection. The same clinical transition
handles committed inputs and results in synchronous and asynchronous clients
and in the DOM. The starter uses its existing Rust greeting. Preserve the
[clinical invalidation rules](0004-form-state.md), [starter page](0050-starter-application.md),
browser epoch, capability checks and host error types.

A single root may own its component directly. A collection owns mounts by
stable key, a separate permutation for display order and optional focused key.
A mount retains its concrete binding handles and one replaceable pending
effect. Dispatch invalidates earlier work. For a browser submission,
cancel the right to publish on edit. The page drains the correlated exchange
to recover its client and cancels the transport on page teardown. Only the current effect can apply
its result. Reordering changes neither identity nor focus. Removal clears
focus, revokes work, cancels it and drops the handles exactly once.

The [ownership design](../../crates/metis-frontend/src/component/design.md)
specifies rejection, cleanup order and the shared host tests. It does not
change layout, the IPC protocol, virtual list overflow policy or window
ownership. Component APIs target the 0.7.0 source milestone.

## Alternatives

- [Iced 0.14](https://docs.rs/iced/0.14.0/iced/) separates messages, update,
  view, tasks and subscriptions. Adopt explicit transitions. A second task
  runtime would duplicate Moirai and the browser session's cancellation rules.
- [Freya hooks](0003-framework-conformance/freya.md) provide reactive state and
  dependency discovery. Position in a render or hook sequence cannot identify
  a row through a permutation. Use named fields and explicit store subscriptions.
- [Rune](0003-framework-conformance/rune.md#adoption-decisions) couples keyed
  mount lifetime with generation checks. Adopt that identity rule. A fresh
  allocation per pending effect avoids numeric wraparound and per-key history.
- A single DOM tree for all hosts forces a rebuild or adds structural patching
  to a retained form. Borrowed typed views allow native text buffers and the
  browser write cache to keep their current invalidation rules.

## Consequences and verification

The component type fixes the message and view at compile time. Independent
effect streams need separate owners. Host adapters must project focus changes
and release their native or DOM bindings. Cancelling a local task cannot
reverse a request the backend already accepted.

Exercise the same application traces against software pixels and a live DOM.
Reject invalid permutations atomically, cross-owner delivery, stale results
after replacement, edit, removal and remount. Observe listener and cancellation
counts, current results, focused target and state after each transition.
Keep installed assistive technology and platform qualification separate.

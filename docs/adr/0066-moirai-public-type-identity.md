# 0066 — Preserve Moirai type identity across a Metis release

Status: Proposed

Change class: [major], pre-1.0 minor increment under [ADR 0062](0062-eunomia-010-public-layout-identity.md)

## Decision requested

Approve one coordinated source migration for [#795](https://github.com/ryancinsight/metis/issues/795).
Moirai owns the transport and platform types. Metis should keep using those
types directly. Require a new minor line for each pre-1.0 public package
whose exposed provider types change. Keep existing releases intact. This
proposal changes no dependency or release authorization.

## Why a patch is insufficient

At [60d32217](https://github.com/ryancinsight/metis/tree/60d32217aaa05afee7468b2684eaedbd59693fd2),
a clean source resolution fails because the manifest requires Moirai Core
0.14 and the Git default branch offers 0.15.1. The checked-in lock still
selects 342cda34. See [#722](https://github.com/ryancinsight/metis/issues/722).

[The IPC API](../../crates/metis-ipc/src/quic.rs) accepts a provider stream
and exposes provider configuration and error types. Two resolved packages
can define distinct Rust types with identical names. In a separate consumer,
the following function compiles against the locked source and QUIC 0.12.0.

```rust
pub fn transport(stream: moirai_quic::QuicStream) -> metis_ipc::QuicIpcTransport {
    metis_ipc::QuicIpcTransport::new(stream).expect("accepted stream")
}
```

Against the trial migration, retaining the old Git requirement fails
resolution. Pinning the caller's QUIC dependency to the old revision
342cda34 allows both packages to resolve and produces E0308 at the
constructor. Selecting the same 0.13.0 package as Metis compiles unchanged.
The [native platform](../../crates/metis-platform/src/native/window.rs)
also re-exports PAL types such as WindowConfig. Review Windows and other
target-specific exports before fixing the package list.

## Proposed migration

1. Inventory public arguments, results, trait bounds and re-exports on each
   target. Include downstream packages that expose the affected types.
2. Select one source per public provider type. Update workspace requirements,
   affected package versions, internal consumers, locks and migration notes
   atomically. Callers should resolve QUIC and PAL from the same source and
   compatible release as Metis. Check identity with Cargo package IDs.
3. Verify the old caller, the rejected mixed caller and the migrated caller.
   Compare the public API against a reproducible locked baseline and record
   any failure of unlocked comparison separately. Run native transport,
   Windows PAL, WebAssembly and clean external consumer checks. Rehearse
   registry-only packages separately before any release.

Holding the old revision can preserve existing callers during migration but
leaves the provider update outstanding. Parallel Metis stream types would
duplicate transport ownership. Casting a live handle between implementations
would assume an unsupported layout and lifetime contract. Prefer coordinated
caller updates without a second transport implementation.

## Evidence and limits

In an isolated archive of 60d32217, the trial selected
[Moirai 6ded4895](https://github.com/ryancinsight/Moirai/tree/6ded489540a162209d4e81fc934b54c4d316b00c).
Core, executor, transport, PAL and async used 0.15.1, HTTP 0.15.0 and
QUIC 0.13.0. A fresh default-feature consumer of frontend, starter and
web compiled for macOS arm64 and wasm32-unknown-unknown. The default
run passed 98 Core tests and 121 Backend and IPC tests. The separate
no-default run passed 121 Backend and IPC tests. The normal workspace graph
contained Aequitas 0.14.4 alone. Through metis-gpu and Hephaestus WGPU it
still included Moirai Core and Executor 0.12.1 and PAL 0.12.2 alongside
0.15.1. Track those dependencies independently in
[Hephaestus #703](https://github.com/ryancinsight/hephaestus/issues/703).
These experiments do not establish Windows behavior or registry availability.

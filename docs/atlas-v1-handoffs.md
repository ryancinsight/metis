# metis Atlas v1 release handoffs

Atlas audited [`6e67f4c2`](https://github.com/ryancinsight/metis/commit/6e67f4c261a16be045ac667b277b8ea667a4c567) on 2026-12-02. Default [`6e67f4c2`](https://github.com/ryancinsight/metis/commit/6e67f4c261a16be045ac667b277b8ea667a4c567) matched the audited gitlink. Start with **0.5.x → 0.6.x → 0.9.x on its host ladder** and choose exact package candidate numbers through the local release plan.

[Atlas provider and consumer contracts](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/README.md#provider-changes-and-consumer-acceptance) · [Atlas patch sprint checklist](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md) · [Full crate dependency inventory](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/dependencies.tsv)

## Dependency backlog

- Incoming gates **F03, F05, F11, F16**. Inspect the actual dependency version, source and activated feature before changing a product path.
- Outgoing gates **F17**. Qualify Moirai WebView/PAL on Windows, Apple and wasm as selected. Run Metis rejected-frame readback and AsterSlice viewer/Electra readback as the dependents.

## Release checklist

- [ ] Select the next local patch or an existing artifact for evidence-only work. Record the source, resolved crate graph and acceptance target for host install, events, lifecycle, display and permission contracts.
- [ ] Close the required incoming gates for the selected crate and run the normal product path. Record native target/device, independent oracle and clean consumer evidence where required.
- [ ] Close the named outgoing handoffs. Record the reviewed artifact or Git revision, consumer lock, enabled feature and acceptance output. Repeat when a dependency or support claim changes.
- [ ] Close the next local minor gate with the compatible provider adoption and publish rehearsal where applicable. Record an individual row for each additional patch sprint and use the local release ledger for the package version.
- [ ] At beta freeze the supported crate, file, binding or application contracts. At RC rerun required consumer and platform paths against the exact release artifacts. Promote the stable line when its local and Atlas handoff exits pass.

## Atlas sprint checkpoints

Use these integration sprint numbers when recording cross-repo evidence. Add the actual local package version, exact revision and target in the same record. The member’s release ladder determines which local patch or minor carries each change.

| Atlas sprint | Deliverable or consumer proof |
| --- | --- |
| [v0.1.2](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v01x--establish-the-scope-exact-baseline-and-owners) | Check Atlas pin vs local release branch and record any source or manifest drift. |
| [v0.2.3](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v02x--freeze-the-first-provider-contracts) | Prove Themis topology fallback, affinity and deterministic failure behavior (F03). |
| [v0.2.4](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v02x--freeze-the-first-provider-contracts) | Prove Melinoe branded disjoint partitions and the declared atomic target floor (F03). |
| [v0.2.5](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v02x--freeze-the-first-provider-contracts) | Prove Mnemosyne alignment, ownership, reclamation and failure rollback under its real callers (F03). |
| [v0.2.6](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v02x--freeze-the-first-provider-contracts) | Qualify Hermes scaled CSR ISA dispatch with independent CPU reference and fallback (F03). |
| [v0.4.0](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v04x--qualify-runtime-data-and-tensor-adoption) | Select the Moirai runtime/parallel/sync and host/transport cohorts (F04/F05). |
| [v0.4.2](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v04x--qualify-runtime-data-and-tensor-adoption) | Verify Consus archive filter order, format tolerance and malformed-input handling (F11). |
| [v0.4.8](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v04x--qualify-runtime-data-and-tensor-adoption) | Qualify Moirai WebView artifact and Metis host event/IPC adoption on actual targets (F05/F17). |
| [v0.5.6](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v05x--release-the-contracts-currently-holding-downstream-products) | Qualify Iris coordinates, field stride/order and unit readback in Metis, RITK and Electra (F16). |
| [v0.5.7](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v05x--release-the-contracts-currently-holding-downstream-products) | Qualify Metis installed host lifecycle and capture real OS/device artifacts (F17). |
| [v0.6.0](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v06x--exercise-the-assembled-product-paths) | Run AsterSlice multi-series open, orientation, measurement, de-identification, export and reopen (F17/F18). |
| [v0.7.1](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v07x--qualify-cross-product-interoperability-and-distribution) | Dry-run the exact publishable package closure or rebuild the declared Git source from an external checkout. |
| [v0.9.3](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v09x--prepare-stable-candidates-and-the-graph-freeze) | Compare the supported public API and file compatibility against the local release baseline. |
| [v0.9.4](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v09x--prepare-stable-candidates-and-the-graph-freeze) | Install the declared artifacts independently and retain consumer feature, version and source evidence. |

## Crates at the audited pin

| Package | Version | Publication setting | Local required dependencies |
| --- | --- | --- | --- |
| [`metis-app`](https://github.com/ryancinsight/metis/blob/6e67f4c261a16be045ac667b277b8ea667a4c567/crates/metis-app/Cargo.toml) | 0.5.0 | publish permitted by manifest | `metis-backend`, `metis-core`, `metis-frontend`, `metis-ipc`, `metis-platform`, `metis-ui-lang` |
| [`metis-backend`](https://github.com/ryancinsight/metis/blob/6e67f4c261a16be045ac667b277b8ea667a4c567/crates/metis-backend/Cargo.toml) | 0.5.0 | publish permitted by manifest | `metis-core`, `metis-ipc`, `metis-platform` |
| [`metis-cli`](https://github.com/ryancinsight/metis/blob/6e67f4c261a16be045ac667b277b8ea667a4c567/crates/metis-cli/Cargo.toml) | 0.5.0 | publish=false | `metis-core`, `metis-platform` |
| [`metis-core`](https://github.com/ryancinsight/metis/blob/6e67f4c261a16be045ac667b277b8ea667a4c567/crates/metis-core/Cargo.toml) | 0.5.0 | publish permitted by manifest | — |
| [`metis-frontend`](https://github.com/ryancinsight/metis/blob/6e67f4c261a16be045ac667b277b8ea667a4c567/crates/metis-frontend/Cargo.toml) | 0.5.0 | publish permitted by manifest | `metis-core`, `metis-ipc`, `metis-platform`, `metis-ui-lang` |
| [`metis-fuzz`](https://github.com/ryancinsight/metis/blob/6e67f4c261a16be045ac667b277b8ea667a4c567/fuzz/Cargo.toml) | 0.0.0 | publish=false | `metis-core`, `metis-ipc`, `metis-platform`, `metis-ui-lang` |
| [`metis-host`](https://github.com/ryancinsight/metis/blob/6e67f4c261a16be045ac667b277b8ea667a4c567/crates/metis-host/Cargo.toml) | 0.5.0 | publish=false | — |
| [`metis-ipc`](https://github.com/ryancinsight/metis/blob/6e67f4c261a16be045ac667b277b8ea667a4c567/crates/metis-ipc/Cargo.toml) | 0.5.0 | publish permitted by manifest | `metis-core` |
| [`metis-platform`](https://github.com/ryancinsight/metis/blob/6e67f4c261a16be045ac667b277b8ea667a4c567/crates/metis-platform/Cargo.toml) | 0.5.0 | publish permitted by manifest | `metis-core` |
| [`metis-python`](https://github.com/ryancinsight/metis/blob/6e67f4c261a16be045ac667b277b8ea667a4c567/crates/metis-python/Cargo.toml) | 0.5.0 | publish permitted by manifest | `metis-backend`, `metis-core`, `metis-platform`, `metis-ui-lang` |
| [`metis-starter`](https://github.com/ryancinsight/metis/blob/6e67f4c261a16be045ac667b277b8ea667a4c567/crates/metis-starter/Cargo.toml) | 0.5.0 | publish permitted by manifest | — |
| [`metis-ui`](https://github.com/ryancinsight/metis/blob/6e67f4c261a16be045ac667b277b8ea667a4c567/Cargo.toml) | 0.5.0 | publish permitted by manifest | — |
| [`metis-ui-lang`](https://github.com/ryancinsight/metis/blob/6e67f4c261a16be045ac667b277b8ea667a4c567/crates/metis-ui-lang/Cargo.toml) | 0.5.0 | publish permitted by manifest | `metis-core`, `metis-platform` |
| [`metis-web`](https://github.com/ryancinsight/metis/blob/6e67f4c261a16be045ac667b277b8ea667a4c567/crates/metis-web/Cargo.toml) | 0.5.0 | publish permitted by manifest | `metis-core`, `metis-frontend`, `metis-ipc` |
| [`metis-webview-page`](https://github.com/ryancinsight/metis/blob/6e67f4c261a16be045ac667b277b8ea667a4c567/crates/metis-webview-page/Cargo.toml) | 0.5.0 | publish permitted by manifest | — |

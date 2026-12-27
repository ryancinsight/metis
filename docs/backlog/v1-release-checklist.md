# Metis release sprints through 1.0.0

Reviewed against [main at 6e67f4c](https://github.com/ryancinsight/metis/commit/6e67f4c261a16be045ac667b277b8ea667a4c567)
on 2026-12-02. The [backlog](../../backlog.md) owns item status and
[ADR 0063](../adr/0063-release-scope-1-0.md) owns the release scope.
A **Source** row has a version observed on the first-parent Cargo manifest.
A **Reconstructed** row is retrospective contract work, linked to its
source or documented evidence. Its sprint number was never observed as a
manifest version on that line. Registry status is separate. An unchecked
row is an active plan and closes only with exact-revision evidence. Record
each external hold with an owner and an observable re-open condition.

## Active targets 0.7.1 platform and 0.7.0 desktop

### Installed desktop

- [x] [patch] Verify all 50 backend tests from source and from the normalized archive. Admit the four native QUIC edges by owning package, dependency kind, target and registry.
- [x] [minor] Run [the installed form](https://github.com/ryancinsight/metis/actions/runs/52037586303) on AppKit, Win32, X11 and Wayland. Check independent OS input separately from the application driver. Verify [focus acquisition](https://github.com/ryancinsight/metis/actions/runs/52050452040/job/160940013429) and show the last 20 lines of each startup log on failure.
- [x] [minor] Publish platform, backend and application in that order, verify each download with a fresh consumer and dispatch [the registry replay](https://github.com/ryancinsight/metis/actions/runs/52057552164) with `registry_desktop` enabled for [#769](https://github.com/ryancinsight/metis/issues/769).

#### Desktop receipts

On 2026-12-27 the three named CI releases used [the merge of #775](https://github.com/ryancinsight/metis/commit/6f979b24ed99703073d7610e1c1e0e9051a1eab7).
Each download matched the non-yanked index checksum and Git revision.
All 221 source files matched Git byte for byte, including the original
manifests. Normalized manifests and locks use only registry dependencies.

| Package | CI upload | Files | SHA-256 |
|---|---|---:|---|
| [metis-platform 0.7.1](https://crates.io/crates/metis-platform/0.7.1) | [Upload](https://github.com/ryancinsight/metis/actions/runs/52039703977) | 151 | `ac5d6841071f59f7c854d5e60f3bbf49a2aa93446601d09ddb35037208a61494` |
| [metis-backend 0.7.0](https://crates.io/crates/metis-backend/0.7.0) | [Upload](https://github.com/ryancinsight/metis/actions/runs/52046778337) | 37 | `41aa200407e79f6c1bdb2624a4d74130f97b0d14863d5d198f135bdc5f433f3e` |
| [metis-app 0.7.0](https://crates.io/crates/metis-app/0.7.0) | [Upload](https://github.com/ryancinsight/metis/actions/runs/52053146282) | 33 | `bbb857e6370881a94da028539501fbcf51a8f7942f4581d1777ea7dc7131ee10` |

Both libraries passed 229 applicable API checks each, with 31 skipped.
The application has no library API. The downloads passed 237 platform
tests, 50 backend tests, two backend doctests and 66 application tests.
One fresh lock covered the five libraries with default, desktop-only
and combined features. A separate lock covered backend calculations
and invalid inputs. Both consumers passed in debug and release.

Outside the repository, locked release and unlocked debug installations
of the browser-free application completed seven supervised steps. Return
and click produced audit records 2 and 3. The local [AppKit probe](../../scripts/native_input/appkit.swift)
also targeted the release installation with OS events and read four
frames through ScreenCaptureKit, including 1800 × 1400 after resize at
2×. It closed the window through Accessibility and verified process exit.

The [hosted matrix](../../.github/workflows/native-transport.yml) checks
application-directed input on all three systems. It also drives Win32
and X11 windows at 900 × 700, a native Wayland client under nested Sway
at 1800 × 1400 and the window driver under headless Weston at 1600 × 1200.
Hosted macOS uses the driver. The virtual displays and synthesized input
do not establish physical keyboard, monitor or device compatibility.

### Registry libraries

- [x] [patch] Preserve the [structured coverage report](https://github.com/ryancinsight/metis/issues/762) for all consumer modes and the existing debt baseline.
- [x] [patch] Generate the [independent consumer](https://github.com/ryancinsight/metis/issues/761) from the five release declarations outside the checkout. Verify [package and feature identity](https://github.com/ryancinsight/metis/issues/759) and the lock ownership check.
- [x] [patch] Verify [#758](https://github.com/ryancinsight/metis/issues/758) against integer areas and binary64 neighbors in both profiles.
- [x] [minor] Rehearse the five normalized archives and run [the consumer](../../scripts/registry-consumer/README.md) with default, desktop-only and combined features. Check the 0.5 to 0.7 API migration against published locks.
- [x] [minor] Confirm the [six Moirai uploads](https://github.com/ryancinsight/Moirai/issues/976), then core, IPC, platform, UI language and frontend. Compare every public archive with its source revision and check fresh resolution for [#748](https://github.com/ryancinsight/metis/issues/748).
- [x] [patch] Record the [locked comparison](https://github.com/ryancinsight/metis/issues/750) verdict, archive checksum and fresh resolution for all five named library releases.

### Registry receipts

On 2026-12-23 GitHub Actions published the five libraries from
[the merge of #760](https://github.com/ryancinsight/metis/commit/768d6b637ddca80bf218f4fced5f7fa6cdac5033)
after the [six Moirai releases](https://github.com/ryancinsight/Moirai/issues/976#issuecomment-8005620283).
The [source checks](https://github.com/ryancinsight/metis/actions/runs/51415755182)
ran on the same tree. Each crates.io download matched its non-yanked
index checksum and Git revision. The 375 tracked files in those archives
matched Git byte for byte, including manifests, fonts, source and tests.

| Package | CI upload | SHA-256 |
| --- | --- | --- |
| [metis-core 0.7.0](https://crates.io/crates/metis-core/0.7.0) | [51421622169](https://github.com/ryancinsight/metis/actions/runs/51421622169) | `1dee448859f3d613485a6334775576d366c76f52f11f142530cfe0ecf51315fc` |
| [metis-ipc 0.7.0](https://crates.io/crates/metis-ipc/0.7.0) | [51423367681](https://github.com/ryancinsight/metis/actions/runs/51423367681) | `5561602f47e4adcd72341282c4cb752df1cdae5242ed2fc11fb733eadb52425b` |
| [metis-platform 0.7.0](https://crates.io/crates/metis-platform/0.7.0) | [51423367532](https://github.com/ryancinsight/metis/actions/runs/51423367532) | `34b6f747c01efeb8adbec634ed7fd446fb630cc8aa879dfe0cbf8f65b5db5a1c` |
| [metis-ui-lang 0.7.0](https://crates.io/crates/metis-ui-lang/0.7.0) | [51426966509](https://github.com/ryancinsight/metis/actions/runs/51426966509) | `7883e28541d1f59cccdc69ac78f26668e53667acfb81926be6242d517c76923b` |
| [metis-frontend 0.7.0](https://crates.io/crates/metis-frontend/0.7.0) | [51442130326](https://github.com/ryancinsight/metis/actions/runs/51442130326) | `7a6d05d302ad5687145152b89e43d0f79ab51ccd94d0727c540a8f07d016d10d` |

The locked API checks compared core and platform with 0.5.1 and the
other libraries with 0.5.0. Four libraries passed all 229 applicable
checks under patch rules. Platform passed 228. The
[remaining check](https://github.com/ryancinsight/metis/actions/runs/51423367532/job/158898815833)
identified the old `Color` struct at two paths. The move to 0.7.0
accounts for the [breaking Iris migration](../../CHANGELOG.md#breaking).
No re-export exemption applied.

With Rust 1.97 the downloaded archives passed 722 default tests and 56
doctests. Platform also passed 236 desktop-only tests. Its optimized runs
passed 232 default, 236 desktop-only and 236 combined tests. A fresh
[application](../../scripts/registry-consumer/README.md) resolved 394
registry packages with no local overrides. The lock and downloaded bytes
matched all eleven receipts. The registry QUIC provider retains its own
0.12 dependencies alongside the new providers.

On macOS the application ran in debug and release with defaults, desktop
alone and both together. Starting with 20,000 rows, each run compared 11
frames against a linear traversal and verified 27 mounts and 243,696 RGBA
pixels. No subscription remained after disposal. The two font weights
accounted for 42,160 text pixel comparisons per run. Windows GNU, Linux and WebAssembly checks covered
compilation. [Installed desktop qualification](https://github.com/ryancinsight/metis/issues/629)
remains separate.

### CLI 0.6.1

- [x] [patch] Verify the default [desktop icon](../manual/distribution.md#desktop-icons) and custom artwork in the Windows resource writer, macOS bundles and Linux launcher.
- [x] [patch] Verify the default Windows group, MSI stream and application-owned group. Inspect both [window titles and Alt+Tab previews](../../gap_audit.md#default-desktop-icons-patch).
- [x] [patch] Compile all [parser targets](../../fuzz/README.md) and verify the 4,096-file Linux archive boundary after including generated artwork.

### Workspace 0.6.0

- [x] [minor] Share native Backspace boundaries and guard pending input against submit, cancellation and focus changes ([#694](https://github.com/ryancinsight/metis/issues/694)).
- [x] [patch] Distinguish 東京 and 大阪 in form pixels and semantics, and verify both fallback weights, clipping and pointer ties ([#695](https://github.com/ryancinsight/metis/issues/695)).
- [x] [patch] Check both list representations against linear prefixes at extreme offsets, margins and viewport sizes ([#696](https://github.com/ryancinsight/metis/issues/696)).
- [x] [patch] Batch Windows UI Automation reads by observation and distinguish discovery, edit, invoke and result time inside the existing process limit ([#701](https://github.com/ryancinsight/metis/issues/701)).
- [x] [patch] Verify the [0.5 registry repair](https://github.com/ryancinsight/metis/issues/700) with fresh core, platform and combined consumers. Check both 0.5.1 [receipts](https://github.com/ryancinsight/metis/pull/756/files) and the [CI publisher configuration](../manual/distribution.md#configure-trusted-publishers-without-keys).
- [x] [patch] Record the [Rune implementation audit](../adr/0003-framework-conformance/rune.md) and [remaining host work](../../gap_audit.md#rune-comparison-patch). Qualification remains open below.
- [x] [minor] Verify the CLI 0.6.0 scaffold, Windows resource encoding and signing admission. See [local evidence](../../gap_audit.md#windows-application-identity-minor).
- [x] [patch] Reject unreadable PNG data with valid CRCs and reject shortcut icon overrides.
- [ ] [minor] Run the [Windows identity workflow](../manual/windows-identity.md#verify-on-windows) against an authorized certificate and verify the released PAL 0.12.2 dependency.

- [x] [major] Verify [clipboard frame admission](../adr/0064-clipboard-write-frame.md) at 65,426 and 65,427 UTF-8 bytes with the registered command and a complete frame round trip.

- [x] [patch] Test [browser job conditions](../../scripts/tests/test_workflow_gate.py) for skipped path detection, failed prerequisites and required results. Verify [three browser engines and text geometry](../../gap_audit.md#browser-dispatch) on `d3de2ce0`.
- [x] [patch] Resolve the 0.11 Hermes SIMD revision in the workspace and fuzz locks. Compare the complete [native panel](../../gap_audit.md#native-controls) frame before and after the change.
- [x] [minor] Verify [native form](../../gap_audit.md#native-forms) editing, choice commits, persistent pages and responsive layout in the driver and the live AppKit, Win32, X11 and Wayland jobs. Check suspended focus loss and rejected IME previews through the driver.
- [x] [minor] Drive the [native controls](../../crates/metis-platform/tests/native_controls.rs) offscreen and run the [panel example](../../crates/metis-platform/examples/native_controls.rs) on AppKit. Include the same example in every desktop job.
- [x] [minor] Verify retained native pixels, semantic commands, rejected batches and repeat submission through the [driver](../../crates/metis-platform/src/native/driver/design.md). Run [browser checks separately](../../gap_audit.md#native-application-automation).
- [x] [minor] Add live native sessions and run the [supervised window suite](../../crates/metis-app/tests/window.rs) on macOS and Linux under X11 and Wayland.
- [x] [major] Exclude WebView2 in native-only builds, reject all eight embedded page roles before session creation and verify the [explicit Windows feature migration](../../gap_audit.md#native-integration-review).
- [x] [patch] Verify [native-only builds on three platforms and the default Windows WebView2 calculation](../../gap_audit.md#desktop-window-sessions) at `0b88f89d`.
- [x] [patch] Verify a resized X11 form with keyboard and pointer input, two ordered calculations and three audit records. Recheck Wayland at 2× and Chromium at both scales after integrating main.
- [x] [patch] Execute [Win32 input verification](../../scripts/windows_native_input.py) on [eadf9218](https://github.com/ryancinsight/metis/actions/runs/48997625836/job/150706509162) and confirm active window ownership, changed pixels and the same ordered results.
- [x] [minor] Run the [desktop matrix](../../.github/workflows/native-transport.yml) and record interactive captures on unlocked desktops for [#629](https://github.com/ryancinsight/metis/issues/629). See [host and capture boundaries](#desktop-receipts).
- [x] [patch] Verify the [native integration](../../gap_audit.md#native-integration-review) keeps main's package versions and the Windows build passes strict Clippy with and without WebView2.
- [x] [minor] Qualify installed hosts and scope release authorization to the [three named uploads](#desktop-receipts). Keep the workspace default unchanged. Any wider version change needs its own review of the pending publisher.
- [x] [minor] Check the [automatic canvas](https://github.com/ryancinsight/metis/pull/661) for idle stability, coalescing, reset and cancellation in Chrome at device scales 1 and 2.
- [x] [minor] Preserve raster phase across clipping and expose the original endpoints for layout. Verify exact pixels, collision and placement counts against [#647](https://github.com/ryancinsight/metis/issues/647).
- [x] [minor] Check fractional markers against independent chord samples, translated clipping, opacity, integer disks and rejected geometry in [#668](https://github.com/ryancinsight/metis/pull/668).
- [x] [minor] Recheck compatibility against 687e4b4c and [hosted verification on integrated 02edc7a5](https://github.com/ryancinsight/metis/actions/runs/48904766103). Keep the independent 0.5.1 publication prerequisites below.

## Active patch 0.5.1

- [x] [patch] Check [affine rank and pixel centres](../../gap_audit.md#affine-image-placement-patch) at adjacent coefficients and the inverse overflow midpoint. Compare clipped reverse scans with projected cell inequalities.

- [x] [patch] Compare [device damage](../../gap_audit.md#device-damage-patch) with full renders across signed coordinate limits. Check font sizes around the 1,024-pixel boundary.
- [ ] [patch] Verify the platform, layout and frontend fixes together in a fresh registry consumer before downstream release.
- [x] [patch] Check [diagonal gradients](../../gap_audit.md#diagonal-gradient-placement-patch) against integer pixel distances for both signs, hard stops, clipping and partial runs.
- [x] [patch] Verify [transition rounding](../../gap_audit.md#transition-timing-patch) for all pairs of alpha bytes at six elapsed times and check cubic pivots with their neighboring nanoseconds.
- [x] [patch] Verify the [WebView2 scale argument](../../gap_audit.md#webview-display-scale-patch) for every rounding remainder, both tie parities and the largest supported DPI.
- [ ] [patch] On Windows, confirm the WebView2 form receives a click on the rendered submit button at a DPI with fractional thousandths. Record the system DPI and browser factor.

- [x] [patch] Match fresh semantic names and descriptions after nested edits, visibility changes and self-references. Verify the native command status after a theme change.

- [x] [patch] Compare the layout, image, transition and input regressions and run generated shell completions. See the [evidence](../../gap_audit.md#presentation-and-packaging-regressions).
- [x] [patch] Replay error recovery, fragment restoration and group/row reuse in Chrome with the local service. Verify rejected keyboard, IME and accessibility edits through the native event loop, including same-batch recovery at 128 UTF-8 bytes.
- [x] [patch] Verify every channel of an independent nonuniform Canvas2D bitmap and the application bitmap alongside the physical screenshot in the browser input trace.
- [x] [patch] Resolve Iris 0.2.2 and Eunomia 0.12.2 in both locked graphs. Build the release canvas example for WebAssembly and test the workflow and browser harness.
- [ ] [patch] Qualify native Safari file admission and scientific fixtures separately under [#664](https://github.com/ryancinsight/metis/issues/664).
- [x] [patch] Add a Chromium replay of the 1 MiB clipboard boundary. Require unchanged note and selection, exact copy-back and a successful subsequent edit in the hosted browser workflow.
- [x] [patch] Align the standalone fuzz graph to Moirai 2bb509c3 and compile all 14 targets on nightly-2026-08-01.
- [x] [patch] Add the [Ubuntu package replay](../../scripts/linux_package.py) for both USTAR field limits, literal desktop arguments, relocation and uninstall. Require it on the Linux runner.
- [x] [patch] Rehearse candidate metis-platform and metis-ui-lang archives with the Moirai PAL 0.12.1 archive in an isolated registry.
- [x] [patch] Verify both candidate archives against the [released PAL window types](https://github.com/ryancinsight/Moirai/releases/tag/crate-moirai-pal-v0.12.1) at [a9f4f27a](https://github.com/ryancinsight/metis/commit/a9f4f27a37dcab2d7d7a640bd0a615fd18f9cd03).
- [x] [patch] Run the [installed-host lifecycle matrix](#desktop-receipts) after the [five library receipts](#registry-receipts).

## Release baseline

- The [workspace manifest](../../Cargo.toml) retains the `0.5.0` workspace default. The published platform is `0.7.1`. The other four published libraries, backend and application declare `0.7.0` on this release branch.
  The unpublished `metis-cli` targets `0.6.1` independently.
  The root integration package is [published at 0.5.0](https://crates.io/crates/metis-ui/0.5.0)
  and retains the `metis` import. The [manifest history](https://github.com/ryancinsight/metis/commits/main/Cargo.toml)
  starts at `0.1.0`. First-parent snapshots then show `0.2.0`, `0.2.1`,
  `0.3.0`, `0.3.1`, `0.4.0`, `0.4.1`, and `0.5.0`. The
  [changelog](../../CHANGELOG.md) begins at `0.2.0`. The active development
  sequence starts at `0.5.1`.
- [PR #589](https://github.com/ryancinsight/metis/pull/589) advanced the
  locked crypto provider and removed the RSA waiver. The current locks still
  need exact-revision checks when a sprint ships. The earlier QUIC registry
  hold is superseded by [moirai-quic 0.12.0](https://docs.rs/crate/moirai-quic/0.12.0).
  Check the exact WebView, Moirai, Consus, Iris, Hermes, Gaia, and Eunomia
  package paths used by each candidate. The installed host and normalized
  registry packages can resolve different dependency graphs.
- [PR #591](https://github.com/ryancinsight/metis/pull/591) landed rejected-file
  frame comparison. [PR #594](https://github.com/ryancinsight/metis/pull/594)
  narrowed the aspect-ratio item to executed browser evidence. Keep the
  rejected-file oracle, raster spacing/readback oracle, and real-device
  WebGPU recovery reports independently traceable.
- [PR #595](https://github.com/ryancinsight/metis/pull/595) landed the
  symmetric inventory codec. [PR #604](https://github.com/ryancinsight/metis/pull/604)
  landed Rust/WASM page work and installed proof for specific cases.
  [PR #614](https://github.com/ryancinsight/metis/pull/614) records the
  remaining installed Windows behavior. [PR #585](https://github.com/ryancinsight/metis/pull/585)
  closed without merge. Reconcile its focus-traversal approach with current
  code before scheduling an implementation.
- [ADR 0035](../adr/0035-dicom-consumer-ownership.md) keeps study parsing,
  geometry, and clinical workflows in RITK. Use a representative real-study
  session to qualify Metis host boundaries. RITK and Helios own their separate
  consumer receipts under M-ecosystem.

Keep one version across the publishable packages. Use patch sprints for
compatible corrections, bounded optimization, and evidence. Put new public
capabilities and any pre-1.0 compatibility breaks at a minor boundary with a
changelog and migration note. If a proposed patch requires a compatibility
break, move that work to the next minor and document the dependency. Enumerate
`.0` through `.9` for every line from `0.1` through `0.9`. Each line has a
`.10+` trigger. For active lines, create the next individual patch only
when the listed same-line gate remains open. Record its board item, failing
oracle, required delta and exact rerun before advancing the minor. Sprint completion, candidate packaging, and registry publication get
separate receipts. The patch plan does not require a separate public upload
for every sprint.

## Package responsibilities

Every sprint affects the workspace cohort. The tables name packages whose
contracts or evidence change, using the suffix after `metis-`. The root
integration package owns cross-crate checks at each minor boundary.

| Package | Contract and v1 evidence | Main sprints |
| --- | --- | --- |
| `metis-ui` | Integration harness and `metis` target identity. `src/lib.rs` has no framework exports. Run the root integration suite and build the external specimen against the actual leaf crates. | 0.5.8, 0.9.4, 0.9.8 |
| `metis-core` | Shared wire vocabulary, authority scopes, frame metadata, and embedded asset inventory. Pin compatibility and typed rejection behavior with fixtures. | 0.5.3, 0.5.7, 0.9.6 |
| `metis-ipc` | Framing, sync/async clients, sessions, replies, events, and native QUIC. Prove cancellation, correlation, bounds, and clean drain. | 0.5.1, 0.5.7, 0.9.6 |
| `metis-backend` | Privileged request admission, plugins, supervision, durable audit, and service transports. Prove admission, rejection, event ordering, and restart recovery. | 0.5.7, 0.8.0, 0.9.6 |
| `metis-frontend` | Application state, focus, input, commands, and reactive projections. Prove equivalent visible state and released subscriptions across hosts. | 0.6.1, 0.7.0–0.7.9 |
| `metis-ui-lang` | Bounded markup, styles, semantics, catalogs, assets, and layout. Pin diagnostics, geometry, and provider type identity. | 0.5.9, 0.7.2–0.7.7, 0.8.4 |
| `metis-platform` | Native windows, software rasterizer, text and capability-scoped services. Prove installed platform/runtime and denial paths. | 0.6.0–0.6.9, 0.8.0–0.8.5 |
| `metis-app` | Supervised native executable, WebView2 page assembly, and process-role lifecycle. Exercise installed launch, denial, failure, and process drain. | 0.5.1, 0.6.1–0.6.7, 0.8.8 |
| `metis-web` | Browser/HTTP lifecycle, WASM input, scoped file transfer, DOM/canvas, and GPU presentation. Execute cross-engine accepted/rejected state and cleanup checks. | 0.5.1–0.5.6, 0.7.1–0.7.8, 0.8.4–0.8.6 |
| `metis-webview-page` | Rust/WASM form and permission pages and typed bridge. Rebuild exact embedded bytes and verify installed WebView2 input and teardown. | 0.5.3, 0.6.1–0.6.3, 0.9.4 |
| `metis-starter` | Starter page, Rust/WASM greeting, and template smoke fixture. Exercise clean scaffold, startup, and host handoff. | 0.5.1, 0.8.6, 0.9.4 |
| `metis-cli` | Source/bundle tooling for scaffold, validation, dev, install, and packaging. `publish = false`. Qualify the CLI and its produced packages by installation. | 0.5.3, 0.6.4–0.6.7, 0.8.8, 0.9.3 |
| `metis-host` | Installed HTML/CSS/Rust-WASM launcher. `publish = false`. Prove installed startup, error/cancel paths, and drain. | 0.5.1, 0.6.0, 0.8.8, 0.9.3 |
| `metis-python` | Thin PyO3 binding and native Python host. Test the installed `metis` import, value/error propagation, resource lifetimes, and supported wheels. | 0.5.8, 0.8.8, 0.9.5 |

The [Rust caller](../../.github/workflows/rust-release.yml) explicitly lists ten
packages for named validation/tag release. The registry baseline also contains
`metis-starter` and `metis-webview-page` at `0.5.0`. An unreleased version bump
can also select those two through the [pending publisher](../../gap_audit.md#native-integration-review).
Keep main integration separate from version qualification. The
[Python caller](../../.github/workflows/python-release.yml) uses
`metis-ui-v<version>` and the PyPI `metis-ui` distribution. Confirm first-upload
status and the existing publisher binding from primary evidence. A
manual wheel build establishes package validation only.

## Dependency and delivery gates

| Boundary | Current source reading | Required handoff and earliest affected sprint |
| --- | --- | --- |
| Browser startup and reads | [Rust bootstrap](../../crates/metis-web/src/startup.rs) has an import-only path. [HTTP lifecycle tests](../../crates/metis-web/src/http/lifecycle_tests.rs) are lease/counter tests. [File drop](../../crates/metis-web/src/browser/file_drop.rs) separately owns bounded, sequenced reads through Moirai PAL. | 0.5.1 must use a live browser fixture for selected bytes, presentation and teardown. 0.5.6 requires an authorized read on real WebKit to claim that path. If it fails after successful selection, capture the failing phase and provider/runner owner, then carry the limit into 0.8.9. |
| Canvas rejection and recovery | [Canvas surface](../../crates/metis-web/src/canvas/surface.rs) validates geometry before renderer dispatch. The raster and accelerated paths have distinct availability and evidence. | 0.5.2 uses GPU-free Chromium/Firefox context readback and keeps dimensions and pixels as independent assertions. 0.5.5 owns Safari raster/capture. 0.8.5 needs the actual compatible GPU adapter and its own loss/recreate trace. |
| Installed Windows | [WebViewSurface](../../crates/metis-platform/src/native/webview.rs) wraps Moirai PAL's thread-affine window/controller. [Page protocol](../../crates/metis-app/src/frontend/webview/protocol.rs) owns typed request/reply and permission reporting. The `metis-webview-page` crate owns page state. | 0.5.3 first binds generated payload to its install. 0.6.1–0.6.3 need WebView2 runtime and physical input/native callbacks. 0.6.4 separately requires process/OS containment evidence with a positive IPC control. Coordinate a Moirai PAL change only when the failing contract is below Metis's adapter. |
| Apple versus Linux host | [Installed host entry](../../crates/metis-host/src/main.rs) calls `moirai_webview::run` only on macOS/iOS. Other targets return `Unsupported`. The [Linux archive lifecycle](../VERIFICATION.md#V10) is packaging evidence. | 0.6.0 decides the launch/ready/close contract before 0.6.6 and 0.6.7 rely on a Linux provider for Wayland/X11. Track the Moirai mechanism and Metis integration in dependency order. 0.6.5 uses an installed Apple bundle and the selected `moirai-webview` revision. The mobile matrix has its own 0.6.8 exit. |
| Native IPC and audit | [IPC frame reader](../../crates/metis-ipc/src/frame.rs) owns framing/checksum and typed I/O errors. [QUIC adapter](../../crates/metis-ipc/src/quic.rs) consumes Moirai QUIC and maps provider errors. [Backend audit](../../crates/metis-backend/src/audit.rs) owns persisted audit behavior. | 0.5.7 binds Moirai crypto, transport and native QUIC to aligned root/fuzz identities and drain. 0.9.6 verifies wire/authority compatibility and audit restart, with fixture inputs and first failing phase recorded independently. |
| Layout, decoding and rendering providers | [Platform exports](../../crates/metis-platform/src/lib.rs) and [UI image conversion](../../crates/metis-ui-lang/src/image.rs) cross Eunomia layout and platform `Color` boundaries. `metis-ui-lang` resolves native Consus raster and Iris. Hermes supplies CPU dispatch and Gaia is a root example dependency. | 0.8.4 owns decode and asset behavior. 0.9.1 requires both Cargo source identities and external type compatibility for the exposed layout/error contract. Keep example dependencies out of new public signatures unless the freeze explicitly admits them. |
| Rust publication versus installed tooling | The ten named Rust candidates and separate pending publisher are defined in the [Rust workflow](../../.github/workflows/rust-release.yml). Starter and WebView-page are artifacts in the installed path. CLI and installed host use `publish = false`. | 0.5.8 maps the actual registry and install paths. 0.9.4 verifies normalized package ordering and self-contained install inputs. Complete version-trigger review before merging a version bump, since the main/scheduled publisher can act independently of a tagged release. |
| Downstream application | RITK's [workspace requirements](https://github.com/ryancinsight/ritk/blob/main/Cargo.toml) select Metis core, platform, web and UI language. The [desktop qualification](https://github.com/ryancinsight/ritk/pull/1830) uses platform 0.7.1. Its checked viewer path consumes native events/framebuffer, `ScrollbarGeometry`, and `metis_start` → `take_file_drop` → `metis_stop`. | 0.8.9 and 0.9.8 require a Metis-owned proof of the host boundary using a pinned representative consumer. Verify affected leaf crates at 0.9.1. Keep RITK's clinical geometry/decoding and consumer release decision on its own board under M-ecosystem. |

Record blocked work on the consuming sprint and link the provider issue or
delivery revision. The critical sequence is **0.5.3 → 0.6.1–0.6.3**, **0.6.0
→ 0.6.6–0.6.7**, and **0.6.9 → 0.7.9 → 0.8.9 → 0.9.9 → beta → RC**.
The browser and release-preparation work can proceed while installed hosts
are unavailable. A browser pass cannot close a native host gate. An approved
support-scope decision or a passing receipt resolves each held target.

## 0.1, isolated application and first host boundaries

The first-parent manifest stayed at `0.1.0` while the workspace grew from
seven packages to twelve. Each reconstructed slot groups work integrated
under that manifest by contract. The source reference is an evidence anchor
for that contract.

| Sprint | Status and source | Work and evidence to carry forward |
| --- | --- | --- |
| **0.1.0** | Source · [ba8fd5c](https://github.com/ryancinsight/metis/commit/ba8fd5c8d6ecb7b6c04ea42a1f100cb3e47a4166) | Restore the isolated form and initial root, core, backend, frontend, IPC, UI language and platform packages. Retain the V01 input/result oracle and clear a stale displayed result after the next edit or disconnect. |
| **0.1.1** | Reconstructed · [#3](https://github.com/ryancinsight/metis/pull/3), [#4](https://github.com/ryancinsight/metis/pull/4) | Form state and software snapshots. Reproduce initial, success, edit, reject, disconnect and recover through the frontend reducer and the same backend fixture. Carry visible platform behavior to 0.6 and 0.7. |
| **0.1.2** | Reconstructed · [#5](https://github.com/ryancinsight/metis/pull/5), [#6](https://github.com/ryancinsight/metis/pull/6) | Browser lifecycle and cancellation. Retain mount ownership and check that superseded requests leave the visible state intact. Replay the current boundary in 0.5.1. |
| **0.1.3** | Reconstructed · [#7](https://github.com/ryancinsight/metis/pull/7), [#8](https://github.com/ryancinsight/metis/pull/8) | Display and CLI packaging split. Preserve the distinction between rendering input frames and owning application format interpretation. Check manifest admission and packaged file digests in 0.5.3 and 0.8.8. |
| **0.1.4** | Reconstructed · [#10](https://github.com/ryancinsight/metis/pull/10), [#11](https://github.com/ryancinsight/metis/pull/11) | Single executable process roles and browser transport. Keep positive command correlation and typed closure fixtures. Replay the owned-child drain boundary in 0.5.7 and 0.6.4. |
| **0.1.5** | Reconstructed · [#12](https://github.com/ryancinsight/metis/pull/12), [#13](https://github.com/ryancinsight/metis/pull/13), [#14](https://github.com/ryancinsight/metis/pull/14) | Async multiplexing, browser host, and Moirai crypto. Retain matched send/reply and bounded reads, and verify rejected integrity data and interrupted sessions against 0.5.7. |
| **0.1.6** | Reconstructed · [#16](https://github.com/ryancinsight/metis/pull/16), [#17](https://github.com/ryancinsight/metis/pull/17), [#18](https://github.com/ryancinsight/metis/pull/18), [#19](https://github.com/ryancinsight/metis/pull/19) | Authority policy, typed command catalog, events, and plugin registry. Preserve scope rejection, response/event correlation and plugin API bounds for the 0.8.0 and 0.9.6 oracles. |
| **0.1.7** | Reconstructed · [00f3681](https://github.com/ryancinsight/metis/commit/00f3681aae49ecb49ebe0678eb7511c82f82ee9a), [#26](https://github.com/ryancinsight/metis/pull/26), [#28](https://github.com/ryancinsight/metis/pull/28) | PyO3 application integration, native input, and browser byte reads. Separate independent build products, canonical text/selection state and installed behavior for 0.5.6, 0.7.3, and 0.9.5. |
| **0.1.8** | Reconstructed · [#217](https://github.com/ryancinsight/metis/pull/217), [#316](https://github.com/ryancinsight/metis/pull/316), [#330](https://github.com/ryancinsight/metis/pull/330) | Durable audit, native accessibility and Linux archive lifecycle. Recheck audit recovery, semantic actions, and installation as distinct claims in 0.7.4, 0.8.8, and 0.9.6. |
| **0.1.9** | Reconstructed · [#387](https://github.com/ryancinsight/metis/pull/387), [#389](https://github.com/ryancinsight/metis/pull/389), [#391](https://github.com/ryancinsight/metis/pull/391), [#443](https://github.com/ryancinsight/metis/pull/443) | Starter, CLI handoff and the eventual Cargo package name. Confirm the application scenario and package/import identity with the current starter and downstream application checks. |
| **0.1.10+** | Historical review trigger | Add an individual checkpoint only if a revision or delivery receipt establishes another distinct contract that lacks coverage. Carry any live defect to its active owner and sprint. |

## 0.2, Apple bundle and resource lifecycle

| Sprint | Status and source | Work and evidence to carry forward |
| --- | --- | --- |
| **0.2.0** | Source · [#491](https://github.com/ryancinsight/metis/pull/491) | Add `metis-host` and CLI Apple build/run. Stage one configured web payload across macOS, iOS device and simulator targets. Keep signature, deployment minima, and resource digest evidence. |
| **0.2.1** | Source · [#492](https://github.com/ryancinsight/metis/pull/492) | Upgrade the Apple resource response mechanism and preserve Fetch status 200 with exact MIME and length. Use empty, Unicode and normal input and verify rendered Greet output on installed macOS. |
| **0.2.2** | Reconstructed · [#491](https://github.com/ryancinsight/metis/pull/491) | Extract preflight path/symlink and ownership cases from the packaging increment. Carry exact-limit and over-budget rejection with the prior output preserved into 0.5.3. |
| **0.2.3** | Reconstructed · [#491](https://github.com/ryancinsight/metis/pull/491) | Record compiler and signed deployment metadata for macOS 13 and iOS/iPadOS 16. Confirm executable/provider input and typed unavailability during 0.6.5 and 0.6.8. |
| **0.2.4** | Reconstructed · [#491](https://github.com/ryancinsight/metis/pull/491) | Trace resource-budget measurement before staging and after signing. Preserve content hashes and enumerate missing, added, changed and linked resources in 0.9.3. |
| **0.2.5** | Reconstructed · [#491](https://github.com/ryancinsight/metis/pull/491) | Preserve canonical vector-derived ICNS in the package and developer launch. Carry an installed Dock check and untouched prior-output check to 0.6.5. |
| **0.2.6** | Reconstructed · [#491](https://github.com/ryancinsight/metis/pull/491) | Exercise successful `dev --watch` replacement and retain the last working bundle on failed rebuild. Review process ownership and relaunch trace in 0.6.5. |
| **0.2.7** | Reconstructed · [#491](https://github.com/ryancinsight/metis/pull/491) | Resolve Rustup and wasm-bindgen from checked-in pins within the isolated build. Compare browser and Apple output identities again in 0.5.3. |
| **0.2.8** | Reconstructed · [#491](https://github.com/ryancinsight/metis/pull/491), [#492](https://github.com/ryancinsight/metis/pull/492) | Separate bundled smoke, simulator behavior and real-device proof. Use the mobile decision in 0.6.8 for suspension/resume and capability coverage still required. |
| **0.2.9** | Reconstructed · [0.2 release notes](../../CHANGELOG.md) | Reconcile the Apple executable role, root and fuzz locks and exact package provenance. Require fresh host receipts for 0.6.9. |
| **0.2.10+** | Historical review trigger | Revisit this line if earlier Apple artifact provenance appears or a supported migration must read a 0.2 bundle. Link the artifact and its successor gate. |

## 0.3, Rust browser application and shared input

| Sprint | Status and source | Work and evidence to carry forward |
| --- | --- | --- |
| **0.3.0** | Source · [#493](https://github.com/ryancinsight/metis/pull/493) | Move workbench configuration, Rust/WASM startup, HTTP session lifecycle and DOM updates into Rust. Capture the API behavior change for exact active handshake replay. |
| **0.3.1** | Source · [#495](https://github.com/ryancinsight/metis/pull/495) | Move AppKit application and window commands into the WebView provider. Exercise Command-Q/W, Minimize, Zoom, full screen and actual window state. |
| **0.3.2** | Reconstructed · [ADR 0056](../adr/0056-rust-browser-shell.md) | Confirm bootstrap module ownership and generated loader ABI. Keep the emitted artifact list and source boundary for 0.5.3 and 0.9.4. |
| **0.3.3** | Reconstructed · [#493](https://github.com/ryancinsight/metis/pull/493) | Preserve shared fragment preflight and application. Withhold mutation until the response passes the target policy and validate the visible state after rejection in 0.5.1. |
| **0.3.4** | Reconstructed · [#493](https://github.com/ryancinsight/metis/pull/493) | Verify an exact repeat returns the original grant, expiry and command sequence. Keep changed handshake and Origin rejection distinct for 0.9.6. |
| **0.3.5** | Reconstructed · [#493](https://github.com/ryancinsight/metis/pull/493) | Preserve Fetch tests at the declared/streamed byte boundary, exact Unicode POST and redirect refusal. Repeat read/transport ownership checks in 0.5.6 and 0.8.3. |
| **0.3.6** | Reconstructed · [#493](https://github.com/ryancinsight/metis/pull/493) | Retain independent header/body deadline diagnostics and peer-observed cancellation. Capture phase and cleanup again under 0.5.1 and 0.8.3. |
| **0.3.7** | Reconstructed · [#494](https://github.com/ryancinsight/metis/pull/494) | Reconcile current Rust lifecycle instructions with historical visual evidence. Track screenshot provenance and confines in 0.5.4. |
| **0.3.8** | Reconstructed · [conformance inventory](../conformance/tauri.json) | Preserve the historical 30-plugin plus two built-in review as an inventory baseline. Check admitted capability/target pairs, policy and installed behavior in 0.8.6 and 0.9.9. |
| **0.3.9** | Reconstructed · [0.3 release notes](../../CHANGELOG.md) | Carry forward interpreter versus wheel linking and the root/fuzz source split. Verify manual and release build identities in 0.5.8 and 0.9.5. |
| **0.3.10+** | Historical review trigger | Open only for a source-backed gap such as an older handshake replay contract or an undocumented packaging artifact. Route live behavior to 0.5.1 or 0.9.6. |

## 0.4, native shell, provider identity and wire evidence

| Sprint | Status and source | Work and evidence to carry forward |
| --- | --- | --- |
| **0.4.0** | Source · [#501](https://github.com/ryancinsight/metis/pull/501) | Admit manifest-declared exact HTTPS external links via signed bundle metadata. Keep the admitted popup control and denied off-policy/frame probes for the installed journey in 0.6.5. |
| **0.4.1** | Source · [#502](https://github.com/ryancinsight/metis/pull/502) | Carry full-range audit identifiers as decimal strings across the WebView2 JSON boundary. Compare exact native calculation values and independently test malformed reply recovery in 0.6.2. |
| **0.4.2** | Reconstructed · [#497](https://github.com/ryancinsight/metis/pull/497) | Review the adjacent Windows WebView device-scale checkpoint. Keep physical monitor transition, rendered geometry and actual pointer coordinates for 0.6.4. |
| **0.4.3** | Reconstructed · [#501](https://github.com/ryancinsight/metis/pull/501) | Preserve native logo navigation evidence across popup target classification and host handoff. Review packaged signed config versus delivered behavior in 0.6.5. |
| **0.4.4** | Reconstructed · [#502](https://github.com/ryancinsight/metis/pull/502) | Trace Windows capture and input ABI widths, native event structures and virtual desktop coordinates. Carry actual input observations to 0.6.1 and 0.6.4. |
| **0.4.5** | Reconstructed · [0.4.1 release notes](../../CHANGELOG.md) | Retain idle accessibility, damage-limited repaint and resize regression tests. Compare visible geometry and live semantics on the installed paths in 0.7.4 and 0.7.8. |
| **0.4.6** | Reconstructed · [8169c02](https://github.com/ryancinsight/metis/commit/8169c02829853db70f6b28ac2a8f424a16a29b65) | Record scoped clipboard and Copy Result across its Windows/host policy boundary. Replay denied access and exact text, event origin and release of scoped handles in 0.7.3 and 0.8.2. |
| **0.4.7** | Reconstructed · [8169c02](https://github.com/ryancinsight/metis/commit/8169c02829853db70f6b28ac2a8f424a16a29b65), [ADR 0059](../adr/0059-windows-rust-pages.md) | Establish when `metis-webview-page` entered the workspace. The generated page migration and installed acceptance have independent 0.5.3 and 0.6.1–0.6.3 gates. |
| **0.4.8** | Reconstructed · [0.4.1 release notes](../../CHANGELOG.md) | Preserve the Consus compression/raster identity and root/fuzz resolution at the historical checkpoint. Recheck public `AssetError` and `Color` identities against the actual 0.5+ graph. |
| **0.4.9** | Reconstructed · [#503](https://github.com/ryancinsight/metis/pull/503) | Record the handoff to native QUIC and all 14 packages in 0.5.0. Carry positive authenticated delivery, absence of fallback and typed close/drain into 0.5.7. |
| **0.4.10+** | Historical review trigger | Reopen when a consumer needs an older 0.4 wire, package or public provider identity reproduced. Record the exact consumer and scope any fix to the active line. |

## 0.5, qualify the current contracts

| Sprint | Backlog and packages | Acceptance | Implementation and verification |
| --- | --- | --- | --- |
| **0.5.0** | Source and published root package · [#503](https://github.com/ryancinsight/metis/pull/503), [registry](https://crates.io/crates/metis-ui/0.5.0) | Record the first 0.5.0 manifest, 14-package cohort, and native QUIC integration. Store available package receipts per channel. The later crypto update and published root package do not establish installed-platform, PyPI or current-head readiness. | Use the first-parent manifest and registry receipts per package, then record current locks and local/hosted evidence separately. |
| [ ] **0.5.1** | METIS-STABLE-QUALIFICATION · web, ipc, backend, app, host, starter | From a clean start, select a real fixture, verify a non-uniform rendered result, and close. Repeat with failed startup, cancelled selection, and remount. Match input bytes, terminal status, and listener, task, and child counts. Use the HTTP lifecycle tests for deterministic faults and a real browser or installed host for the full journey. | `startup.rs` tests distinguish known, absent and invalid markers. Extend the live `browser_drop_lifecycle.py` run with same-page reopen and cancellation. Capture a terminal result, the accepted byte digest and a raw RGBA oracle before/after. Use actual child counts for process-hosted cases. |
| [ ] **0.5.2** | METIS-DISPLAY-ASPECT-001 · core, web | Dispatch the GPU-free canvas trace on Chromium and Firefox. Read back all three valid spacing fixtures and verify both malformed frames return `InvalidInput` with the last accepted extent and pixels intact. Record WebKit through the Safari item. | Check `browser_canvas_input.py` under the scheduled or manually dispatched runtime job. Cover equal maximum finite and minimum subnormal spacing plus the representable dimension-compensated case, then compare settings and readback after both malformed cases. |
| [ ] **0.5.3** | METIS-WEBVIEW-RUST-001 · core, cli, app, webview-page | Round-trip canonical inventory fixtures, reject noncanonical or stale metadata symmetrically, regenerate JS/WASM with the locked tools, and compare the inventory and these bytes against the installed executable. | Use `scripts/webview_page.py`, `metis-core::embedded_assets` and CLI artifact selection. Verify locked tool/provider inputs, deterministic byte output and correct exports when run from the installed package. |
| [ ] **0.5.4** | METIS-BROWSER-FRAME-DOCS-001, METIS-BROWSER-DECODE-DEADLINE-001, METIS-BROWSER-FRAME-UNIFORM-001 · web | Reconcile #591 on current main. Use the shared screenshot decode deadline, reject uniform non-black baselines in both read paths, and verify the documented output confinement and passing non-uniform fixture. | Run the `test_browser_drop`, `test_browser_canvas_input` and `test_browser_gpu_recovery` script suites. Keep source-canvas and screenshot paths under separate oracles and prove a non-uniform frame still passes. |
| [ ] **0.5.5** | METIS-CANVAS-SAFARI-001 · web, platform | Separate Safari raster presentation from element capture with a visible HTML control, direct context readback, and a viewport capture. Pass the unchanged pixel, trusted drag, capture, and held-drop oracle on Safari. | Run the WebKit/Safari driver on an equipped Apple host. Compare direct source readback, the element capture and a viewport control at the same extent before classifying failure. |
| [ ] **0.5.6** | METIS-BROWSER-READ-001 · web, frontend | Record chooser admission separately from the read operation and hash. Reproduce or close the selected-file authorization failure with the owning Safari/WebKit runner or provider, and replay saved-study bytes across Chromium, Firefox and WebKit. Carry a still-open external hold into 0.8.9 with its failing phase and re-open trigger. | Use `browser_file_read.py` and sequenced `file_drop.rs` reads. Record chooser admission, each read phase, the returned count/digest and stale-read cancellation after a second selection. |
| [ ] **0.5.7** | METIS-CURRENT-PROVIDERS-001 · core, ipc, backend, platform | Qualify root and fuzz locks together. Verify the Moirai Crypto/RSA floor, clean locked audit, native transport traces, and the bound between command admission, correlated reply, and teardown. | Compare `Cargo.lock` and `fuzz/Cargo.lock` identities before lock audit. Run IPC contract and native transport jobs with admitted command/reply, invalid input, peer close and endpoint/child drain. |
| [ ] **0.5.8** | METIS-RELEASE-001, METIS-PYPI-FIRST-RELEASE-001 · ui, python, all registry candidates | Produce source-bound dry-run/archive receipts and validate an installed wheel. Reconcile the Rust allowlist with actual registry artifacts and record the PyPI route, which still needs live binding/index evidence. | Exercise `scripts/release_identity.py` and the upload-free wheel workflow. Require a clean-environment package install and the exact archive/source hashes for the selected version. |
| [ ] **0.5.9** | METIS-CONFORMANCE-001, METIS-BOARD-001 · workspace | Record the browser/native support matrix, SemVer comparison baseline, provider type identities and open evidence owners. Carry each unresolved claim into the named minor exit. | Run `scripts/plan.py`, the board/citation guards and the applicable scheduled-only browser jobs. Keep board status separate from qualified channel status. |
| [ ] **0.5.10+** | Browser, package, or provider regression · affected owner | Open for compatible corrections with a failing locked-lifecycle, pixel or normalization oracle that still prevents the 0.5 exit. | Create the next numbered patch row with the failing reproducer, owner and exact rerun. Check compatibility before initiating the patch. |

## 0.6, qualify installed desktop hosts

| Sprint | Backlog and packages | Acceptance | Implementation and verification |
| --- | --- | --- | --- |
| [ ] **0.6.0** | METIS-DESKTOP-001, METIS-MACOS-001, METIS-LINUX-001 · platform, app, host, ipc | Complete the shared restricted-host lifecycle seam with Moirai. Define launch, ready, close and failure semantics and the provider-owned OS boundary. Demonstrate positive IPC and typed unavailability on supported paths before the OS-specific receipts. | Trace `metis-host`, `metis-app` and provider ownership from launch to close. Put additive lifecycle or OS-provider wiring at this boundary, then qualify the existing contract in patches. |
| [ ] **0.6.1** | METIS-WEBVIEW-RUST-001, METIS-INPUT-001 · app, webview-page, frontend | On installed WebView2, drive menu focus and dismissals with physical input, then assert the command, focus origin, and focus restoration. Trace shortcuts on the installed page. | Drive installed Workbench tab/shift-tab, menu open/dismiss, and physical shortcuts. Record focused target, command ID, focus restoration and the consumed event. |
| [ ] **0.6.2** | METIS-WEBVIEW-RUST-001 · app, webview-page, ipc | Drive malformed, rejected and subsequent valid replies in one installed session. Verify visible recovery, correlation, and an intact model. | Compare `crates/metis-app/src/frontend/webview/protocol.rs` with page logic. Verify the exact decimal audit ID and value on the recovered reply, and reject a stale or malformed result without replacing the prior valid model. |
| [ ] **0.6.3** | METIS-WEBVIEW-RUST-001 · app, webview-page, platform | Observe native camera and microphone denial events, alongside geolocation and notification controls. Verify listener, permission watch, media track, and pending settlement cleanup across remount. | Use the packaged permission page plus Moirai PAL native callbacks. Compare four typed outcomes and before/after resources over repeated stop/restart. A browser-side promise rejection is distinct from a native callback. |
| [ ] **0.6.4** | METIS-DESKTOP-001 · platform, app, ipc, cli | Run the installed Windows V05 journey with physical pointer and keyboard, reopen, and heterogeneous-DPI transitions. Verify unauthorized file/network/process operations fail and admitted IPC completes with child drain. | Use the V05 installed process-hosted specimen and native input scripts. Record actual window geometry and hit coordinates before/after a DPI transition, then record authorized IPC beside each OS denial. |
| [ ] **0.6.5** | METIS-MACOS-001 · platform, app, cli | Run the AppKit/WKWebView V05 journey with installed permission probes and bounded teardown. Preserve menus and authorized link handoff, and retain the bundle and platform receipt. | Use `metis apple build` and the signed-bundle/manual journey. Check resource headers, native menus, exact admitted link, normal/Unicode Greet, negative provider boundary and exit trace. |
| [ ] **0.6.6** | METIS-LINUX-001 · platform, app, cli | Verify Wayland startup, input, visibility, positive IPC, OS denial probes, and teardown on a native desktop. Exercise actionable failure when required display/provider support is absent. | Run with native Wayland classification in the trace. Record unavailable compositor/provider as a typed failure. A hanging wait, compatibility fallback, or unexecuted negative probe leaves the item open. |
| [ ] **0.6.7** | METIS-LINUX-001 · platform, app, cli | Repeat the native lifecycle under X11 and measure shutdown and child drain, including abnormal parent termination. Record process boundary differences in the support matrix. | Run the real X11 display path. Confirm renderer and child counts after regular close and abnormal parent shutdown, including which process group or OS mechanism terminates them. |
| [ ] **0.6.8** | METIS-MOBILE-001 · platform, cli, host | Record iOS and Android launch, suspension, permission and API availability. Decide which capabilities are supported, preview or deferred under ADR 0063. | Inspect the pinned native capability inventory against a real simulator/device receipt. Record operating system, lifecycle state, permission outcomes, and explicit disposition of each required mobile pair. |
| [ ] **0.6.9** | METIS-STABLE-QUALIFICATION, METIS-CONFORMANCE-001 · workspace | Review installed Windows, macOS, Wayland and X11 receipts for the capabilities claimed by M-platform. Carry native IME and assistive-technology exits into M-input with their platform owners. | Attach one V05 installed receipt per admitted path. Keep the existing package, positive IPC, permission-denial, input and drain results associated with the exact source and provider versions. |
| [ ] **0.6.10+** | METIS-DESKTOP-001, METIS-MACOS-001, METIS-LINUX-001 or METIS-WEBVIEW-RUST-001 | Record an individual patch for each compatible host fix needed to obtain the missing installed permission, input or shutdown receipt. | Create the next numbered patch row with the failing reproducer, owner and exact rerun. Check compatibility before initiating the patch. |

## 0.7, close input and presentation behavior

- [x] [minor] **0.7.0** · Verify [keyed mounts](../adr/0065-keyed-component-ownership.md) and superseded browser calculations in [#703](https://github.com/ryancinsight/metis/issues/703) and [#718](https://github.com/ryancinsight/metis/issues/718).

- [ ] [patch] For 0.7.2 and 0.7.3, rerun the [paired editing and glyph cases](../adr/0003-framework-conformance/rune.md#reproduced-gaps) in debug and release. Verify visible text and selection alongside semantic state. Retain installed IME checks.
- [x] [patch] Check overscan at integer limits and compare the [mixed-height jump](../adr/0003-framework-conformance/rune.md#what-the-hosts-still-need) with prefix sums in the [host journeys](../manual/keyed-list.md).
- [x] [patch] Check [joint frame observations](../../crates/metis-frontend/tests/timed_frame.rs) at equal and increasing times. Verify no pending tick after completion, interruption and reduced motion.

| Sprint | Backlog and packages | Acceptance | Implementation and verification |
| --- | --- | --- | --- |
| [x] **0.7.0** | METIS-COMPONENT-001, METIS-INPUT-001 · frontend, platform, web, starter | Record the component lifecycle decision and run one shared fixture in the software and DOM hosts. Preserve existing form behavior through state changes and subscription disposal. | Run [software and DOM scenarios](../../crates/metis-frontend/src/component/design.md#host-observations) and the [delayed exchange](../../scripts/browser_component_exchange.py). Check state, original DOM nodes, focus, subscription cleanup and rejection of late results. |
| [ ] **0.7.1** | METIS-INPUT-001 · frontend, platform, web | Run shared disabled-control, pointer capture, drag/drop, wheel, keyboard accelerator, and focus-retention cases. Assert equal model results and actual hit geometry across applicable hosts. | Use the current focus traversal and control suites before revisiting #585. Add physical Tab wrap, disabled target and rerender/focus checks through the normal commands in both hosts. |
| [ ] **0.7.2** | METIS-TEXT-001 · frontend, ui-lang, web | Check selection, caret/line geometry and text scaling for CJK, combining characters, emoji, mixed-direction text and fallback fonts on Chromium, Firefox and WebKit. | Use `scripts/browser_text_cross_engine.py` and the text-geometry runner. Record selected face, font size and exact selection/fixture identity with engine-specific geometry evidence. |
| [ ] **0.7.3** | METIS-TEXT-001 · frontend, platform, app, webview-page | Exercise installed IME preedit, commit and cancel with exact text and selection. Include trusted clipboard, undo and recovery after focus changes. | Run `python_native_ime_capture.py` or the applicable installed host input fixture, with actual preedit/commit/cancel and native clipboard policy. Keep scripted DOM checks as separate evidence. |
| [ ] **0.7.4** | METIS-A11Y-001 · frontend, platform, ui-lang, web | Capture installed screen-reader traversal and activation on supported hosts. Verify semantic actions, focus, high contrast, zoom and reduced motion on the visible control path. | Use the native accessibility fixture and browser accessibility probe for names/roles/actions. Retain screen-reader activation and spoken traversal evidence on the advertised installed path. |
| [ ] **0.7.5** | METIS-I18N-001 · ui-lang, frontend, starter | Verify catalog fallback and missing-key diagnostics, locale changes, and long or bidirectional labels through the same command and accessibility paths. | Exercise `metis-ui-lang::catalog` with missing keys, fallback and placeholders. Compare the resulting label, layout and accessible name when the locale or writing direction changes. |
| [x] **0.7.6** | [minor] METIS-LIST-002, METIS-LIST-003 · frontend, ui-lang, web | The [software](../../crates/metis-web/examples/keyed_list/software.rs) and [DOM](../../scripts/browser_list.py) journeys verify 20,000 variable-height rows, selection, anchor changes, callbacks and bounds. | [#708](https://github.com/ryancinsight/metis/issues/708) uses the existing Fenwick update. [Retained frames](../../crates/metis-frontend/tests/render_allocations.rs) request no heap storage for unchanged visibility in the measured Rust path. |
| [x] **0.7.7** | [patch] METIS-ANIMATION-001 · ui-lang, platform, frontend, web | [#709](https://github.com/ryancinsight/metis/issues/709) checks 52 software frames against final semantics, exact color and a full repaint. The [75 ms capture](../manual/applications.md#animated-status-color) remains unchanged. | Run the [clock fixture](../../crates/metis-frontend/tests/timed_frame.rs) and [retargeting tests](../../crates/metis-frontend/src/presentation/transition_tests.rs). Keep browser CSS policy separate from software pixel evidence. |
| [ ] **0.7.8** | METIS-WORKBENCH-DESIGN-001, METIS-MEM-WEB-001 · web, frontend | Run the browser workbench across viewports and repeated updates. Check visible hierarchy, keyboard order, changed-only DOM writes, transfer-buffer reuse and live resource counts. | Use `metis-web::dom_cache` and workbench capture provenance. Compare writes and active transfer/listener counts between same-state updates and actual content changes. |
| [ ] **0.7.9** | METIS-INPUT-001, METIS-CONFORMANCE-001 · workspace | Close M-input against the declared host/locale/input matrix and archive the delivered list/transition items with their evidence. | Roll up V02/V03 and native receipts from the exact qualifying revision. Preserve a failing target row until its supported-scope outcome or correction is recorded. |
| [ ] **0.7.10+** | METIS-INPUT-001, METIS-TEXT-001 or METIS-A11Y-001 | Open for a failing supported-target semantic, composition or assistive-technology contract and attach the matching physical or visible rerun. | Create the next numbered patch row with the failing reproducer, owner and exact rerun. Check compatibility before initiating the patch. |

## 0.8, close content and system integration

- [x] [patch] For 0.8.5 and 0.8.7, check [#716](https://github.com/ryancinsight/metis/issues/716) on the [synthetic software sequence](../VERIFICATION.md#synthetic-frame-diagnostics). Verify frame and layout counts, copy volume, clipped area, contributor order, unsupported effects and truncation. GPU and matched resource gates stay open.
- [x] [patch] For 0.8.5, verify [#715](https://github.com/ryancinsight/metis/issues/715) with [19 synthetic frames](../VERIFICATION.md#incremental-repaint-comparison). Check every retained and presented pixel, removal and stacking order, then identify the first divergent frame and coordinate on injected errors.

| Sprint | Backlog and packages | Acceptance | Implementation and verification |
| --- | --- | --- | --- |
| [ ] **0.8.0** | METIS-FILES-001, METIS-SERVICES-001 · core, platform, backend, ipc | Complete scoped file and service contracts with the owning providers. Verify that capability lifetimes, typed failures, and cleanup work across the native session boundary. | Trace `scoped_file`, `scoped_network`, `scoped_process`, backend policy and IPC. New shared request/response contracts enter here with identified owner and compatibility test. |
| [ ] **0.8.1** | METIS-FILES-001 · platform, backend | Verify atomic save and recovery, replacement of existing state, interrupted operations, and stale-scope rejection using fixture data. | Exercise atomic replacement and persisted window state. Use write failure, existing-state reopen, denied scope, and unchanged recovery output as separate oracles. |
| [ ] **0.8.2** | METIS-INTEGRATION-001 · cli, host, platform, app | Run installed single-instance and deep-link admission, external link policy, and window-state lifecycle. Confirm repeat launches route to the admitted instance. | Use platform single-instance, deep-link and scoped-opener paths. Capture OS association entry and admitted dispatch to the primary instance. Compare denied input and resulting window state. |
| [ ] **0.8.3** | METIS-SERVICES-001 · backend, ipc, platform | Verify one admitted network/process/sidecar request per supported scope plus deny, cancel and timeout paths. Record session cleanup and that admission remains bounded across repeats. | Reuse real loopback and owned-child fixtures. Independently observe admission, timeout phase, cancellation, bounded output, and peer/process drain. |
| [ ] **0.8.4** | METIS-ASSETS-001 · ui-lang, platform, core, web | Validate supported PNG/JPEG, SVG, fonts and media with fixture dimensions, orientation, colors and alpha. Check malformed and over-budget rejection and media teardown. Record deferred codecs and routes. | Run native Consus raster and browser asset fixtures for the claimed formats. Compare exact geometry/colors and typed failures before state mutation. Change format claims only with matching host tests. |
| [ ] **0.8.5** | METIS-GRAPHICS-001 · platform, web, ui-lang | Compare software and applicable GPU output to the same geometry/color/alpha oracle. On a real GPU, capture device-loss/recreation and bounded resources. Document availability separately from the raster oracle. | Use `scripts/browser_gpu_recovery.py` only on the equipped lane. Record backend/driver, replacement device, visible change, and listener/device release. Preserve software output on its separate lane. |
| [ ] **0.8.6** | METIS-MIGRATION-001 · cli, starter, host, frontend, web | Replay the scoped egui and Tauri migration specimens from build and startup to interactive output and teardown. Verify the agreed behavior and document any plugin/API gaps. | Use the pinned Tauri inventory and the chosen viewer fixture. Compare operation IDs, installed output and fallback/error behavior per admitted target in V09. |
| [ ] **0.8.7** | METIS-MEM-WEB-001, METIS-PERF-001 · frontend, platform, web | Measure cold/warm startup, frame latency, process/heap peaks, and repeated mount/drop with pinned inputs. Publish raw measurements, environment, and comparator scope. | Extend the V12 resource run. Separate WASM capacity, allocator live bytes and process RSS. Preserve the historical 16-cycle/300-second case and treat compositor screenshot stability as its own signal. |
| [ ] **0.8.8** | METIS-DISTRIBUTION-003, METIS-DISTRIBUTION-004 · cli, app, host, python | Install, upgrade, roll back and uninstall on each claimed desktop channel. Verify signed-update behavior with a qualification fixture and track public signer/publisher authority separately. | Run V10 and `scripts/distribution.py` with signed fixture artifacts. Record changes to application files and user files on install, bad package, rollback and uninstall. |
| [ ] **0.8.9** | METIS-BROWSER-READ-001, METIS-STABLE-QUALIFICATION, METIS-CONFORMANCE-001 · workspace | Close M-content and M-system with installed pack and browser receipts. Replay a real-study host session through selected byte read, render, cancellation or rejection, and teardown. Document any remaining host or external authorization limit without expanding consumer-owned scope. | Bind the consumer and provider revisions, lock and artifact digests, byte manifest and exact-frame oracle. Test installed success, cancellation and recovery and list any externally held WebKit path. |
| [ ] **0.8.10+** | METIS-FILES-001, METIS-SERVICES-001, METIS-GRAPHICS-001 or METIS-DISTRIBUTION-004 | Open for same-line correction of a required service, renderer, or install/rollback failure. Retain the last valid state and rerun the affected equipped host. | Create the next numbered patch row with the failing reproducer, owner and exact rerun. Check compatibility before initiating the patch. |

## 0.9, prepare the supported surface for freeze

| Sprint | Backlog and packages | Acceptance | Implementation and verification |
| --- | --- | --- | --- |
| [ ] **0.9.0** | METIS-CONFORMANCE-001, METIS-CURRENT-PROVIDERS-001 · workspace | Inventory Rust APIs/features, CLI commands and manifest, Python symbols, IPC schema, and browser/native capabilities. Identify proposed stable scope, internal surfaces, and pre-freeze breaking changes with migration notes. | Record public leaf exports, shell entry points, CLI manifests and accepted wire/asset formats. Use the root crate as an integration harness. Ask the release authority to decide ambiguous interfaces before beta. |
| [ ] **0.9.1** | METIS-CURRENT-PROVIDERS-001 · ui, core, ui-lang, platform | Prove public layout/error provider identity in an external build. Compare normalized registry and standalone Git graphs against root/fuzz locks and target features, and document each approved source difference. | Run an external fixture that exercises Eunomia `Color` layout traits and Consus `AssetError` conversion. Retain registry and Git package identities with their target/feature matrices. |
| [ ] **0.9.2** | METIS-PERF-001, METIS-CONFORMANCE-001 · platform, app, backend, frontend, web | Run the specified CPU, peak-memory and latency comparisons with matched scenarios. Attach exact-revision reports and bounded regression checks, including browser remount and native child cleanup. | Use `resource_compare.py`, `browser_startup_latency.py` and V12. Pin runner, input, optimization profile and comparator capabilities, and compare raw distributions with documented uncertainty. |
| [ ] **0.9.3** | METIS-RELEASE-001, METIS-DISTRIBUTION-004 · cli, host, app, ui | Prepare install/rollback and package coverage for all declared channels. Record trusted-publisher and signing prerequisites, owners, and re-open evidence before any authorized promotion. | Record per-channel archive identity, artifact hashes and installer transaction results. Test authorized signing/rollback exercise paths using qualification fixtures while validating real channel prerequisites separately. |
| [ ] **0.9.4** | METIS-RELEASE-001, METIS-WEBVIEW-RUST-001 · ui, core, cli, starter, webview-page, app, web | Dry-run dependency-ordered normalized Rust packages. Check packaged starter and WebView2 artifact digests, build behavior from published inputs, and install the candidate in a clean consumer. | Use Cargo-normalized manifests, package dry-runs and the CLI preparation report. Prove the Rust/WASM bytes in a clean install are the reviewed artifacts, including the starter. |
| [ ] **0.9.5** | METIS-PYPI-FIRST-RELEASE-001 · python, ui | Build the release wheel/sdist matrix, compare exact archive identity and digests with source, and run installed binding tests for the supported interpreter/ABI matrix. If publication is authorized, reconcile PyPI index read-back and record the first-upload receipt. | Run the full supported wheel ABI/platform matrix with the workflow's source receipt and install the exact archive. Check PEP 440 conversion for the chosen pre-release tag and PyPI read-back upon authorized upload. |
| [ ] **0.9.6** | METIS-SERVICES-001, METIS-CONFORMANCE-001 · core, ipc, backend, app, web | Replay accepted and rejected protocol and authority sequences, stale replies, audit restart, native QUIC drain, fuzz and parser/inventory bounds. Compare pinned wire fixtures across candidate versions. | Pin core/IPC protocol fixtures, audit recovery scenarios and fuzz entry points. Preserve typed result or error and process/session cleanup for each transport independently. |
| [ ] **0.9.7** | METIS-DOCS-ADR-001, METIS-BOARD-001, METIS-RESIDUAL-001 · repository | Run ADR index and line census, validate board schema, and give each residual a live owner or a linked evidence-backed closeout. Retain external holds with re-open triggers. | Run the Atlas board and artifact tools, plan validation and citation checks. Resolve stale owners and statuses only with a reachable receipt or a documented re-open condition. |
| [ ] **0.9.8** | METIS-STABLE-QUALIFICATION, METIS-CONFORMANCE-001 · workspace | Rehearse end-to-end packaged and native/browser checks from one candidate revision. Build a standalone consumer and retain install-to-teardown receipts including exact visible output. | Rehearse verification via manual browser jobs, native/Apple transports and packaged replay on the same graph. Protect input identity, visible result and rejection/teardown semantics as separate checks. |
| [ ] **0.9.9** | METIS-CONFORMANCE-001, METIS-RELEASE-001 · workspace | Review all six prerequisite milestones, proposed freeze scope and migration notes. Resolve correctness items in scope and record decisions on any remaining authority-dependent channel. | Check every ADR 0063 prerequisite and support claim against its exact evidence. Resolve open correctness and record any externally held delivery channel with approval and re-open requirements. |
| [ ] **0.9.10+** | METIS-RELEASE-001 or METIS-CONFORMANCE-001 | Open when an exact candidate fails a supported package, SemVer, performance or host contract. Reissue the freeze candidate after the correction and repeat affected exits. | Create the next numbered patch row with the failing reproducer, owner and exact rerun. Check compatibility before initiating the patch. |

## 1.0, freeze and promote

| Sprint | Acceptance |
| --- | --- |
| [ ] **1.0.0-beta.1** | Obtain the ADR 0063 scope decision and freeze Rust/Python, CLI/manifest, wire/asset schema and the support matrix. Run SemVer comparisons and an external host consumer against the frozen surface. Route compatibility changes through explicit freeze review. |
| [ ] **1.0.0-rc.1** | On the exact candidate, pass `cargo semver-checks`, strict Rustdoc, normalized packages and publish dry-runs, the full applicable native/browser matrix, and installed Rust, Python, and desktop paths. Record toolchain, lock and artifact digests, platform versions, run URLs and candidate rollback behavior. Repeat as `rc.2+` if the candidate changes. |
| [ ] **1.0.0** | Verify that all six ADR exits and the zero-open-correctness criterion hold. Match the stable source and validated RC content, then promote authorized channels. Verify installed/index read-back and hashes for each promoted artifact. Record any externally held channel in the release record. |

## Evidence checklist

- [ ] Every closed sprint links the delivering PR or commit, affected package and
  milestone, exact test command or job, target/feature matrix, observed result,
  and artifact or trace where applicable. Historical results stay associated
  with the revision that produced them.
- [ ] Each behavioral increment exercises the public path as well as the focused
  regression. Record applicable `scripts/verify.py`, native transport, Apple,
  browser and fuzz results. For scheduled-only browser cases, dispatch
  [Metis verification](../../.github/workflows/ci.yml) at the candidate revision
  and inspect each browser job.
- [ ] Browser evidence records engine/version, direct readback or visible output,
  and terminal lifecycle state. Installed desktop evidence records OS,
  WebView/runtime, display path, actual input, denied and admitted operations,
  and before/after resource or child counts. Retain failed and skipped cases
  with their reason.
- [ ] On each release candidate, verify workspace/package versions, root and fuzz
  locks, registry normalization, package dependencies and feature closure,
  SemVer against the previous public baseline, Rustdoc, and release notes.
  Record Rust package/tag, desktop installer, and Python distribution receipts
  separately. Check which merges can trigger the pending Rust publisher.
- [ ] Before stable promotion, link the M-platform, M-input, M-content,
  M-system, M-release and M-board receipts and the approved freeze decision.
  Review candidate artifact hashes, publisher authority and rollback records.

# Metis release sprints through 1.0.0

Reviewed against [main at 6e67f4c](https://github.com/ryancinsight/metis/commit/6e67f4c261a16be045ac667b277b8ea667a4c567)
on 2026-12-02. The [backlog](../../backlog.md) owns item status and
[ADR 0063](../adr/0063-release-scope-1-0.md) owns the release scope.
An unchecked row is a planned sprint. Close it with evidence from its delivery
revision. Record any external hold with its owner and re-open condition.

## Release baseline

- The [workspace manifest](../../Cargo.toml) puts all 14 packages at `0.5.0`.
  The Rust facade is [published at 0.5.0](https://crates.io/crates/metis-ui/0.5.0)
  and retains the `metis` import. Historical source milestones in the
  [changelog](../../CHANGELOG.md) run from `0.2.0` through `0.5.0`. Use Git
  history for earlier source versions and registry receipts for historical
  uploads. The active sprint sequence starts at `0.5.1`.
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

Keep one workspace version across the 14 packages. Use patch sprints for
compatible corrections, bounded optimization, and evidence. Put new public
capabilities and any pre-1.0 compatibility breaks at a minor boundary with a
changelog and migration note. If a proposed patch requires a compatibility
break, move that work to the next minor and document the dependency. Plan
`.0` through `.9` on each future minor line. Use `.10+` for outstanding
same-line fixes or missing exit evidence, with a named item and acceptance
case. Sprint completion, candidate packaging, and registry publication get
separate receipts. The patch plan does not require a separate public upload
for every sprint.

## Package responsibilities

Every sprint affects the workspace cohort. The tables name packages whose
contracts or evidence change, using the suffix after `metis-`. The facade
owns cross-crate checks at every minor boundary.

| Package | Contract and v1 evidence | Main sprints |
| --- | --- | --- |
| `metis-ui` | External facade and `metis` import. Resolve normalized dependencies and compile an external application against the candidate. | 0.5.8, 0.9.4, 0.9.8 |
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
`metis-starter` and `metis-webview-page` at `0.5.0`. Reconcile those two
packages against the separate push/scheduled pending-publisher path before
committing a release-version bump. The
[Python caller](../../.github/workflows/python-release.yml) uses
`metis-ui-v<version>` and the PyPI `metis-ui` distribution. Confirm first-upload
status and the existing publisher binding from primary evidence. A
manual wheel build establishes package validation only.

## 0.5, qualify the current contracts

| Sprint | Backlog and packages | Acceptance |
| --- | --- | --- |
| [ ] **0.5.1** | METIS-STABLE-QUALIFICATION · web, ipc, backend, app, host, starter | From a clean start, select a real fixture, verify a non-uniform rendered result, and close. Repeat with failed startup, cancelled selection, and remount. Match input bytes, terminal status, and listener, task, and child counts. Use the HTTP lifecycle tests for deterministic faults and a real browser or installed host for the full journey. |
| [ ] **0.5.2** | METIS-DISPLAY-ASPECT-001 · core, web | Dispatch the GPU-free canvas trace on Chromium and Firefox. Read back all three valid spacing fixtures and verify both malformed frames return `InvalidInput` with the last accepted extent and pixels intact. Record WebKit through the Safari item. |
| [ ] **0.5.3** | METIS-WEBVIEW-RUST-001 · core, cli, app, webview-page | Round-trip canonical inventory fixtures, reject noncanonical or stale metadata symmetrically, regenerate JS/WASM with the locked tools, and compare the inventory and these bytes against the installed executable. |
| [ ] **0.5.4** | METIS-BROWSER-FRAME-DOCS-001, METIS-BROWSER-DECODE-DEADLINE-001, METIS-BROWSER-FRAME-UNIFORM-001 · web | Reconcile #591 on current main. Use the shared screenshot decode deadline, reject uniform non-black baselines in both read paths, and verify the documented output confinement and passing non-uniform fixture. |
| [ ] **0.5.5** | METIS-CANVAS-SAFARI-001 · web, platform | Separate Safari raster presentation from element capture with a visible HTML control, direct context readback, and a viewport capture. Pass the unchanged pixel, trusted drag, capture, and held-drop oracle on Safari. |
| [ ] **0.5.6** | METIS-BROWSER-READ-001 · web, frontend | Record chooser admission separately from the read operation and hash. Reproduce or close the selected-file authorization failure with the owning Safari/WebKit runner or provider, and replay saved-study bytes across Chromium, Firefox and WebKit. Carry a still-open external hold into 0.8.9 with its failing phase and re-open trigger. |
| [ ] **0.5.7** | METIS-CURRENT-PROVIDERS-001 · core, ipc, backend, platform | Qualify root and fuzz locks together. Verify the Moirai Crypto/RSA floor, clean locked audit, native transport traces, and the bound between command admission, correlated reply, and teardown. |
| [ ] **0.5.8** | METIS-RELEASE-001, METIS-PYPI-FIRST-RELEASE-001 · ui, python, all registry candidates | Produce source-bound dry-run/archive receipts and validate an installed wheel. Reconcile the Rust allowlist with actual registry artifacts and record the PyPI route, which still needs live binding/index evidence. |
| [ ] **0.5.9** | METIS-CONFORMANCE-001, METIS-BOARD-001 · workspace | Record the browser/native support matrix, SemVer comparison baseline, provider type identities and open evidence owners. Carry each unresolved claim into the named minor exit. |

## 0.6, qualify installed desktop hosts

| Sprint | Backlog and packages | Acceptance |
| --- | --- | --- |
| [ ] **0.6.0** | METIS-DESKTOP-001, METIS-MACOS-001, METIS-LINUX-001 · platform, app, host, ipc | Complete the shared restricted-host lifecycle seam with Moirai. Define launch, ready, close and failure semantics and the provider-owned OS boundary. Demonstrate positive IPC and typed unavailability on supported paths before the OS-specific receipts. |
| [ ] **0.6.1** | METIS-WEBVIEW-RUST-001, METIS-INPUT-001 · app, webview-page, frontend | On installed WebView2, drive menu focus and dismissals with physical input, then assert the command, focus origin, and focus restoration. Trace shortcuts on the installed page. |
| [ ] **0.6.2** | METIS-WEBVIEW-RUST-001 · app, webview-page, ipc | Drive malformed, rejected and subsequent valid replies in one installed session. Verify visible recovery, correlation, and an intact model. |
| [ ] **0.6.3** | METIS-WEBVIEW-RUST-001 · app, webview-page, platform | Observe native camera and microphone denial events, alongside geolocation and notification controls. Verify listener, permission watch, media track, and pending settlement cleanup across remount. |
| [ ] **0.6.4** | METIS-DESKTOP-001 · platform, app, ipc, cli | Run the installed Windows V05 journey with physical pointer and keyboard, reopen, and heterogeneous-DPI transitions. Verify unauthorized file/network/process operations fail and admitted IPC completes with child drain. |
| [ ] **0.6.5** | METIS-MACOS-001 · platform, app, cli | Run the AppKit/WKWebView V05 journey with installed permission probes and bounded teardown. Preserve menus and authorized link handoff, and retain the bundle and platform receipt. |
| [ ] **0.6.6** | METIS-LINUX-001 · platform, app, cli | Verify Wayland startup, input, visibility, positive IPC, OS denial probes, and teardown on a native desktop. Exercise actionable failure when required display/provider support is absent. |
| [ ] **0.6.7** | METIS-LINUX-001 · platform, app, cli | Repeat the native lifecycle under X11 and measure shutdown and child drain, including abnormal parent termination. Record process boundary differences in the support matrix. |
| [ ] **0.6.8** | METIS-MOBILE-001 · platform, cli, host | Record iOS and Android launch, suspension, permission and API availability. Decide which capabilities are supported, preview or deferred under ADR 0063. |
| [ ] **0.6.9** | METIS-STABLE-QUALIFICATION, METIS-CONFORMANCE-001 · workspace | Review installed Windows, macOS, Wayland and X11 receipts for the capabilities claimed by M-platform. Carry native IME and assistive-technology exits into M-input with their platform owners. |

## 0.7, close input and presentation behavior

| Sprint | Backlog and packages | Acceptance |
| --- | --- | --- |
| [ ] **0.7.0** | METIS-COMPONENT-001, METIS-INPUT-001 · frontend, platform, web | Record the component lifecycle decision and run one shared fixture in the software and DOM hosts. Preserve existing form behavior through state changes and subscription disposal. |
| [ ] **0.7.1** | METIS-INPUT-001 · frontend, platform, web | Run shared disabled-control, pointer capture, drag/drop, wheel, keyboard accelerator, and focus-retention cases. Assert equal model results and actual hit geometry across applicable hosts. |
| [ ] **0.7.2** | METIS-TEXT-001 · frontend, ui-lang, web | Check selection, caret/line geometry and text scaling for CJK, combining characters, emoji, mixed-direction text and fallback fonts on Chromium, Firefox and WebKit. |
| [ ] **0.7.3** | METIS-TEXT-001 · frontend, platform, app, webview-page | Exercise installed IME preedit, commit and cancel with exact text and selection. Include trusted clipboard, undo and recovery after focus changes. |
| [ ] **0.7.4** | METIS-A11Y-001 · frontend, platform, ui-lang, web | Capture installed screen-reader traversal and activation on supported hosts. Verify semantic actions, focus, high contrast, zoom and reduced motion on the visible control path. |
| [ ] **0.7.5** | METIS-I18N-001 · ui-lang, frontend, starter | Verify catalog fallback and missing-key diagnostics, locale changes, and long or bidirectional labels through the same command and accessibility paths. |
| [ ] **0.7.6** | METIS-LIST-002, METIS-LIST-003 · frontend, ui-lang, web | Scroll a large list on both hosts, checking viewport bounds, stable keys, selection and changed-row behavior. Compare allocations against the current measurement and keep targeted updates contingent on the result. |
| [ ] **0.7.7** | METIS-ANIMATION-001 · ui-lang, platform, frontend, web | Reconfirm delivered transition behavior at the exact revision. Check endpoints, interior samples, reduced motion and safe cancel; archive the item if its existing contract is fully proved. |
| [ ] **0.7.8** | METIS-WORKBENCH-DESIGN-001, METIS-MEM-WEB-001 · web, frontend | Run the browser workbench across viewports and repeated updates. Check visible hierarchy, keyboard order, changed-only DOM writes, transfer-buffer reuse and live resource counts. |
| [ ] **0.7.9** | METIS-INPUT-001, METIS-CONFORMANCE-001 · workspace | Close M-input against the declared host/locale/input matrix and archive the delivered list/transition items with their evidence. |

## 0.8, close content and system integration

| Sprint | Backlog and packages | Acceptance |
| --- | --- | --- |
| [ ] **0.8.0** | METIS-FILES-001, METIS-SERVICES-001 · core, platform, backend, ipc | Complete scoped file and service contracts with the owning providers. Verify that capability lifetimes, typed failures, and cleanup work across the native session boundary. |
| [ ] **0.8.1** | METIS-FILES-001 · platform, backend | Verify atomic save and recovery, replacement of existing state, interrupted operations, and stale-scope rejection using fixture data. |
| [ ] **0.8.2** | METIS-INTEGRATION-001 · cli, host, platform, app | Run installed single-instance and deep-link admission, external link policy, and window-state lifecycle. Confirm repeat launches route to the admitted instance. |
| [ ] **0.8.3** | METIS-SERVICES-001 · backend, ipc, platform | Verify one admitted network/process/sidecar request per supported scope plus deny, cancel and timeout paths. Record session cleanup and that admission remains bounded across repeats. |
| [ ] **0.8.4** | METIS-ASSETS-001 · ui-lang, platform, core, web | Validate supported PNG/JPEG, SVG, fonts and media with fixture dimensions, orientation, colors and alpha. Check malformed and over-budget rejection and media teardown. Record deferred codecs and routes. |
| [ ] **0.8.5** | METIS-GRAPHICS-001 · platform, web, ui-lang | Compare software and applicable GPU output to the same geometry/color/alpha oracle. On a real GPU, capture device-loss/recreation and bounded resources. Document availability separately from the raster oracle. |
| [ ] **0.8.6** | METIS-MIGRATION-001 · cli, starter, host, frontend, web | Replay the scoped egui and Tauri migration specimens from build and startup to interactive output and teardown. Verify the agreed behavior and document any plugin/API gaps. |
| [ ] **0.8.7** | METIS-MEM-WEB-001, METIS-PERF-001 · frontend, platform, web | Measure cold/warm startup, frame latency, process/heap peaks, and repeated mount/drop with pinned inputs. Publish raw measurements, environment, and comparator scope. |
| [ ] **0.8.8** | METIS-DISTRIBUTION-003, METIS-DISTRIBUTION-004 · cli, app, host, python | Install, upgrade, roll back and uninstall on each claimed desktop channel. Verify signed-update behavior with a qualification fixture and track public signer/publisher authority separately. |
| [ ] **0.8.9** | METIS-BROWSER-READ-001, METIS-STABLE-QUALIFICATION, METIS-CONFORMANCE-001 · workspace | Close M-content and M-system with installed pack and browser receipts. Replay a real-study host session through selected byte read, render, cancellation or rejection, and teardown. Document any remaining host or external authorization limit without expanding consumer-owned scope. |

## 0.9, prepare the supported surface for freeze

| Sprint | Backlog and packages | Acceptance |
| --- | --- | --- |
| [ ] **0.9.0** | METIS-CONFORMANCE-001, METIS-CURRENT-PROVIDERS-001 · workspace | Inventory Rust APIs/features, CLI commands and manifest, Python symbols, IPC schema, and browser/native capabilities. Identify proposed stable scope, internal surfaces, and pre-freeze breaking changes with migration notes. |
| [ ] **0.9.1** | METIS-CURRENT-PROVIDERS-001 · ui, core, ui-lang, platform | Prove public layout/error provider identity in an external build. Compare normalized registry and standalone Git graphs against root/fuzz locks and target features, and document each approved source difference. |
| [ ] **0.9.2** | METIS-PERF-001, METIS-CONFORMANCE-001 · platform, app, backend, frontend, web | Run the specified CPU, peak-memory and latency comparisons with matched scenarios. Attach exact-revision reports and bounded regression checks, including browser remount and native child cleanup. |
| [ ] **0.9.3** | METIS-RELEASE-001, METIS-DISTRIBUTION-004 · cli, host, app, ui | Prepare install/rollback and package coverage for all declared channels. Record trusted-publisher and signing prerequisites, owners, and re-open evidence before any authorized promotion. |
| [ ] **0.9.4** | METIS-RELEASE-001, METIS-WEBVIEW-RUST-001 · ui, core, cli, starter, webview-page, app, web | Dry-run dependency-ordered normalized Rust packages. Check packaged starter and WebView2 artifact digests, build behavior from published inputs, and install the candidate in a clean consumer. |
| [ ] **0.9.5** | METIS-PYPI-FIRST-RELEASE-001 · python, ui | Build the release wheel/sdist matrix, compare exact archive identity and digests with source, and run installed binding tests for the supported interpreter/ABI matrix. If publication is authorized, reconcile PyPI index read-back and record the first-upload receipt. |
| [ ] **0.9.6** | METIS-SERVICES-001, METIS-CONFORMANCE-001 · core, ipc, backend, app, web | Replay accepted and rejected protocol and authority sequences, stale replies, audit restart, native QUIC drain, fuzz and parser/inventory bounds. Compare pinned wire fixtures across candidate versions. |
| [ ] **0.9.7** | METIS-DOCS-ADR-001, METIS-BOARD-001, METIS-RESIDUAL-001 · repository | Run ADR index and line census, validate board schema, and give each residual a live owner or a linked evidence-backed closeout. Retain external holds with re-open triggers. |
| [ ] **0.9.8** | METIS-STABLE-QUALIFICATION, METIS-CONFORMANCE-001 · workspace | Rehearse end-to-end packaged and native/browser checks from one candidate revision. Build a standalone consumer and retain install-to-teardown receipts including exact visible output. |
| [ ] **0.9.9** | METIS-CONFORMANCE-001, METIS-RELEASE-001 · workspace | Review all six prerequisite milestones, proposed freeze scope and migration notes. Resolve correctness items in scope and record decisions on any remaining authority-dependent channel. |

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

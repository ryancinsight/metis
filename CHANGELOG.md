# Changelog

## [0.7.0] - Unreleased
### Breaking
- [major] `metis_platform::Color` is now Iris's shared 8-bit color, `iris::color::Rgba8` (iris-viz 0.2.6), so Metis pixels and other Atlas raster hosts share one type and Iris's byte laws (source-over, premultiplication, the packed `0xAARRGGBB` word, hex parsing). Constructors, `BLACK`/`WHITE`/`TRANSPARENT`, `from_hex`, `is_opaque` and `Display` are unchanged; the theme constants `Color::RED`, `GREEN`, `BLUE`, `GRAY`, `LIGHT_GRAY` and `DARK_BLUE` move to `metis_platform::palette` (re-exported as `metis_ui_lang::palette`). Pixel output is unchanged.

### Added
- [minor] `metis_backend::run_native_window_session` starts a contained desktop process with only the platform inputs required by a native window. The existing isolated and WebView policies retain their contracts.
- [patch] Replay the verified Windows package on hosted desktops and require the independent system edit and the native Japanese composition checks to pass together.
- [patch] Separate the syllabic n from ni in the Windows Japanese input fixture. Select the IME on the focused form and observe the system edit under a continuous Windows Forms event loop.
- [patch] Check reader speech alongside keyboard focus and checkbox state. Verify installed IME previews, commits and cancellation on disposable desktops. Bind the input method to the foreground form and require fresh reader output.
- [minor] The native demonstration follows the desktop appearance and supports the four WebView2 theme choices. Step weight, concentration and dose with the arrow keys or accessible controls. Share one flex layout buffer for each row.
- [minor] Export the native control tree to AppKit AX and AT-SPI through the shared 0.14 PAL. Verify bounded actions and desktop input separately.
- [minor] Edit weight, concentration and target dose in the supervised [native demo](crates/metis-app/README.md#drive-the-native-form). Keyboard, pointer, IME and accessibility edits share the same capture. An incomplete number blocks submission and clears stale results.
- [patch] [Incremental repaint tests](docs/VERIFICATION.md#incremental-repaint-comparison) compare every pixel and RGBA transfer against fresh layout and independent compositing, including layer removal and changes in stacking order ([#715](https://github.com/ryancinsight/metis/issues/715)).
- [patch] [Synthetic frame diagnostics](docs/VERIFICATION.md#synthetic-frame-diagnostics) attribute layout work, command copies, RGBA transfers and dirty pixels by cause. Frontend tests report bounded pixel contributors and flag unsupported effects and truncation ([#716](https://github.com/ryancinsight/metis/issues/716)).
- [minor] [Keyed component ownership](docs/adr/0065-keyed-component-ownership.md) preserves state, bindings and focus across reorder. The clinical form and starter share the typed update and view contract.

### Changed
- [patch] Eased color transitions interpolate through Iris 0.2.7's `Rgba8::interpolate_premultiplied_f64`, which is bit-identical to the local CSS Color 4 effective-weight law it replaces; Métis keeps no transition color interpolation of its own.

### Fixed
- [patch] The v11 Windows kit selects the owned MoiraiWindow before input. Wait for one accessible Patient ID field within the five-second read budget, reject ambiguous fields and record query counts.
- [patch] Require the independent Windows EDIT to return from its form loop within the same ten-second budget as the application. Keep the text and shutdown observations separate.
- [patch] The v10 Windows kit replaces stale traces before launch, retains the Japanese result during later direct edits and checks for exactly one Patient ID field starting at `demo` in each fresh window.
- [patch] Pass `SystemRoot` alone to the Windows native frontend and verify physical Japanese input against the system edit.
- [patch] Capture both Escape transitions when Japanese prediction keeps the preview active. The browser-free v9 kit uses Alt+Backquote on English keyboards, posts layout changes to the focused control and verifies responsiveness within each mode or layout deadline. Check the final text and report input and exit failures separately.
- [patch] Compare Japanese input on disposable Windows desktops with the same native form and system text box. Limit the client installation to Basic Typing and isolate the Server compatibility preference.
- [patch] Regenerate WebView2 assets with isolated target identities and consistent producer metadata. Compare both files byte for byte in browser CI and retain the pair on mismatch.
- [patch] Verify native keyboard ownership before Windows input and validate the caption hit before a hosted activation click. Stop on focus loss during composition. Wait for the VoiceOver phrase for the focused control and distinguish tab names from longer labels.
- [patch] Dispatch Win32 input helper messages on the dedicated native application thread. Caller-stepped sessions keep their existing window filter.
- [patch] Reconcile AppKit accessibility focus with the key window after event dispatch. An initial inactive notification could hide the focused control even while the form accepted keyboard input.
- [patch] Expose the theme selector's default press action to assistive clients alongside expansion and collapse. Verify with an external AX client.
- [patch] Align native stepping on empty and below-minimum fields with the packaged number inputs. Apply a unit to the written decimal before rounding the result.
- [patch] Expose the displayed native calculation result and validation messages to Windows UI Automation as static text.
- [patch] Collapse consecutive duplicate vertices in `draw_polyline` and `polyline_contains` so joins and square/round end caps match the deduplicated path ([#692](https://github.com/ryancinsight/metis/issues/692)).
- [patch] Pin capability MAC coverage individually for `token_id`, `principal_id`, `scope`, `issued_at_secs`, `expires_at_secs`, `nonce`, `signature`, and key mismatch in `tests/capability_tests.rs` ([#645](https://github.com/ryancinsight/metis/issues/645)).
- [patch] Discard superseded browser results and events while draining the exchange so a subsequent submit can reuse the session ([#718](https://github.com/ryancinsight/metis/issues/718)). Reject [incomplete numeric captures](https://github.com/ryancinsight/metis/issues/719) and [retain the session after local encoding errors](https://github.com/ryancinsight/metis/issues/720).

## [0.6.1] - Unreleased (metis-cli)

### Fixed

- [patch] Supply the Métis mark when desktop artwork is omitted. Preserve
  application-owned Windows icon groups, macOS ICNS overrides and Linux
  launcher resources. Resolve spaces in installed Linux icon paths.
- [patch] Restore the standalone archive parser build by sharing the CLI's
  4,096-file package limit with its test harness.

## [0.6.0] - Unreleased

### Breaking

- [major] Windows applications that set `default-features = false` on
  `metis-platform` must add `features = ["webview2"]` to keep using
  `native::WebViewSurface` and the associated types and limits. For
  `metis-app` builds with defaults off, pass `--features webview2` to
  retain the embedded page roles. Default builds require no change.
  Native windows remain available without WebView2.

- [major] [Clipboard writes](docs/adr/0064-clipboard-write-frame.md) reject
  more than 65,426 UTF-8 bytes at construction and decoding. Check
  `text.len() <= MAX_CLIPBOARD_WRITE_BYTES` before requesting a nonempty
  copy. Handle larger text in the application without truncating it. Direct
  provider and browser limits remain 1 MiB.

- [major] `metis-platform::Color` and its `metis-ui-lang` re-export
  implement Eunomia 0.13's `Pod` and `Zeroable`. Callers that cast `Color`
  through Eunomia move to `eunomia = "0.13"`; the 0.12 traits are distinct
  nominal traits ([ADR 0062](docs/adr/0062-eunomia-010-public-layout-identity.md)).
  Pixel layout and values are unchanged. The rasterizer's Hermes SIMD
  dispatch advances to 0.12 with it and now resolves from crates.io rather
  than a pinned Git revision; only `f64` gradient lanes use it, so the
  0.12 integer division and `abs` changes do not reach Métis output.

### Added

- [minor] Share the panel's extended grapheme boundary through
  `metis_platform::native::controls::last_grapheme_start`. In the native form,
  Backspace removes the last cluster. Active composition protects committed
  input and blocks submission. Moving focus away cancels the preview
  ([#694](https://github.com/ryancinsight/metis/issues/694)).

- [minor] Add single-line text inputs, dropdowns, radio groups and tabs
  to the native panel. Compose responsive rows, columns, grids and tab
  pages with `Layout` and `Panel::with_layout`. The `native_form` example
  runs with the desktop feature and default features disabled.

- [minor] Compose native buttons, checkboxes, switches and stepped sliders in
  `metis_platform::native::controls::Panel`. The panel routes pointer,
  keyboard and accessibility actions, repaints changed rows and works with
  the existing offscreen driver and desktop window hosts.

- [minor] Build `metis-app` with `--no-default-features` to omit the embedded
  Windows runtime bindings and packaged page. The default `webview2` feature
  preserves the existing embedded form and CLI. Native controls and web
  services remain independent of an installed browser.

- [minor] Open and drive native windows on macOS, Windows and Linux with
  `NativeSession::open`. Enable `metis-platform/desktop` for AppKit, Wayland
  and X11. The demo enables it and adds `--metis-native-window-drive`.
  Both automation modes accept `click` and `press_enter`. Web apps keep
  their existing browser and WebDriver workflows.

- [minor] `metis_platform::native::NativeDriver` steps a native application
  offscreen and exposes its retained RGBA frame and accessibility projection.
  `metis-app --metis-native-drive` runs bounded JSON actions and assertions
  over the supervised form. Existing window and WebDriver callers need no migration.

- [patch] Add checks for keyboard and pointer submissions on resized X11 and
  Win32 windows. The desktop jobs check both rates, the submitting process,
  the physical frame and the complete audit sequence.

- [minor] `metis-cli` 0.6.0 supports explicit Windows Authenticode signing
  for staged binaries and the MSI with `--sign THUMBPRINT`. The CLI verifies
  signatures before recording final hashes. New native projects include an
  editable `application.ico`.

- [minor] `CanvasSurface` can notify the host after input admission and pointer
  capture bookkeeping. The Iris example coalesces events into one pending
  animation frame and cancels it before the surface closes.

- [minor] `RasterLine::source_endpoints` exposes the original ordered
  endpoints. Use these for the line equation and `endpoints` for the visible
  extent.

- [minor] `metis_platform::fill_circle` retains fractional disk centers and radii
  through the existing clipped, antialiased source-over rasterizer.

### Fixed

- [patch] Preserve committed native form values when a window suspends
  or an IME preview exceeds the field limit. Keep selected text visible
  until the IME provides a replacement.
- [patch] Compile the Windows display-scale argument only for WebView2
  builds and tests. Native-only binaries omit the unused helper.
- [patch] Resolve fresh Git consumers of `metis-platform` against the verified
  Hermes SIMD 0.11 revision. The default branch moved beyond the previous
  0.10 requirement.
- [patch] Run browser engines and cross-engine comparisons after successful
  prerequisites on manual and scheduled builds that skip path detection.
- [patch] Validate native capture requests before checking Windows availability
  so an invalid shortcut delay reports the same input error on each host.

- [patch] Decode and embed the manifest icon in Windows entry executables.
  Moirai PAL 0.12.2 sets the caption and switcher artwork. The Start Menu
  shortcut inherits the installed executable's icon. Installed Apps uses
  the original ICO from the MSI.

- [patch] Preserve the Bresenham phase across viewport and damage clips.
  Draw, hit-test and exclude text anchors against the same visible pixels.

## [0.5.1] - Unreleased

### Fixed

- [patch] Batch Windows UI Automation reads, verify exact input and report
  the last phase on timeout without echoing the encoded command
  ([#701](https://github.com/ryancinsight/metis/issues/701)).

- [patch] Render supported Japanese identifiers with embedded M PLUS 1p
  in both weights. Align advances, clipping and pointer placement, preserve
  flat curve coordinates and sweep active edges for nonzero winding.
  Hash the original bytes of every embedded font in visual evidence
  ([#695](https://github.com/ryancinsight/metis/issues/695)).

- [patch] Bound virtual-list overscan even at `usize::MAX` and exclude
  trailing empty rows when a viewport exceeds the content height
  ([#696](https://github.com/ryancinsight/metis/issues/696)).

- [patch] Reject exactly singular affine image placements and inverse overflow.
  Preserve nearest-neighbor texel boundaries for translated, clipped and
  nearly dependent transforms, including subnormal coefficients.

- [patch] Repaint the full surface if changed device coordinates exceed a
  rectangle's range. Keep fractional font sizes through scaling and clamp
  text padding at coordinate limits ([#634](https://github.com/ryancinsight/metis/issues/634)).

- [patch] Preserve pixel-center ties on diagonal CSS gradients, including
  coincident stops, clipped boxes and negative turns ([#634](https://github.com/ryancinsight/metis/issues/634)).

- [patch] Round linear transition colors and the symmetric ease-in-out
  midpoint using exact elapsed nanoseconds. Preserve premultiplied alpha
  until the final byte rounding ([#634](https://github.com/ryancinsight/metis/issues/634)).

- [patch] WebView2 now uses the native display scale for pointer input and
  rasterization at startup. At 102 DPI both hosts use 1.063 device pixels
  per CSS pixel ([#634](https://github.com/ryancinsight/metis/issues/634)).

- [patch] Resolve whole percentages and margins against their containing
  blocks, align overflowing children, collapse markup whitespace, sample
  images at pixel centers, blend premultiplied colors and join reversed strokes.
- [patch] Exercise the Iris heatmap and clipboard recovery in the browser matrix without dropping either trace when the other fails (#664).
- [patch] Restrict content-derived names by role and visibility. Preserve explicit labels, referenced hidden content and the command status (#638).
- [patch] Refresh labels and descriptions that reference an edited descendant’s parent. Preserve word boundaries after nested labels (#638).
- [patch] Ignore invalid accessibility replacements and accept the next valid edit in the same event batch (#655).
- [patch] Keep the native form alive on rejected edits, apply the active
  palette to Copy result, clear stale explorer IDs, restore status after
  external DOM writes and validate clipboard reads before updating controls.
- [patch] Request readable Canvas2D storage in the browser input harness and verify both underlying bitmaps alongside the original screenshot (#664).
- [patch] Verify the UTF-8 clipboard bound and recovery in the hosted Chromium workbench (#643).
- [patch] Correct wheel direction and UTF-8 preview bounds. Validate unique
  environment keys and exercise unknown fields with valid JSON.
- [patch] Require Moirai PAL 0.12.1 for portable window events and
  accessibility. Align the standalone fuzz lock with the workspace provider.
- [patch] Exercise the Linux CLI and GLib desktop launch with literal
  arguments, the USTAR name limit and an isolated installation prefix.
- [patch] Quote desktop arguments, preflight Linux USTAR paths, repair zsh
  and PowerShell completions and request Eunomia layout derives explicitly.

- [patch] Use one browser transfer path for drops and picker selections.
  Rejected replacement input cancels the previous read. Transfer directly
  into the owned payload, preserving the browser provider's read bound.
- [patch] Show a terminal browser mount error after stopping or before
  the application status element exists.

## [0.5.0] - Unreleased

### Breaking

- [major] `metis-platform::Color` and its `metis-ui-lang` re-export implement
  the canonical Eunomia 0.11 provider's `Pod`/`Zeroable` traits. These are Eunomia-owned nominal traits;
  callers using the former 0.9 bounds must select the same current provider identity.
  Pixel layout and values are unchanged. ADR0062 records the public contract and
  uniformly versioned workspace/internal requirements at 0.5.0. RITK consumers
  advance their Metis requirements to 0.5.
- [major] `metis-ui-lang::AssetError` converts the canonical Consus 0.4 provider's `DecodeError`.
  Callers crossing that public conversion boundary must use the same Consus
  provider identity; ADR0062 records this alongside the Eunomia migration.

- Native IPC/backend builds include QUIC and ring's native build requirements
  even with default features disabled. Remove `--features quic` from
  draft-increment commands; native remote-session APIs require no feature flag.
- `AsyncIpcServer<T>` now takes a native message transport as its generic
  parameter. Explicit WebSocket annotations migrate from `AsyncIpcServer<S>` to
  `AsyncIpcServer<WebSocketStream<S>>`; inferred construction remains unchanged.
- Native WebSocket service streams require `Send`, matching the native transport
  future contract. Custom native transports implement asynchronous `send_frame`,
  `recv_frame` and `finish`; no legacy aliases or forwarding API remains.

### Fixed

- [patch] The browser file-selection check compares frames immediately before and after invalid input, including after a valid canvas interaction, and refuses a blank baseline frame.

- [patch] Require Moirai Crypto 0.12.1 and remove the RSA advisory waiver. The workspace and fuzz graph use RSA 0.10.0.

- [patch] Multiplex bounded native HTTP peer reads and writes while one owner
  serializes authenticated application responses. An idle peer no longer
  blocks a valid typed handshake. Preserve provider connection limits, finite
  request accounting, response delays, cancellation and all deadlines; retain
  only transport phase and standard I/O kind in diagnostics.
- [patch] Give Windows verification, Maturin and native packaging the same
  explicit compiler host target and artifact directory, avoiding duplicate
  compilation into implicit/explicit target trees. Keep all stages, profiles,
  features and deadlines; a real Cargo regression proves artifact reuse.
- [patch] Retain the browser HTTP service and static-server logs alongside
  fragment traces for timeout diagnosis. The repeated Firefox failure
  remains a release blocker; all deadlines and
  acceptance assertions remain unchanged.
- [patch] Preserve the authenticated fragment page's observed state and failing
  phase before closing a failed browser session. Driver timeouts retain their
  failure result and deadline; diagnostics expose the application response.
- [patch] Use the canonical blocked/P1 board fields required by the existing
  plan/conformance gates. Initial full Windows verification identifies the
  malformed status; no validator or baseline changes.
- [patch] Move the unchanged numeric-summary implementation to
  `measurement_statistics.py`, shared by the resource CLI and browser drop
  lifecycle. This removes collision with Unix's preloaded stdlib `resource`
  module. The CLI, statistical formula, assertions and time budgets remain
  unchanged; browser provenance fingerprints the actual shared owner.

- [patch] Historical owner checkpoint at [held owner checkpoint](https://github.com/ryancinsight/metis/commit/0a9544957a1b748c32c89fe798e1e579637bbb9a): reconcile root/fuzz locks with then-approved provider
  defaults: Eunomia0.10, Hermes0.9, memory0.10, Moirai0.9.3, Leto0.46,
  Gaia0.6 (example dev dependency) and Consus0.3/Apollo core0.17.
  The earlier checkpoint preserved root registry tuples relative to owner
  [original provider preparation](https://github.com/ryancinsight/metis/commit/a253d9165a124a6240b87a4ef1359c552ebb4f22), with 17 earlier updates against
  main. The rejected registry Gaia security candidate is withdrawn; the Git
  graph remains held on its ZIP advisory and coordinated provider migration.
  Fuzz retains only the earlier Moirai-required
  rustls0.23.45 to0.23.46 security repair. No production source, feature,
  default, test budget, permission or protected owner branch changes.
- [patch] Historical owner checkpoint at [held owner checkpoint](https://github.com/ryancinsight/metis/commit/0a9544957a1b748c32c89fe798e1e579637bbb9a) passes698 native tests with zero skips,
  42 doctests, strict all-feature Clippy/docs, formatting and fuzz-target
  checks. Final API/platform/browser/release/package and exact-head hosted
  gates remain required before delivery. Consus raster 0.3.0 was published
  from `beae4ce7` on 2026-10-19 with its original handoff archive checksum;
  normalized Metis packages and exact-head gates are refreshed before release.
  The old source
  3510db09/raster0.2.0 and f69ca65d/raster0.2.1 instructions are obsolete. No credentials or publisher
  registration are configured. Miri remains deferred.

### Added

- [patch] `SemanticTree::refresh` rebuilds a projection after an edit from the
  nodes the edit could not have changed, and `compute_layout_into` lays a
  document out into a display list a previous layout filled. A one-character
  form edit now requests 44 allocations instead of 358, a relayout of a 20-row
  and a 200-row document both request 3, and one edited label reprojects in 19
  and 21 against 449 and 1715 for a fresh projection (ADR 0061).

- [minor] The native QUIC example accepts validated independent receive/send
  queue requests and logs effective kernel sizes through the shared Moirai UDP
  configuration. Kernel defaults remain in effect when requests are absent.

- Required native QUIC sessions in `metis-ipc` and `metis-backend` over Moirai
  0.9.0 and moirai-quic 0.1.0, with `metis-ipc/1` ALPN and full frame-domain
  admission. Independent streams preserve trusted context, fresh MAC key,
  capability, replay, clinical computation, audit and event contracts (ADR 0058).
- `NativeQuic` target capability, synchronous `QuicIpcTransport`, consumed-client
  transport recovery and graceful FIN teardown. A runnable mutual TLS example
  accepts caller-owned certificates/roots and one authorized client identity.

### Changed

- [patch] Resolve Leto 0.50.0 in the lock. Metis reaches Leto through
  Gaia-Mesh 0.6.10, whose recorded revision required `<0.49.0`; `Cargo.lock`
  moves Gaia-Mesh onto its default-branch head `4c69a978` (from `5d91f772`),
  whose requirement is `>=0.49.0, <0.51.0`, and Leto onto `6483eac3`
  (from `e606789e`) at 0.50.0. Those two revisions are the only rows that
  change. Leto 0.50 removes the `VecStorage::uninit` constructor; Metis calls
  no `VecStorage` method and re-exports no Leto type, so the public surface is
  unchanged. `cargo metadata --locked` resolves an export outside the Atlas
  dependency overlay with the lock byte-identical.

- [patch] Retain Python archive identities, source commit, SHA256 hashes and
  sizes before upload; verify the complete PyPI file set against that receipt
  and exercise the exact installed wheel after publication. Pull requests run
  bounded receipt/caller tests; manual runs still verify the full wheel matrix
  without uploading. Record #508's lockfile/debt repair while preserving the
  #505 provider/security upload hold and all final release gates.
- [patch] Pin receipt and installed-test checkouts to the immutable event SHA.
  Reproduce the sdist with the shared builder's exact Maturin version and fail
  before upload if its complete contents differ from that source. Ignore only
  archive ordering, ownership and timestamps; retain path/type/mode/link/byte checks.

- [patch] Reconcile the exact Moirai provider pin to the published provider revision after
  current-main integration, preserving the existing QUIC/UDP implementation,
  PR 502 provider/audit contracts and unrelated lock identities. Both canonical
  locks retain the intentional Iris/Gaia Moirai 0.8.3 graph. Provider ADR 0078
  owns applied UDP configuration after its main-branch numbering reconciliation.

- [patch] Reconcile current main and add Linux/Windows native transport checks
  using the canonical main/fuzz provider locks. Preserve Consus/provider coherence
  and lossless native audit-ID encoding.
- [patch] Schedule real QUIC test handshakes through the existing Moirai executor;
  remove the test-only registry dependency rejected by the direct-provider gate.
- [patch] Record successful Linux/Windows native and full Windows/browser gates,
  and pin the published provider's complete controlled-profile evidence and
  passive recovery metrics. Preserve its sustained-loss performance limit as
  an open promotion gate; no workload or deadline change establishes a pass.

- WebSocket and QUIC use one asynchronous IPC server dispatcher through
  `NativeSessionTransport`; the existing frame decoder remains authoritative.
  Validated typed peer-close causes distinguish clean closure from truncation.
- Native session admission helpers share their callers' platform gates, keeping
  browser backend library compilation warning-free.

## [0.4.1] - Unreleased

### Fixed

- [patch] Restore the three host tests `e77a827` dropped when it split the
  platform application tests — idle accessibility projection, damage-limited
  presentation and resize presentation — which also removed the dead code the
  split left in five test modules. Drop the unused input import that made the
  same split fail the denied-warnings gate, and format the tree the split left
  unformatted.

- [patch] Require Consus compression and raster 0.2, matching their inherited
  workspace version. The consumed codec APIs and feature selections remain
  unchanged; both standalone dependency locks retain Git provider sources.
- Preserve every native audit identifier through the WebView2 JSON object
  boundary by encoding canonical decimal strings in Rust. Actual backend
  calculations and exact integer/rate/error values validate the private wire
  contract; presentation JavaScript remains unchanged.

## [0.4.0] - Unreleased

### Added

- Apple frontend manifests declare optional exact HTTPS `external_links`.
  Moirai 0.2.0 validates their bounds and the signed bundle metadata, then
  hands admitted popup links to the OS browser without replacing the app.
  Both starter logos declare their destinations; no authored JavaScript is
  added. Link activation is a navigation classification, not proof of a
  trusted gesture (ADR 0057).

### Fixed

- Capture/input verification uses the Windows-defined integer widths and real
  `INPUT` union arms on every host. Virtual-desktop movement uses flag 0x4000;
  pointer-sized results and 32-bit `BOOL` returns retain their ABI contracts.
- Capture and input tools have one implementation per domain in acyclic leaf
  modules below 500 lines. All importers target those modules; public CLI
  arguments, wheel-child execution and image/manifest budgets remain intact.
  Compiler binding checks reject shadowed native dependencies; computed
  evidence preserves the original labels and Unicode values. The complete
  dependency-free suite passes 424 tests without skips.

## [0.3.1] - Unreleased

### Added

- `metis_platform::ScopedClipboard` grants bounded text reads and writes of the
  system clipboard behind the new `metis_core::capability::CapabilityScope::CLIPBOARD`
  witness, with the Windows mechanism supplied by Moirai's bounded
  `windows::clipboard` module (released separately); Linux/macOS hosts and
  app-surface wiring remain open.
- The shared `CopyResult` command (`Alt+Shift+C`) copies the displayed rate
  sentence through a trusted backend `clipboard` plugin whose execute path
  mints the typed `CLIPBOARD` witness after the session scope check; the
  native workbench, browser workbench and packaged WebView2 page all expose
  the command under one identity, accelerator and AccessKit node.

### Fixed

- Correct the Atlas setup documentation: metadata and compilation retain the
  canonical Git locks; local path patches no longer rewrite those sources.
- Require moirai-webview 0.1.2 for Rust-owned native AppKit application, Edit
  and Window menus. Focused Command-Q quits and Command-W closes the last
  window; Minimize, Zoom and full-screen actions use native AppKit behavior.
- Document native geometry/state verification and the capture badge that
  obscures title-bar controls in recordings. No authored JavaScript is added;
  the three WASM initialization modules retain nine lines in total.
- Correct the JavaScript inventory scope: Windows WebView2 still embeds 213
  authored lines for its form and permission probe; their Rust migration is
  tracked separately from the three initialization modules.

## [0.3.0] - Unreleased

### Added

- Rust entry points own workbench configuration/navigation and HTTP host
  start/stop, session, request cancellation and DOM updates (ADR 0056).
- The pinned Tauri inventory reviews 30 official plugins plus two built-in
  surfaces across five native targets: 124 admitted pairs, each with a live
  owner and explicit remaining acceptance. Bounded implementations are not
  complete parity; unsupported comparator pairs alone receive restrictions.
- Real Fetch acceptance checks every streamed byte at the exact body limit,
  excess declared/streamed lengths, Unicode POST, redirect refusal, header/body
  deadlines and peer-observed task cancellation.

### Changed

- Authored application JavaScript falls from 505 to nine lines across the
  workbench, HTTP page and starter. Each module only initializes generated
  wasm-bindgen interop and calls Rust; generated browser bindings remain.
- Both fragment presentations use one Rust preflight/apply implementation
  with a statically selected target policy and authoritative binary codecs.
- Require Moirai PAL 0.8.2 for bounded Fetch and actual Web IDL stream
  dictionaries; Gaia 0.5.2 admits the resulting shared provider graph.
- Browser manuals separate current contracts from historical capture records.

### Fixed

- Reload and remount recover the original live HTTP grant without issuing
  another capability, extending its expiry or changing the command sequence.
- Python extensions use PyO3's build-mode selection. Ordinary Cargo tests link
  the interpreter; maturin 1.14.1 selects extension linking during wheel builds.
- Setup documents use the locked wasm-bindgen CLI version, 0.2.129.
- Resource measurement fixtures resolve their real macOS temporary parent;
  redirected paths and hardlinked output rejection remain unchanged.

### Breaking

- An exact repeated active HTTP handshake returns the original 200 response
  instead of 409. Clients may retry the same admitted principal, process and
  version until the original expiry. A changed active handshake remains 409;
  principal and Origin denials retain their prior rules. No migration changes
  protocol bytes or the underlying one-handshake backend session contract.

## [0.2.1] - Unreleased

### Fixed

- Require moirai-webview 0.1.1, whose Apple resource responses include Fetch
  status 200 and exact MIME/length headers. The previous native host delivers
  WASM bytes with status zero; the loader rejects before binding Greet.
- Native macOS Greet returns exact Rust results for normal, Unicode and empty
  names through the packaged application.

## [0.2.0] - Unreleased

### Added

- `metis-host` packages existing Rust/WASM frontend manifests in Moirai's native
  macOS and iPhone/iPad WebKit lifecycle.
- `metis apple build|run` selects macOS, iOS device or iOS simulator targets,
  stages the same browser asset bytes, and records post-signing file digests.
- macOS `metis dev --watch` owns a supervised host process and reopens the
  window after a successful frontend rebuild.
- Apple application manual and ADR 0055 record setup and verification boundaries.
- Compiler and bundle deployment minima share one contract: macOS 13 and
  iOS/iPadOS 16 supply the WebKit CSP support required by the shared frontend.
- Resource budget and bundle ownership regressions capture hierarchical tracing
  phases and validate the exact limit plus added, missing, modified and linked files.
- The merge gate includes macOS CLI/icon tests and actual macOS, iOS device and
  simulator bundles, with final digest, signature, deployment and asset checks.

### Fixed

- macOS bundles declare and package the application's ICNS shell icon. The
  starter icon derives from its canonical vector at all ten Apple resolutions.
  Development also launches from a signed bundle, retaining application identity
  and icon metadata. Invalid artwork rejects before output replacement.
- macOS tests construct canonical temporary parents instead of following the
  system `/var` symlink through an input path that the contract rejects.
- Starter setup names the actual locked wasm-bindgen CLI version, 0.2.129.
- Windows and Apple CI install the same 0.2.129 loader as the committed lock.
- Browser tooling reads its required loader ABI from the committed lock rather
  than retaining a separate version constant.
- Neutral Cargo execution carries the repository's Rustup pin, preserving
  compiler identity when directory isolation removes Rustup file discovery.
- Bundling rejects assets above the shared provider limit before replacing an
  existing owned output, then validates copied sizes against the same limit.
- Audit persistence tests reserve distinct real directories atomically. macOS
  clock resolution can give concurrent fixtures the same timestamp; a parallel
  authenticated-snapshot test checks independent records and generations.
- The fuzz lock resolves the same provider revisions as the main workspace;
  stale source/version pairs are corrected. The main lock advances only Moirai.
- Verification recognizes the Apple executable role and its tracing boundary,
  while rejecting extra/split targets. Workspace contracts move into their
  own module; all gate/test callers use that authoritative implementation.

### Release gates

Workspace and fuzz locks pin the pushed Moirai provider without path overlays.
Default-branch delivery precedes an Atlas pointer advance. Native
input/lifecycle evidence, physical-device provisioning, and broader mobile
capability closure remain tracked; no release tag is created by this increment.

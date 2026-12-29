[Atlas v1 dependency backlog and release checklist](docs/atlas-v1-handoffs.md)

<a id="METIS-STABLE-QUALIFICATION"></a>
## METIS-STABLE-QUALIFICATION — Metis stable-release qualification [patch]
- [x] [patch] Supply the [default desktop icon](docs/manual/distribution.md#desktop-icons) in CLI 0.6.1 and preserve custom artwork.
- [x] [patch] Verify the default Windows EXE and MSI artwork and inspect the [title bars and shell icons](gap_audit.md#default-desktop-icons-patch).
- [x] [patch] Share the package file limit with the Linux archive reader and its standalone test build.
- [x] [minor] Implement [Windows icons and opt-in signing](docs/manual/windows-identity.md) in the CLI. Verify the resource bytes and reject invalid certificate selectors.
- [x] [patch] Decode every PNG before linking and let nonadvertised Start Menu shortcuts inherit the installed EXE artwork.
- [ ] [patch] Recheck [#700](https://github.com/ryancinsight/metis/issues/700) after the Mnemosyne registry graph is compatible. Require both a verified platform archive and a clean published consumer.
- [ ] [minor] Qualify custom Cargo runners and Cargo-provided DLL directories for branded Windows development launches.
- [ ] [minor] Verify both Authenticode signatures on Windows with an authorized certificate. Keep trusted timestamps and public distribution separate.
- [major] The [0.6.0 clipboard contract](docs/adr/0064-clipboard-write-frame.md) closes the frame-size mismatch in [#651](https://github.com/ryancinsight/metis/issues/651). Verify the installed Windows clipboard journey separately during host qualification.
- Status: todo; priority: verification
- milestone: M-platform.
- basis: 6e67f4c261a16be045ac667b277b8ea667a4c567
- outcome: qualify the workspace's restricted desktop and browser lifecycle through 1.0.0 under [ADR 0063](docs/adr/0063-release-scope-1-0.md).
- acceptance: close the [versioned release checklist](docs/backlog/v1-release-checklist.md) against the declared host, package, and provider matrix, using the listed implementation and verification entry points.
- History: review 0.1.0–0.4.9 and 0.5.0 as source-version and reconstructed contract checkpoints. Enumerate .0–.9 with a .10+ trigger on each minor line. Active delivery begins at 0.5.1.
- Order: confirm [provider and platform handoffs](docs/backlog/v1-release-checklist.md#dependency-and-delivery-gates) before counting an installed-host, consumer, or registry claim.
- [x] Resolve the root and fuzz graphs to Moirai Crypto 0.12.1 and RSA 0.10.0 and remove the RSA advisory waiver ([PR #589](https://github.com/ryancinsight/metis/pull/589)).
- [x] [patch] Use [bounded nanoseconds](gap_audit.md#transition-timing-patch) for CSS transitions. Verify linear and symmetric midpoint ties with translucent colors.
- [x] [patch] Preserve [device damage](gap_audit.md#device-damage-patch) across extreme coordinates and keep fractional text sizes through layout.
- [x] [patch] Preserve [diagonal gradient placement](gap_audit.md#diagonal-gradient-placement-patch) for opaque spans and translucent pixels. The public angle API still takes degrees.
- [x] [patch] Preserve exact [affine image placement](gap_audit.md#affine-image-placement-patch) across texel and device coordinates. Public unit types remain under [#634](https://github.com/ryancinsight/metis/issues/634).
- [x] [patch] Share [native DPI rounding](gap_audit.md#webview-display-scale-patch) with the WebView2 startup argument. [#634](https://github.com/ryancinsight/metis/issues/634) remains open for angles, timeout units and coordinate types.
- [x] [patch] Verify 0.5.1 layout, image sampling, translucent transitions, browser input bounds, inventory validation and packaging regressions against the [recorded cases](gap_audit.md#presentation-and-packaging-regressions).
- [x] [patch] Rebuild semantic references after a nested edit. Verify [role-specific names](https://github.com/ryancinsight/metis/issues/638) in the shared projection and native capture.
- [x] [patch] Exercise keyboard, IME and [accessibility rejection](https://github.com/ryancinsight/metis/issues/655) through the native form and replay status recovery and explorer slot reuse in the browser. Qualify [independent raster readback](https://github.com/ryancinsight/metis/issues/664) and [clipboard rejection](scripts/browser_clipboard.py) on a disposable display for [#643](https://github.com/ryancinsight/metis/issues/643).
- [x] [minor] Verify 0.6.0 [canvas notifications](gap_audit.md#canvas-notifications-minor), coalesced frames and teardown against the manual heatmap control.
- [x] [patch] Verify the [Iris browser fixture](https://github.com/ryancinsight/metis/pull/660) with registry Iris 0.2.2 and the current native clipboard trace. Keep the [Safari control](https://github.com/ryancinsight/metis/issues/664) independent.
- [x] [patch] Restore the standalone parser build with the workspace Moirai PAL revision.
- [x] [patch] Verify the platform and markup candidate archives against [published Moirai PAL 0.12.1](https://crates.io/crates/moirai-pal/0.12.1).
- [ ] [patch] Reconcile package versions before release. Public metis-platform 0.5.0 still lacks the Eunomia derive feature. Repeat the [registry consumer](gap_audit.md#presentation-and-packaging-regressions) after the coordinated release.
- [ ] 0.5.1–0.5.9+: qualify current lifecycle and rejected-frame behavior, freeze evidence baselines, and reconcile provider/package status.
- [x] [patch] Check [native-only Windows compilation](gap_audit.md#native-integration-review) with WebView2 disabled after combining the display-scale change with the desktop host.
- [x] [patch] Pin [Hermes SIMD 0.11](gap_audit.md#native-controls) for clean native control consumers. Confirm its registry availability separately before release.
- [x] [minor] Compose [native forms](crates/metis-platform/examples/native_form.rs) from text fields, dropdowns, radio groups, tab pages and responsive layouts. Preserve committed state across suspension and rejected IME updates. Retain the browser and embedded page routes. See [verification](gap_audit.md#native-forms).
- [x] [minor] Compose [native controls](crates/metis-platform/src/native/controls/design.md) in the retained host. Verify input, focus, exact slider steps and redraws through the public driver. See the component lifetime evidence below.
- [x] [arch] METIS-COMPONENT-001 · [ADR 0065](docs/adr/0065-keyed-component-ownership.md) specifies [keyed ownership](https://github.com/ryancinsight/metis/issues/703). The [same scenarios](crates/metis-starter/examples/ownership/scenario.rs) run the clinical form and greeting on software and DOM hosts. An [edit during submission](https://github.com/ryancinsight/metis/issues/718) revokes publication while the page drains the authenticated exchange.
- [ ] [minor] Apply stable keys to [virtual row projections](https://github.com/ryancinsight/metis/issues/708) under [METIS-LIST-002](#METIS-LIST-002) after settling overflow. The [remaining Rune issues](https://github.com/ryancinsight/metis/issues/697) track independent host qualifications.
- [x] [minor] Project the native form into AppKit AX and AT-SPI with [independent reader and IME checks](scripts/native_input/design.md#installed-desktop-checks).
- [x] [patch] Verify IBus and Fcitx composition plus Orca under both [X11 and Wayland](scripts/native_input/design.md#probe-observations).
- [x] [patch] Check [Japanese input on macOS](scripts/native_input/design.md#probe-observations) with the input method selected after form activation.
- [x] [patch] Keep AppKit AX focus on the active control after a delayed initial focus notification.
- [x] [patch] Confirm [VoiceOver, NVDA and Orca](scripts/native_input/design.md#probe-observations) output alongside focus and activation.
- [x] [patch] Confirm marked Hiragana and cancellation on a [fresh Mac](scripts/native_input/design.md#probe-observations).
- [x] [patch] Reproduce [Japanese composition in the system edit](scripts/native_input/design.md#replay-of-package-699ccb1e-on-hosted-windows) on Server 2022 and 2025 and verify the packaged application against it in GitHub Actions.
- [x] [minor] Pass only `SystemRoot` to native Windows sessions. Verify [Japanese preview, commit and cancellation](scripts/native_input/design.md#windows-native-process-environment) on Server 2025 with the independent EDIT and the browser-free kit.
- [ ] [patch] Resolve [Server 2022 deactivation and exit](https://github.com/ryancinsight/metis/actions/runs/52586653953/job/162717161225). Both v11 runs on Default match all five input states. Repeat on a GitHub runner with Japanese installed before sign-in. Require a responsive U.S. layout, unchanged text and exit within ten seconds.
- [x] [patch] Preserve [interrupted capture evidence](scripts/native_input/design.md#windows-native-process-environment). Check the owned form, one accessible Patient ID, exact Japanese input, timed EDIT shutdown and four direct edits on [Windows 11 Arm64](https://github.com/ryancinsight/metis/actions/runs/52588114764/job/162722214830) and [Server 2025](https://github.com/ryancinsight/metis/actions/runs/52586653953/job/162717160483).
- [x] [patch] Allow the standalone Windows form to [service input windows](scripts/native_input/design.md#probe-observations) on its UI thread.
- [x] [patch] Keep the [packaged WebView2 page](crates/metis-webview-page/README.md#build) synchronized with the pinned dependencies and check the loader and module as a pair.
- [x] [patch] Reproduce the packaged WebView2 loader and module byte for byte on [Ubuntu](https://github.com/ryancinsight/metis/actions/runs/51406093818/job/158837805895) and macOS from isolated build directories.
- [x] [minor] Match the four WebView2 theme choices and decimal unit steps through keyboard, pointer and AX in the [native form](docs/manual/native.md#run-the-visible-form). Keep installed IME and screen reader qualification [separate](scripts/native_input/design.md#installed-desktop-checks).
- [x] [minor] Edit all three [native demo numbers](crates/metis-app/README.md#drive-the-native-form) through the existing software form. Preserve drafts across focus changes and submit a complete capture through the backend.
- [x] [minor] Drive native applications without WebDriver. The [demo](crates/metis-app/README.md#drive-the-native-form) checks semantic actions over real IPC. See [native and web evidence](gap_audit.md#native-application-automation).
- [x] [minor] Present and step native framebuffer windows on AppKit, Win32, X11 and Wayland through the [desktop provider](crates/metis-platform/src/native/desktop/design.md). See [platform verification status](gap_audit.md#desktop-window-sessions).
- [x] [major] Separate the [native-only executable](crates/metis-app/README.md#select-the-desktop-runtime) from the optional WebView2 runtime. Preserve the default Windows host and the browser service.
- [x] [patch] Check both submissions from the resized X11 window against [the shared transcript checks](scripts/native_input/submissions.py). Wire the same checks into the Win32 desktop job.
- [x] [patch] Run [native-only and embedded form checks](gap_audit.md#desktop-window-sessions) on the same revision. Compare the backend calculation and verify native operation without browser bindings.
- [x] [patch] Verify the [Win32 input run](https://github.com/ryancinsight/metis/actions/runs/48997625836/job/150706509162) on a Windows desktop.
- [x] [patch] Correct [manual and scheduled browser job conditions](gap_audit.md#browser-dispatch) while keeping the required matrix and aggregate gate intact.
- [ ] [minor] Compare the same form journey with installed window input under [#629](https://github.com/ryancinsight/metis/issues/629). Keep browser qualification independent.
- [x] [minor] Qualify fractional disk coverage for scientific markers in 0.6.0. See the [raster audit](gap_audit.md#fractional-disks).
- [x] [minor] Qualify 0.6.0 clipped path geometry, label exclusion and original endpoints against [the raster audit](gap_audit.md#clipped-raster-paths).
- [ ] 0.6.0–0.6.9+: qualify installed Windows, macOS and Linux host boundaries and record the mobile support decision.
- [ ] 0.7.0–0.7.9+: close input, text, accessibility and presentation behavior on the declared hosts.
- [ ] 0.8.0–0.8.9+: close content, scoped services, migrations and distribution with a packaged host replay.
- [ ] 0.9.0–0.9.9+: qualify release metadata, provider identities, normalized packages, performance, board hygiene and proposed freeze scope.
- [ ] 1.0.0-beta.1 → 1.0.0-rc.1 → 1.0.0: approve the supported surface, verify the exact candidate, and promote authorized channels.
- next: run the 0.5.1 lifecycle sprint on the current 0.5.0 baseline.

<a id="METIS-CURRENT-PROVIDERS-001"></a>
## METIS-CURRENT-PROVIDERS-001 — Admit current provider defaults [major]
- milestone: M-release.

- Status: blocked; priority: feature; owner: current-provider integration; target: 0.5.0; last-update: 2026-10-28.
- Public contract: exported Color's Eunomia-owned Pod/Zeroable traits follow
  the canonical 0.11 provider; AssetError's public From<Consus DecodeError>
  follows Consus 0.4. The intermediate 0.10/0.3 checkpoint remains historical.
  ADR0062 records the0.5 boundary for all13 packages/31 internal requirements.
- Verification repairs: canonical blocked/P1 metadata; the unchanged shared
  numeric summary now has an unambiguous module owner. All424 Python tests
  and the unchanged pinned conformance gate pass locally; full exact-head
  hosted verification remains required.
- Hosted follow-up: PR38800495183 and full manual38800512106 pass at3f6efbee,
  including Windows, Apple and all three browser engines. The earlier Firefox
  timeout remains historical evidence with unproven cause; diagnostics preserve
  the failure result and60-second deadline. Refresh gates after main reconciliation.
- Canonical root/fuzz graphs and actual verification are recorded above.
  No old provider/source substitution or compatibility adapter is used.
- Remaining: refresh normalized packages, affected consumers and full exact-head
  hosted verification before merge/publication. The prior external Color identity
  proof and independent3f6efbee review remain evidence, not fresh-head acceptance.
- External prerequisite resolved: consus-raster0.3.0 from beae4ce7 is published
  with original archive SHA256 afd23ddad2b241d76bb9d1ee08dfb7002c3fe3fdf95aac9bc9aa33e86c54e7c9.
  Use only existing configured Cargo credentials after verification; never inspect
  or change credentials, publisher registration, permissions or deployment settings.
- Security renewal: the old ZIP/cohort blocker is superseded by main #508's
  coherent Consus 0.4 / Eunomia 0.11 / Gaia 0.6.10 / Moirai 0.11 graph.
  This supplement retains that manifest and both locks exactly, without any
  advisory/source exception. The full upload hold remains for final source,
  API/package/native/platform/browser and exact-head review/acceptance.
- Historical security blocker ([held owner checkpoint](https://github.com/ryancinsight/metis/commit/0a9544957a1b748c32c89fe798e1e579637bbb9a), 2026-10-19):
  - Security blocker: RUSTSEC-2026-0367/0368/0369 rejects ZIP2.4.2 through Git
    Gaia0.6.0. Current Git Gaia0.6.9 requires Git Moirai0.10, incompatible with
    this Metis/Consus0.3 public cohort's0.9.3 requirements. Both targeted update
    and normal manifest-driven online resolution fail; coordinate the provider
    cohort before renewing acceptance (ADR0062).
- Rejected candidate: [rejected registry candidate](https://github.com/ryancinsight/metis/commit/ebc1310400eab11ab4fc238c5a4a234e97805215)'s source-equivalent registry Gaia0.6.9 removes
  the advisories and preserves public Git identities, but the committed source
  gate rejects that direct dependency, including dev dependencies. Its refreshed
  Windows jobs117881269863/117881344606 fail. Restore the original Git graph;
  do not add a registry exception, ignore advisories or pin an older provider.
  The failed candidate remains in history and cannot authorize merge/publication.
- Coeus0.13 remains with its owner and separately blocks the prepared RITK
  cases. Miri stays deferred. Incoming RITK requirements already admit Metis0.5.

The workspace retains the published 0.5.0 versions until the separate
[0.6.0 release](gap_audit.md#native-integration-review). Use the Git revision
for the unreleased native controls.

## M-platform: restricted desktops on every host — needs: none
- exit: Windows, macOS, and Linux hosts run the restricted desktop behind their OS boundaries; the mobile matrix is decided; the WebView page lifecycle is Rust-owned.
- [Métis #629](https://github.com/ryancinsight/metis/issues/629) tracks standalone macOS and Linux hosts. The desktop feature adds framebuffer providers under the shared Windows close, destruction and tick policy.
- [minor] Remaining for #629 includes installed input, redraw and shutdown evidence on all three systems, then AsterSlice load, picker cancellation and fusion checks on all supported desktop hosts.
## M-input: controls, text, and view machinery — needs: none
- exit: shared UI state, IME, accessible controls, localized strings, virtualized lists, and bounded transitions hold in both hosts.
## M-content: reads, assets, graphics, and files — needs: none
- exit: selected-file reads diagnose cleanly, assets are hostile-content safe, custom graphics conform, the browser writes only changed DOM state.
## M-system: integration, services, migration, distribution — needs: none
- exit: desktop services scoped, network/shell/sidecars sandboxed, egui/Tauri apps migrated without behavior loss, installers and signed updates per platform.
## M-release: provider coherence and publication readiness — needs: none
- exit: the provider graph is coherent at head, the Python first release is complete, resource/latency evidence committed, capability/target closure holds.
## M-board: record hygiene — needs: none
- exit: ADRs within budget, closed priority set with an item-block budget, every cited residual owned, no unlanded peer commits or stale tree dirt.
## Milestone M-1.0: stable host release (authority-gated) — needs: M-platform, M-input, M-content, M-system, M-release, M-board
- exit: `cargo semver-checks`, publish dry-run, `cargo doc`, full native/browser verification green, zero open correctness items. Veto: release authority sets the API-freeze contents; never forces `publish = true` without it.
## M-ecosystem: consumer-owned embedding (ritk, helios) — needs: M-1.0
- exit: consumer receipts on their own boards; does not gate 1.0.
- ladder: [ADR 0063](docs/adr/0063-release-scope-1-0.md); every open item below carries exactly one `milestone:`.


<a id="METIS-PYPI-FIRST-RELEASE-001"></a>
## METIS-PYPI-FIRST-RELEASE-001 — Complete the genuine Python first release [patch]
- milestone: M-release.

- Status: blocked; priority: feature; owner: PyPI pipeline repair; last-update: 2026-10-29.
- Identity: distribution `metis-ui`, import `metis`, crate `metis-python`;
  version comes from `[workspace.package].version` (0.5.0 at inspection).
  Only a published GitHub release tagged `metis-ui-v0.5.0` starts upload;
  branch pushes, Rust release tags and manual verification do not.
- Account evidence: the user confirms a pending publisher. Its required binding
  is owner `ryancinsight`, repository `metis`, workflow `python-release.yml`,
  environment `pypi`. The GitHub environment exists. Detailed PyPI binding and
  expiry remain unverified because the available account page requires login;
  do not add a duplicate or infer an expiry. Any binding correction requires
  specific approval.
- Run evidence: 35507532874 builds and validates the full wheel set, then skips
  publishing because it is manual verification. No matching Python release is
  present; public PyPI JSON returns 404. That historical green run is not proof
  of current source acceptance or an attempted/failed PyPI upload.
- Main reconciliation: #508 merged as 406b13cb21cb6183fa29246af959463bd6cb09c4.
  Its final head 919e37dc00030a9c87b7975c61cdb7c75ca4e5f1 passes lockfile,
  debt, Windows, Apple, native QUIC and aggregate checks in run 40627800325.
  Browser, fuzz and the release SemVer gate are skipped in that run. The old
  lockfile failure at 13542f6 and root-checklist debt are superseded; this
  continuation retains #508's source and native planning unchanged.
- Source hold: #505's provider/security and upload hold remains explicit.
  #509 owns the member hook repair and Atlas #551 its shared tooling; those
  owners and the protected Pi work remain intact. No full Atlas suite or
  release acceptance is inferred from the selected #508 jobs.
- Pipeline increment: the existing member caller retains validated archive
  name/version, source commit, SHA256 and size before upload. A release-only
  read-back compares the exact PyPI file set, hashes, sizes and availability,
  then installs the exact binary wheel and runs the binding value tests.
  Pull requests run bounded archive/index/caller tests; manual verification
  retains its full wheel matrix and produces a receipt without publishing.
- Hosted renewal: the independently [reviewed publishing candidate](https://github.com/ryancinsight/metis/commit/f08ccabd432296cce01a218643b7af3ff4390372) passes its
  normal hooks, 21 Python verification jobs and the genuine fuzz campaign.
  All 18 wheels and the sdist match their immutable-source receipt and pass
  strict package checks. Windows passes its debug, minimal transport, Python,
  installer and release-test stages, then exhausts the 20-minute job allowance
  with no cache available. Align Windows Cargo/Maturin verification with native
  packaging's explicit compiler host target and use that artifact directory
  throughout. A real Cargo regression fails on the duplicated target trees
  and passes when packaging reuses the verified executable. Every stage,
  feature, profile and job/command/nextest bound remains unchanged; final hosted
  timing and acceptance remain required. Firefox repeats its
  authenticated-fragment HTTP deadline failure
  on unchanged source. Preserve this blocker and retain HTTP logs in artifacts;
  no cause or successful browser acceptance is inferred from the diagnostic.
- Windows acceptance: the [reviewed cache repair](https://github.com/ryancinsight/metis/commit/a4eaef918e7ad21f5dbaf7085c1c26d728b95e83)
  passes all 29 stages in 18m37s without a warm cache or deadline changes.
  Packaging compilation takes 19s instead of the previous 152s. Its full fuzz,
  native transport, Apple, Chromium and WebKit checks pass. Firefox still fails
  negative probes after an initial fragment succeeds; the service reports a
  fatal transport error, whose phase/kind were previously absent.
- Native HTTP correction: a real two-peer regression fails after 5.012s on the
  serial loop and passes in 9ms with bounded concurrent I/O. One application
  owner serializes ready requests; provider pool backpressure waits for an
  actual released slot. All 21 HTTP tests, including exact grant replay and
  cancellation cleanup, and all 48 backend tests pass. Phase/kind diagnostics
  preserve typed codes without peer payloads. Final revision review and hosted
  Firefox/cross-engine/platform acceptance remain required; this local proof
  does not establish Firefox causality or remove protected owner/release holds.
- Source-provenance correction: independent review of the initial candidate finds that the
  shared sdist job checks out a mutable release tag. The member now pins its
  receipt/test jobs to the event SHA, reproduces the sdist at that commit using
  Maturin 1.14.1 and rejects any path/type/mode/link/content difference before
  upload. No shared-builder or hook source is changed. End-to-end prerelease
  publishing remains unqualified because the shared builder compares raw tags
  with canonical Python metadata; the planned first stable version is 0.5.0.
- Acceptance: complete the provider/source holds, final exact-head checks and
  independent review; match the existing pending binding; publish the real
  release and verify versions, distributions and source/hash receipts. Do not
  publish an empty release to retain a name. Archive/index/caller contracts and
  workflow syntax are checked locally; new exact-head independent review,
  normal hooks, hosted wheels, full source gates and live index proof remain.


### Delivery criteria

- [x] Resolve project/import/tag identity and inspect actual upload execution.
- [x] Record user-confirmed pending publisher and the required existing binding.
- [x] Reconcile #508's lockfile/debt repair while preserving #505's upload hold,
      #509's hook ownership and the native promotion item byte-for-byte.
- [x] Add and test archive/source receipts and strict PyPI read-back; retain
      manual verification and distinguish historical wheel proof from publication.
- [ ] Obtain independent review and normal-hook/hosted proof for this exact head.
- [ ] Verify detailed pending binding and expiry from the account or actual notice.
- [ ] Complete provider/source holds and final exact-head checks/review.
- [ ] Publish the genuine gated release and retain index/source receipts.

<a id="METIS-WEBVIEW-RUST-001"></a>
## METIS-WEBVIEW-RUST-001 — Rust-owned Windows page lifecycle [minor]
- milestone: M-platform.

- Status: todo; priority: feature; owner: Metis presentation; last-update: 2026-11-27; risk: application behavior lost during script removal.
- Scope: [PR 604](https://github.com/ryancinsight/metis/pull/604) replaced the form's 125 and permission probe's 88 embedded JavaScript lines with Rust/WASM presentation and typed WebView2 bridge bindings. Remaining scope is installed Windows acceptance for menu focus/dismissal, physical shortcuts, malformed-reply recovery, native camera and microphone denial events, and teardown/remount cleanup.
- Acceptance: real Windows journeys preserve those remaining behaviors; page listeners, permission watches, media tracks and settlement work detach on teardown and remain bounded across remount.
- Verification: drive the installed packaged pages through physical input and native WebView2 events; assert focus, command, visible malformed-reply recovery, all four native permission kinds and listener/permission resource counts before and after teardown/remount.
- Design: [ADR 0059](docs/adr/0059-windows-rust-pages.md) defines PAL mechanisms, Rust page ownership and generated-asset coherence for Metis 0.5.0 and Moirai 0.9.0. PR 604 establishes input-sensitive admitted replies, rejected-reply recovery, a dark-theme command, native geolocation/notification denials and browser camera/microphone rejections; it does not establish the remaining acceptance cases above.

<a id="METIS-BROWSER-READ-001"></a>
## METIS-BROWSER-READ-001 — Diagnose selected-file reads
- Status: blocked; priority: correctness; integrator: root; last-update: 2026-09-22.
- milestone: M-content.
- Scope: preserve format-neutral provider read failures and reproduce real chooser reads; DICOM semantics remain in RITK.
- Acceptance: exact failing operation identified, owning fix verified on saved MRI-DIR Chromium/Firefox/WebKit gallery and byte oracles.
- Risk: [patch]; dependencies: merged Moirai bounded reader; current baseline is RITK hosted run `35690425860`, RITK PR #588 merge `27ac7d12bc69a04f7fb12e5ba41ef8fd4fe93aa9`, Metis `ad27d2148cc6b8fa9702cbbd4f37d9e106aa6535` and Moirai `0e2e1bbb2d81e16dd9c694ba46a9e9710e034417`.
- Historical evidence: [increment records](docs/backlog/evidence.md#metis-browser-read-001).
- Blocker: SafariDriver/WebKit selected-file authorization; run 35690425860 reproduces the denial after SafariDriver accepts the chooser request, and no Metis read API can grant the denied access. Re-open when the same real selected file is readable under a corrected browser/runner authorization path. DICOM remains in RITK.

<a id="METIS-DESKTOP-001"></a>
## METIS-DESKTOP-001 — Native restricted desktop [arch] [major]
- Status: todo; priority: feature; owner: Metis Windows host + Moirai; last-update: 2026-10-12; ADR: [0032](docs/adr/0032-display-scale.md); dependencies: METIS-AUTHORITY-001, METIS-COMMANDS-001; risk: trust boundary
- milestone: M-platform.
- Scope: Windows native window/system WebView, real events, multi-window lifecycle and OS-restricted renderer; macOS/Linux have separate items below.
- Acceptance: actual visible form, pointer/keyboard/resize/DPI/close/reopen; file/network/process denial probes; IPC remains functional under restrictions and all child processes drain.
- Demonstration: [V05](docs/VERIFICATION.md#V05), actual Windows window captures, keyboard journey and permission-denied results in the manual.
- Decision: [ADR 0015](docs/adr/0015-native-window-provider.md) (accepted); [ADR 0032](docs/adr/0032-display-scale.md); the display-scale row of [gap_audit.md](gap_audit.md) holds the physical-mouse and monitor-transition trigger.
- Historical evidence: [increment records](docs/backlog/evidence.md#metis-desktop-001).
- Open: file, network and process denial probes, installed IME and WebView2 composition, screen-reader traversal and native accessibility, broader OS permission enforcement, heterogeneous-DPI transitions and full macOS and Linux host qualification (METIS-MACOS-001, METIS-LINUX-001).

<a id="METIS-RELEASE-001"></a>
## METIS-RELEASE-001 — Publication readiness [patch]
- Status: blocked; priority: feature; owner: Metis delivery; integrator: root; last-update: 2026-09-17; dependencies: METIS-DISTRIBUTION-001, METIS-CONFORMANCE-001; blocker: crates.io trusted-publisher registration and explicit release authority are external; re-open: registrations and release authority are available without adding repository secrets
- milestone: M-release.
- Scope: release-readiness metadata, package dry runs, final manual and platform evidence; registry authentication uses Atlas OIDC workflows without personal keys; preparation continues without release authority.
- Acceptance: dependency-closed packages and exact-revision evidence; release execution is blocked until explicit authority, registry publisher registration, rollout and rollback details are available.
- Historical evidence: [increment records](docs/backlog/evidence.md#metis-release-001).
- [moirai-quic 0.12.0](https://docs.rs/crate/moirai-quic/0.12.0) is available. Recheck normalized package resolution and the installed Git-based `moirai-webview` path per channel. The [release checklist](docs/backlog/v1-release-checklist.md#package-responsibilities) records the separate Rust, desktop and Python routes. Publication follows this item's release authority.
- Recheck (2026-09-09): the Metis remote is HTTPS, local Git has no signing or SSH-key configuration, and the checked-in callers still contain no registry secret path. GitHub API inspection found zero Actions secrets or variables and two empty environments, `crates-io` and `pypi`, without protection rules. Trusted-publisher registration and release authority remain external; no key or token is requested from the developer. The visible browser is signed out.
- Clarification (2026-09-09, `27853cc`): runtime IPC authentication uses an ephemeral symmetric session MAC key; it is never persisted or exposed to CI and is unrelated to registry or signing credentials.
- Demonstration: [V10](docs/VERIFICATION.md#V10), locally built package installation/recovery instructions and actual captures before any publication.

<a id="METIS-INPUT-001"></a>
## METIS-INPUT-001 — Interactive controls and shared UI state [minor]
- Status: todo; priority: feature; owner: Metis UI/host; last-update: 2026-09-18; dependencies: METIS-BROWSER-001, MOI-WINDOW-KEY-MODIFIERS-2026-09-15; risk: native shortcut modifier state loss; ADR: 0014, 0027
- milestone: M-input.
- Scope: buttons, checks, radios, sliders, editable fields, select/menu/dialog controls; focus, pointer capture, drag/drop, wheel/touch/modifiers, shortcuts, reusable state/actions and subscription teardown.
- Acceptance: keyboard and pointer/touch journeys update identical model values; disabled controls reject action; focus survives rerender and subscriptions detach on close; real hit targets agree with rendered geometry.
- Demonstration: [V02](docs/VERIFICATION.md#V02), settings workbench; repeat on each native host as it becomes supported.
- Historical evidence: [increment records](docs/backlog/evidence.md#metis-input-001); live browser journeys are the control, dialog, pointer-capture, pointer-metadata, wheel-metadata, gesture-policy and file-drop sections of [VERIFICATION](docs/VERIFICATION.md).
- Residuals: trusted physical file-drop evidence, Safari/WebKit selected-file authorization for saved-study reads, installed IME journeys, screen-reader traversal, provider-private resources, post-drop allocation measurement and native-host visual evidence remain open. RITK real-study opening and decoding now pass on Chromium and Firefox in [run 35089121864](https://github.com/ryancinsight/ritk/actions/runs/35089121864); re-open this item when the remaining dependencies land.

<a id="METIS-TEXT-001"></a>
## METIS-TEXT-001 — Text, selection and IME [minor]
- Status: todo; priority: feature; owner: Metis input/presentation; last-update: 2026-12-17; dependencies: METIS-INPUT-001; risk: text corruption
- milestone: M-input.
- Scope: DOM text first; grapheme selection, composition/preedit/commit/cancel, clipboard/undo, wrapping, fallback fonts, bidi and text scaling. Custom renderer requires its own admitted text contract.
- Acceptance: Unicode fixture strings/selection ranges and caret/line geometry match the contract; native IME exercised per OS, including CJK, combining marks, emoji and mixed-direction input.
- Demonstration: [V03](docs/VERIFICATION.md#V03), editing specimen with actual composition and committed captures, locale/font details and keyboard instructions.
- [minor] [#694](https://github.com/ryancinsight/metis/issues/694) shares the native grapheme boundary and protects committed text during preedit. Retain each field's admission limits. Installed IME qualification remains open.
- [patch] [#695](https://github.com/ryancinsight/metis/issues/695) distinguishes 東京 and 大阪 in the native form. Verify both weights and full and half-width advances with the [embedded face set](crates/metis-platform/fonts/mplus/README.md). Track shaping, missing scripts and caret geometry in [#697](https://github.com/ryancinsight/metis/issues/697).
- Historical evidence: [increment records](docs/backlog/evidence.md#metis-text-001).
- Lease discharged: `scripts/browser_text_geometry.py`, `scripts/browser_text_stability.py`, `scripts/browser_text_font.py`, `scripts/tests/test_browser_text_geometry.py`, `scripts/tests/test_browser_text_stability.py`, `docs/manual/browser.md`, `docs/VERIFICATION.md` and `backlog.md`.
- Residuals: selected fallback-face identity, cross-engine and native bidi/line/font geometry, trusted clipboard contents/permissions, an installed CJK or other native IME journey and assistive-technology acceptance remain open.

<a id="METIS-A11Y-001"></a>
## METIS-A11Y-001 — Accessible application interaction [minor]
- Status: todo; priority: feature; owner: Metis host/UI; last-update: 2026-12-17; dependencies: METIS-INPUT-001; risk: inaccessible controls
- milestone: M-input.
- Scope: semantic DOM roles/names/states, focus/action mapping, announcements, reduced motion/high contrast/zoom; OS accessibility bridge for any custom UI path.
- Acceptance: semantic tree identity/actions and keyboard-only completion pass; actual supported screen readers traverse and operate the application; document platform limits instead of claiming certification from tree presence.
- Demonstration: [V03](docs/VERIFICATION.md#V03), readable focus/contrast/zoom captures plus semantic/action and assistive-technology evidence.
- [patch] [#701](https://github.com/ryancinsight/metis/issues/701) batches Windows UI Automation properties per observation and records action timings. Retain the real edit, submit and result assertions on Windows.
- Historical evidence: [increment records](docs/backlog/evidence.md#metis-a11y-001).
- Residuals: supported screen-reader speech, host-specific forced-colors/reduced-motion acceptance and installed-client traversal remain open.

<a id="METIS-MACOS-001"></a>
## METIS-MACOS-001 — macOS restricted desktop [arch] [minor]
- Status: todo; priority: feature; owner: Metis macOS host + Moirai; dependencies: METIS-DESKTOP-001; risk: OS boundary
- [minor] The [desktop framebuffer adapter](crates/metis-platform/src/native/desktop/design.md) supports AppKit. [Installed qualification](gap_audit.md#desktop-window-sessions) remains open.
- milestone: M-platform.
- Scope: native window/WebView events, accessibility/IME integration, process containment, sandbox restrictions and teardown; share broker semantics, not Windows implementation details.
- Acceptance: host-native [V05](docs/VERIFICATION.md#V05) plus unauthorized file/network/process denial, child drain and positive IPC; cross compilation alone cannot close this item.
- [x] [patch] Native application/window menus: moirai-webview 0.1.2 handles Quit, Close, Minimize, Zoom and full screen in Rust. Focused ⌘Q/⌘W exit, exact Unicode output and actual geometry/state pass; capture-obscured glyphs remain separate visual evidence.
- [x] [minor] Native external logo links: Metis 0.4.0/moirai-webview 0.2.0 validate signed exact HTTPS authority and hand popup links to the OS in Rust. Manifest/plist/page tests pass; installed macOS opens the exact Metis URL and retains Unicode Greet. Real unlisted/existing-frame/subframe links and two onload popup attempts produce zero handoffs; the permitted control produces one. [ADR 0057](docs/adr/0057-native-external-links.md).
- Demonstration: actual macOS window/permission captures and manual setup/troubleshooting from the tested revision.
- Local increment (2026-10-11) [minor]: shared frontend packages in a Moirai AppKit/WKWebView host; `apple build|run` and macOS `dev --watch` exist. Ad-hoc bundle validation and process calculation/cleanup pass. Native interaction and OS-denial evidence remain open; [manual](docs/manual/apple.md), [ADR 0055](docs/adr/0055-apple-application-bundles.md).
- macOS identity correction (2026-10-11) [patch]: the starter declares its vector-derived ICNS; packaging copies it and declares `CFBundleIconFile`. Development uses the same signed bundle path. All ten decoded dimensions and exact interior colors pass; malformed, oversized, linked and missing icons preserve every owned output byte. Dock observation requires an unlocked desktop.
- Historical evidence: [increment records](docs/backlog/evidence.md#metis-macos-001).
- Native Greet correction (2026-10-12) [patch]: target Metis 0.2.1; require moirai-webview 0.1.1's status/MIME/length response contract. Actual macOS clicks return exact Rust greetings for normal, Unicode and empty names; eight real provider tests and three Apple ABI checks pass.

<a id="METIS-LINUX-001"></a>
## METIS-LINUX-001 — Linux restricted desktop [arch] [minor]
- Status: todo; priority: feature; owner: Metis Linux host + Moirai; dependencies: METIS-DESKTOP-001; risk: OS/display boundary
- [minor] The [desktop framebuffer adapter](crates/metis-platform/src/native/desktop/design.md) supports Wayland and X11. [Installed qualification](gap_audit.md#desktop-window-sessions) remains open.
- milestone: M-platform.
- Scope: native WebView hosting under Wayland and X11, input/accessibility/IME, process containment, permission restrictions and bounded teardown.
- Acceptance: [V05](docs/VERIFICATION.md#V05) on both display paths, positive IPC and unauthorized file/network/process denial; unavailable prerequisites produce actionable errors, never sandbox bypass.
- Demonstration: actual captures and distribution/display prerequisites in the manual; no support inferred from a Linux build.
- Portability increment (2026-09-24): the workspace now builds, lints (`clippy -D warnings`) and passes its script suites on Linux, and `metis dev --watch` polls a bounded fingerprint where no native notifier exists. Moirai PR #458 (merge `693350c7`) contains process trees in a POSIX process group on Linux, Android and Apple targets and lets `set_value` select a `<select>` option; with the lock advanced, all 548 workspace tests pass on Linux, including the three `metis-app` process tests, and the browser theme commands use the provider instead of rebuilding options. A parent crash still leaves a Unix group unsignalled, unlike a kill-on-close job.

<a id="METIS-ASSETS-001"></a>
## METIS-ASSETS-001 — Images, vectors and media assets [major]
- milestone: M-content.
- Status: todo; priority: feature; owner: Metis asset/presentation + existing Atlas format providers; last-update: 2026-09-21; dependencies: METIS-BROWSER-001, METIS-AUTHORITY-001; risk: hostile content
- ADR: [0019](docs/adr/0019-raster-display-command.md); the public `DisplayCommand` enum addition is a major release change and has no version bump until release authority opens a release increment.
- Scope: bounded local asset loading, image/SVG presentation, font loading and browser audio/video controls; validate paths/origins, dimensions/decoding budgets and target permissions.
- Acceptance: malformed/truncated/oversized/traversal assets fail; declared colors/alpha/aspect ratio/orientation match fixtures; media error and teardown states release resources.
- Demonstration: [V06](docs/VERIFICATION.md#V06), actual asset gallery with source attribution and load/error states.
- Historical evidence: [increment records](docs/backlog/evidence.md#metis-assets-001).
- Residuals: native formats beyond the admitted PNG/JPEG subset and clinical orientation metadata, selected fallback-face identity, cross-engine/native font metrics, video playback/native media providers, GPU vectors, and runtime shell rendering on a Windows install remain open under V06; browser local-mark decode, font resource loading, audio playback, media error/teardown, SVG admission, ICO packaging and format-neutral pixel-grid orientation contracts are closed.

<a id="METIS-GRAPHICS-001"></a>
## METIS-GRAPHICS-001 — Custom graphics conformance [arch] [minor]
- Status: todo; priority: feature; owner: Metis custom renderer over Iris; last-update: 2026-09-13; dependencies: METIS-VISUAL-001, METIS-LAYOUT-001; risk: rendering/lifetime correctness; delivery: Metis PR #97, merge `81d7dff`
- milestone: M-content.
- Scope: admitted vector/image/transform/clip operations and accelerated display path where required by the custom-UI demonstrator; retain one rendering contract and verify Atlas GPU ownership before additions.
- Acceptance: geometry/color/alpha and device-loss/recreate tests; differential software/device output under justified raster bounds; measured profile justifies acceleration and accounts for memory cost.
- Demonstration: [V06](docs/VERIFICATION.md#V06); this path never gates the DOM/browser migration and cannot stand in for HTML5 compatibility.
- Recovery increment (2026-09-19): the real Edge/NVIDIA device-loss scenario exposes false-success presentation after loss; Moirai `98579514` corrects the owning observer. The repeated gate reports typed loss, creates device 2, checks all 1,024 changed pixels, retains the canvas and seven input guards, then records zero guards and session closure. [ADR 0036](docs/adr/0036-browser-webgpu-canvas.md), [V06](docs/VERIFICATION.md#V06); bounded trace and PNGs under `output/browser/gpu-recovery` bind source/lock/WASM digests.
- [x] [patch] Trace [ordered pixel contributors](docs/VERIFICATION.md#synthetic-frame-diagnostics) in synthetic software tests for [#716](https://github.com/ryancinsight/metis/issues/716).
- [x] [patch] Compare [incremental repaints](docs/VERIFICATION.md#incremental-repaint-comparison) with fresh layout, full software redraw and independent layer arithmetic after reflow, stacking, opacity, clipping, movement and removal ([#715](https://github.com/ryancinsight/metis/issues/715)).
- Historical evidence: [increment records](docs/backlog/evidence.md#metis-graphics-001).
- Residuals: spontaneous driver-reset and other-browser recovery, alpha/vector parity, a measured GPU profile and GPU resource evidence remain open; deliberate device destruction and opaque recovered pixels pass on Edge/NVIDIA.

<a id="METIS-FILES-001"></a>
## METIS-FILES-001 — Scoped files and persistent state [minor]
- Status: todo; priority: feature; owner: Metis broker + owning Atlas storage provider; last-update: 2026-09-15; dependencies: METIS-DESKTOP-001; risk: user data/TOCTOU
- milestone: M-content.
- Historical evidence: [increment records](docs/backlog/evidence.md#metis-files-001).
- Scope: file dialogs, reads/writes/watch, settings/store/database contract and versioned recovery with explicit scope; no raw frontend access to unrestricted paths.
- Acceptance: allowed-handle operations succeed; traversal/symlink/TOCTOU and denied scope fail; atomic writes, crash/disk-full recovery and watcher teardown preserve user data.
- Demonstration: [V08](docs/VERIFICATION.md#V08), document open/save/restart/denial on each supported target; browsers expose selected-file semantics or explicit restrictions.
- Open: persistent storage, native permission policy and non-Windows providers; the Windows common-dialog `native::pick` (file, folder and save selection; RITK PR #392 consumes the folder selection) is the only provider.

<a id="METIS-INTEGRATION-001"></a>
## METIS-INTEGRATION-001 — Desktop integration services [minor]
- Status: todo; priority: feature; owner: Metis host/broker; dependencies: METIS-DESKTOP-001; risk: OS interaction
- milestone: M-system.
- Outcome: menus/tray, clipboard, notifications, global shortcuts, deep links, file associations, opener, single-instance, autostart and window state work on every supported host, each API bound to policy.
- Scope: `crates/metis-platform/src/native/`, `scoped_clipboard.rs`, `scoped_opener.rs`, `autostart.rs`, `single_instance.rs`, `window_state_file.rs` and `crates/metis-platform/Cargo.toml`.
- Acceptance: typed commands/events agree across supported hosts, denial/error paths remain explicit, clipboard/user-content permissions obey host rules and listeners unregister on shutdown.
- Demonstration: [V08](docs/VERIFICATION.md#V08), actual OS interactions and permission failures; capture menus/dialogs where visible and assert nonvisual events.
- Open: global shortcuts, tray, menu bars and window placement exist only under `cfg(windows)` (`crates/metis-platform/src/lib.rs:35`); macOS, Linux and mobile mechanisms follow METIS-MACOS-001, METIS-LINUX-001 and METIS-MOBILE-001. Clipboard has no Linux, macOS or non-text mechanism. Installed-OS click-through evidence for deep links and file associations is missing.
- Open: the `clipboard` feature is off by default and its manifest comment still names a pending Moirai release (`crates/metis-platform/Cargo.toml:26-31`), yet the locked Moirai `f83eb68635c6d948ab4750cb4a10e8c7eb353a24` carries `windows::clipboard`. Nested layouts, SSR/hydration, code hot patching and mobile bundles are rows of [ADR 0003](docs/adr/0003-framework-conformance.md).
- Historical evidence: [increment records](docs/backlog/evidence.md#metis-integration-001).
- next: decide whether the `clipboard` feature stays for a named consumer's size need or deletes with its `cfg` sites, and correct its stale manifest comment.
- basis: 9ba5695ec2d04a76b4d7258b8748cb0e78905185

<a id="METIS-SERVICES-001"></a>
## METIS-SERVICES-001 — Scoped network, shell and sidecars [minor]
- Status: todo; priority: feature; owner: Moirai mechanisms + Metis policy; last-update: 2026-09-21; delivery: [PR #328](https://github.com/ryancinsight/metis/pull/328), merge `e8c37b23e5231234518a29cdc713de0eb21c38d8`; dependencies: METIS-DESKTOP-001, METIS-COMMANDS-001; risk: privilege escalation
- milestone: M-system.
- Scope: HTTP/WebSocket and subprocess APIs, sidecar lifecycle, endpoint/argument allowlists, bounded IO and credential redaction; local test services only by default.
- Acceptance: unauthorized endpoints/commands/arguments fail; transient errors, deadlines, cancellation, crash and cleanup are exercised against real processes/local servers; no shell-string injection or secret output.
- Demonstration: [V08](docs/VERIFICATION.md#V08), connection/process status and denial journey; browsers never receive arbitrary native shell access.
- Network-provider increment (2026-09-21): ScopedHttpProvider adds a native-only Moirai HTTP boundary with a host-owned HTTP(S) origin allowlist, NETWORK capability witness, hop-by-hop header denial, redirect suppression, finite request/response budgets and redacted Debug output. Real loopback exchange and invalid-origin, URL, header, body, bound and capability tests pass. WebSocket, certificate pinning, browser APIs, OS sandboxing and broader sidecar lifecycle remain open.
- Process-provider increment (2026-09-19): Metis `e02ad62` adds `RUN_PROCESS`-witnessed direct execution with host-fixed executable and argument values, bounded stdout, private stderr draining, finite cleanup and real-child denial/redaction/deadline tests; Moirai PR #405 merge `8a8daa60` supplies the opt-in stderr pipe.
- Scoped-network increment (2026-09-21): `ScopedHttpProvider` now exposes a bounded per-request deadline. Expiry drops the Moirai transport future, and a real delayed loopback server observes connection cleanup; focused tests also cover invalid deadlines, unlisted-origin denial and the NETWORK witness. Explicit cancellation is the same future-drop lifecycle and remains transport-owned; OS sandboxing, retries, TLS pinning and broader sidecar orchestration remain open.
- Takeover reconciliation (2026-09-21): the stale network branch was resumed, its lock regenerated outside the Atlas overlay, and the series rebased onto Metis main `3830fe7`; the focused native/WASM gates and conformance guard are green.
- Historical evidence: [increment records](docs/backlog/evidence.md#metis-services-001).

<a id="METIS-MIGRATION-001"></a>
## METIS-MIGRATION-001 — egui and Tauri application migration [arch] [minor]
- Status: todo; priority: feature; owner: Metis framework + application owners; last-update: 2026-09-21; delivery: Metis PR #124 (merge `35ba45c`); risk: lost application behavior.
- milestone: M-system.
- Dependencies: METIS-FILES-001, METIS-INPUT-001, METIS-ASSETS-001, METIS-GRAPHICS-001, METIS-DESKTOP-001, METIS-INTEGRATION-001, METIS-SERVICES-001.
- Named driver: [ritk-snap](../ritk/backlog.md#RITK-SNAP-METIS-001), retaining egui/eframe at RITK while exposing `--metis-native` through merged [PR 269](https://github.com/ryancinsight/ritk/pull/269) (`c1b8130bb`), following [PR 267](https://github.com/ryancinsight/ritk/pull/267) (`2f2058062`). No Tauri dependency is present in its manifest or workspace lock. RITK owns decoder, volume geometry and medical display correctness; Metis supplies the replacement shell.
- Progress: the Windows `ritk-snap PATH --metis-native` workflow opens the synthetic study, renders axial/coronal/sagittal panels, routes wheel navigation by panel, captures a deterministic content golden and rejects a missing study. Browser chooser, keyboard, cine and diagnostic-tool input are now evidenced by RITK PR #522; multiframe/color host capture, matched memory measurements and packaging remain open acceptance work. The current complete operating-system application-window capture is recorded in the RITK user manual.
- Scope: inventory the actual viewer and a distinct pinned Tauri fixture; native Metis implementations replace required UI/state/input/render/file/lifecycle surfaces. First viewer journey opens a local DICOM study, selects its series and displays all three orthogonal views; full cutover retains the whole admitted viewer inventory.
- Acceptance: [V09](docs/VERIFICATION.md#V09) plus RITK opening/frames/color/grayscale prerequisites; required symbols/config/plugins and viewer actions are mapped/tested. Existing bugs cannot serve as parity oracles. No retained egui/eframe/Tauri runtime or forwarding shim in the completed migrated viewer.
- Demonstration: actual same-study before/after workflows, verified voxels/physical coordinates and real host captures in the user manual; record JavaScript retained versus Rust/WASM replacement and matched memory evidence.
- Historical evidence: [increment records](docs/backlog/evidence.md#metis-migration-001).

<a id="METIS-DISTRIBUTION-003"></a>
## METIS-DISTRIBUTION-003 — macOS and Linux installers [arch] [minor]
- Status: todo; priority: feature; owner: Metis tooling; last-update: 2026-09-21; dependencies: METIS-DISTRIBUTION-001; risk: platform ownership and lifecycle
- milestone: M-system.
- Scope: target-specific executable/bundle and installation formats using the same validated inventory; each target requires its native host for installation evidence.
- Acceptance: build/install/run/uninstall on macOS and Linux preserves user files and application behavior; actual host evidence and platform manual instructions. [ADR 0005](docs/adr/0005-application-distribution.md), [V10](docs/VERIFICATION.md#V10).
- Historical evidence: [increment records](docs/backlog/evidence.md#metis-distribution-003).
- [patch] Replay [Linux installation and desktop launch](docs/manual/distribution.md#linux-ustar-archive) for [#648](https://github.com/ryancinsight/metis/issues/648) and [#652](https://github.com/ryancinsight/metis/issues/652) on Ubuntu. Keep interactive X11 and Wayland validation separate.

<a id="METIS-DISTRIBUTION-004"></a>
## METIS-DISTRIBUTION-004 — Signed update and recovery [arch] [minor]
- Status: todo; priority: feature; owner: Metis tooling; dependencies: METIS-DISTRIBUTION-001; risk: publisher authentication/data loss
- milestone: M-system.
- Scope: signed package verification, authenticated update/rollback and format evolution; no silent MSI overwrite or downgrade. Production signing identity/publication needs separate authority.
- Acceptance: corrupt/expired/signature-invalid updates reject, interruption recovers installed state and preserves user files; real local update/recovery workflow and manual. [ADR 0005](docs/adr/0005-application-distribution.md), [V10](docs/VERIFICATION.md#V10).

<a id="METIS-MOBILE-001"></a>
## METIS-MOBILE-001 — Mobile host and capability matrix [arch] [minor]
- Status: todo; priority: feature; owner: Metis mobile host; dependencies: METIS-COMMANDS-001, METIS-INPUT-001, METIS-AUTHORITY-001; risk: mobile lifecycle/permissions
- milestone: M-platform.
- Scope: Android/iOS WebView host, touch/keyboard/rotation/suspend/resume, platform plugin boundary; enumerate geolocation, biometric, barcode, NFC and haptics requirements from the Tauri inventory.
- Acceptance: real device/emulator journeys and permission prompts, restore/cancel across suspension; pin required Android/iOS capability pairs from Tauri's inventory and implement/test each. Restriction closes only comparator-unsupported/out-of-scope pairs; unmet admitted pairs remain open.
- Demonstration: [V11](docs/VERIFICATION.md#V11), actual phone/tablet screenshots and target-specific manual instructions; app-store release remains separately authorized.
- Local increment (2026-10-11) [minor]: one iOS/iPadOS scene-based WebKit host packages the browser assets. iOS device/simulator compilation and iPhone 17/iPad Air simulator installation/launch pass. Native input/rotation/suspend, physical provisioning, Android hosting and admitted plugin pairs remain open. Browser input is verified separately and does not stand in for native execution.
- Local verification (2026-10-11) [patch]: native macOS development reload and compiler-error preservation pass with real source edits and exact restoration. A terminated child ends supervision without retaining a process. Bundle budget rejection preserves the previous output; all three final inventories match packaged bytes and deployment minima.

<a id="METIS-PERF-001"></a>
## METIS-PERF-001 — Comparative resource and latency evidence [patch]
- Status: todo; priority: verification; needs: none
- milestone: M-release.
- outcome: add bounded real-browser resource and growth evidence to V12.
- [x] [patch] Measure [builds, copied bytes and clipped area by cause](docs/VERIFICATION.md#synthetic-frame-diagnostics) for [#716](https://github.com/ryancinsight/metis/issues/716) separately from browser resource measurements.
- scope: scripts/browser_drop_lifecycle.py, scripts/resource.py, scripts/browser_drop.py, scripts/tests/test_browser_drop.py, scripts/tests/test_resource.py, docs/manual/browser.md, docs/VERIFICATION.md, docs/manual/images/metis-browser-mri-growth.json
- acceptance: 16 same-page real-study cycles within 300 seconds; exact file and raw-canvas oracles; zero stopped listeners and transfer observers.
- evidence: [manual](docs/manual/browser.md#repeat-the-saved-study-gallery-lifecycle), [provenance](docs/manual/images/metis-browser-mri-growth.json), [V12](docs/VERIFICATION.md#V12).
- WASM: capacity grew from 1,835,008 bytes at first mount to 404,357,120 bytes at first transfer; all 14 post-warmup observations per phase stayed at 404,357,120 bytes.
- heap: Chromium `performance.memory`; 14 samples per phase, mean and approximate 95% half-width plus raw range in the manual.
- uncertainty: `1.96 × sample SD / √n`; garbage collection and serial correlation are not modeled; these samples do not prove leak absence.
- semantic/visual: browser file and raw RGBA oracles passed 16/16; RITK strict screenshot validation passed 9/16, and its later cleanup assertion did not run on seven hash failures; Metis recorded zero cleanup guards; no tolerance changed.
- limits: capacity is not allocator live bytes; served assets are pinned but their build relation to the reported RITK source is unknown; native/process/compositor/GPU usage is unmeasured.
- next: resolve strict screenshot stability; measure allocator-used bytes and longer soak growth; add matched GPUI/Tauri fixtures on controlled hosts.
- basis: 60ac67cbcaa09b1870144920c4024d7a38c08f16
- falsified (2026-09-24, pinned A/B): blending varying-coverage rows (text, shadow edges) in the `u16` opaque lanes gave nothing on shadows and was 3–9% slower on text, because per-pixel f64 coverage-to-alpha conversion dominates and glyph rows skip zero coverage; building the gradient bench with `+fma` was 7% slower, so software `fma` calls are not the diagonal gradient's cost.
- Frame-path increment (2026-09-24): glyph coverage is memoized across repaints with bit-identical frame hashes; the `frame` bench's keystroke repaint fell from 1.01 ms to 0.21 ms (800x600) and from 1.20 ms to 0.28 ms (1600x1200), full theme repaints by 28% and 18%. The result explorer's regrouping and tree rebuild became linear passes (20 × 256 recorded rows across 64 patients: 501 ms to 86 ms, release). Box-shadow masks are then memoized ([ADR 0052](docs/adr/0052-memoized-box-shadow-masks.md)): theme repaints fell a further 43% (800x600) and 41% (1600x1200), keystrokes 21% and 20%, leaving the diagonal gradient as the dominant full-repaint cost. Diagonal gradients then interpolate runs without a stop search and run under Hermes' instruction-set dispatch ([ADR 0053](docs/adr/0053-runtime-isa-dispatch-for-raster-kernels.md)), bit-identical: theme repaints fell a further 15% (800x600) and 16% (1600x1200). Computing each quantity in its own loop over a run's lanes then vectorized the runs: a further 5% and 10%.

<a id="METIS-CONFORMANCE-001"></a>
## METIS-CONFORMANCE-001 — Final capability and target closure [patch]
- Status: todo; priority: verification; owner: Metis integration; last-update: 2026-09-21; risk: structural conformance debt
- milestone: M-release.
- Historical evidence: [increment records](docs/backlog/evidence.md#metis-conformance-001).
- Dependencies: METIS-DESKTOP-001, METIS-MACOS-001, METIS-LINUX-001, METIS-TEXT-001, METIS-A11Y-001, METIS-ASSETS-001, METIS-GRAPHICS-001, METIS-FILES-001, METIS-INTEGRATION-001, METIS-SERVICES-001, METIS-MIGRATION-001, METIS-MOBILE-001, METIS-PERF-001
- Scope: reconcile every ADR 0003 matrix row and required target pair against exact-revision evidence, including late package/mobile/service work and current upstream inventory changes.
- Acceptance: [V01](docs/VERIFICATION.md#V01)–[V12](docs/VERIFICATION.md#V12) run on their required real targets, with semantic/visual/security/resource results and manual demos; required unsupported pairs stay open and block closure. No mocked IPC, compile-only host claim or skipped denial/lifecycle suite.
- Demonstration: same-revision gallery, migration guide, measured comparative report and host troubleshooting; final security claims require matched Tauri denial probes under the declared threat model.
- Historical evidence reconciliation (2026-09-16; superseded by the current 2026-09-22 lock replay): Metis main `88c60a0b6410c0e07700e965bcdbea43b7b20789` remains format-neutral and the RITK consumer lock resolves Moirai browser PAL `95275651722583f52e098c0d30b1a53ec82c1fc7` plus runtime/iterator/parallel/sync `c0b1131178177da699f0692079a1413a2fb033e8`. Hosted RITK run [35133971196](https://github.com/ryancinsight/ritk/actions/runs/35133971196) passes the real 94-file MRI study on Chromium/Firefox; Safari's selected-file read remains an external WebKit authorization failure and the hosted Chromium WebGPU job reports no adapter. The DICOM ownership row makes RITK's scanner/decoder/presentation boundary explicit; real GPU output and recovery remain open consumer evidence.
- Historical replay reconciliation (2026-09-19; superseded by the current lock correction below): the standalone-lock replay used RITK source `9ea19856c63dbe5b956c81560bad044a48705ee1`, with Metis `b432446f5dbc39fb328220f45ba0d0341eb03263`, Moirai `5075d4c70ba4f840d4c5a47b67c5d564405badf5` and standalone Cargo.lock SHA-256 `182203ea9a9d13dbd596753055b96777954d68173228cfe22475cf496d58ac32`. It reads all 94 saved MRI-DIR files and reproduced the committed 1280 × 800 MRI frame; the [RITK provenance record](../ritk/docs/manual/images/dicom-metis-real-mri.json) retains this historical visual oracle. RITK owns DICOM decoding and clinical presentation, while Metis remains the format-neutral host.
- Superseded lock correction (RITK PR #588): its exact lock and replay remain historical evidence; the current lock correction is the RITK PR #604 delivery immediately below. The next conformance slices are OS capability enforcement, native accessibility/IME evidence, matched GPUI/Tauri fixtures, and explicit WebGPU recovery; Safari selected-file authorization remains an external host blocker.
- Current replay delivery (2026-09-22, RITK lock PR #604 merge `5e2b74d0ac7550870c147c43225b36757b9b0663`, evidence PR #605 merge `29c51440ad4d33ab4109dd665683b7ef5bf45198`; replay source `e88a94219fac9f07339393da2cd0e7a19164f93b`): the authoritative standalone consumer replay binds Metis `1b10541c2ef7a849e6ff66a3c778874bdf96de7b`, Moirai `b77239dd10bcaf803394c26255c462bc858c1340` and Cargo.lock SHA-256 `d0d6abd6baf3f7d45943e9d1d3f85a2158b7dae605d3ec23ec07981b8b17a9cd`. The locked native replay reads all 94 DICOM files/49,807,236 bytes, exits 0, rejects the invalid-study probe with exit 1 and preserves the revision-bound 1280 × 800 MRI frame (`85071f20ca11cb4a9b2524db0a53b21695b7e93141831e7e0ab293c42fbcd582`, 411,413 non-black pixels); executable SHA-256 `7f81c6fc3d2e76c7e28d603fbaad3eece1fb67c694b7b97bf4ff6c7dc3325484`. Hosted run [35759891764](https://github.com/ryancinsight/ritk/actions/runs/35759891764) passes Chromium, Chromium-window, MIP, responsive Chromium and Firefox lanes; WebKit bounded-read and Chromium WebGPU adapter failures remain explicit host residuals in the [RITK cross-engine provenance](https://github.com/ryancinsight/ritk/blob/main/docs/manual/images/dicom-metis-real-browser-mri-cross-engine.json).

<a id="METIS-WORKBENCH-DESIGN-001"></a>
## METIS-WORKBENCH-DESIGN-001 — Refine browser visual hierarchy
- Status: todo; priority: verification; last-update: 2026-09-23.
- milestone: M-content.
- Outcome: distinguish primary actions, diagnostics and content through typography, palette and spacing.
- Scope: browser CSS, responsive capture evidence and browser manual; native renderer and IME work excluded.
- Acceptance: inspected desktop/mobile and theme states; no horizontal overflow; 44px option targets; browser asset and capture gates pass.
- Historical evidence: [increment records](docs/backlog/evidence.md#metis-workbench-design-001).
- basis: 7ddca83.
- Increment (2026-09-24): color tokens are declared once through `light-dark()` and themes choose only the color scheme; the status line leads with a state indicator, diagnostics read as a monospace log, cards are elevated on a darker page, section headings carry an accent rule, the primary action is taller and the command menu shows each item's shortcut from `aria-keyshortcuts`. The layout manifest and 360/800/1440 captures were re-recorded in Chromium 141 through Playwright 1.56.1 with classic scrollbars; 44px option targets hold and no viewport overflows. Firefox/WebKit captures and scale-2 evidence remain open.

<a id="METIS-MEM-WEB-001"></a>
## METIS-MEM-WEB-001 — Write only changed browser DOM state and reuse transfer buffers [patch]
- Status: todo; priority: tightening; needs: none
- milestone: M-content.
- Outcome: a keystroke mutates only the changed nodes and file drop and canvas polling allocate per batch, not per item.
- Scope: `crates/metis-web/src/view.rs`, `browser/listeners.rs`, `browser/file_drop.rs`, `canvas/events/queue.rs`.
- Acceptance: Each input event issues 147 DOM writes and 49 lookups (view.rs:14-321, :464-476); file drop allocates and zero-fills a chunk per file (file_drop.rs:387-411: 94 chunks for the 49.8 MB study); each canvas poll boxes its events (queue.rs:41-42). Oracle: a MutationObserver run through `scripts/browser_input_latency.py` sees at most four records per keystroke; allocations over `read_batch` equal files + 1.
- basis: 7b50219

<a id="METIS-I18N-001"></a>
## METIS-I18N-001 — Localize UI strings through a message catalog [minor]
- Status: todo; priority: feature; needs: METIS-TEXT-001
- milestone: M-input.
- Outcome: user-visible strings render in the selected locale instead of the source language they were written in.
- Scope: message catalog + locale selection only; text shaping, bidi, and IME stay in METIS-TEXT-001. The catalog core is delivered (metis#444: `Locale`, `Catalog`, `Resolved`, `catalog!`, `format_message`, 12 tests). What remains is routing display text through it — and measurement shows the first-party Rust surface is almost entirely NOT display text: `metis-app`/`metis-frontend` literals are semantic ids (`label-patient`), ARIA roles (`menuitem`), error/log strings, and test fixtures, none of which may move (localizing an id breaks its references; logs stay source-language for diagnosability). Genuine display text originates from consumers (the RITK viewer strings), window/menu configuration supplied by callers, and HTML/JS assets — a multi-language, multi-repo surface, not a Rust-literal migration.
- Acceptance: a consumer-visible string resolves through the catalog (no literal survives at the migrated call sites); switching locale re-renders without restart; missing key fails closed to the source string with a logged miss (never blank, never panic); locale-specific number/date formatting follows the selected locale where the UI presents quantities.
- basis: 98899f3
- mechanism analysis (2026-09-30, measured): binary size does not discriminate (10 locales compile-timed cost 275 KiB against a multi-MB binary; a 28 KiB runtime parse is microseconds). Both safety and workflow favor a compile-time macro table: keys type-check (a misspelled key is a compile error, eliminating missing-translation runtime bugs as a class), lookup is zero-cost with zero startup, and no locale file crosses the trust boundary. Runtime bundles win only if locales must ship independently of releases, which the release train gates.
- API sketch (delivered as code in metis#444, not just directive): `Locale` as validated BCP-47 newtype; `Catalog<L: LocaleSpec>` mapping `&'static str` keys to `&'static str` values; `resolve(key)` returning the source string plus a logged miss when absent; message patterns as `MessageFormat` with named (never positional) slots. No `dyn`, no heap at lookup, no I/O on the render path.
- next: migrate the first consumer display-text call sites (RITK viewer strings via the shared-text surface, then asset strings) — NOT the first-party Rust literals surveyed, which are ids, roles, errors, and fixtures that must stay put. Coordinate with RITK-SNAP-METIS-SHARED-TEXT-001, which moves the same text to `Arc<str>`: the catalog resolves borrowed text and the call site wraps in `Arc`, so the two changes compose without conflict.

<a id="METIS-LIST-002"></a>
## METIS-LIST-002 — Scroll and project the virtualized window in both hosts [minor]
- Status: todo; priority: feature; needs: none
- milestone: M-input.
- Outcome: a user scrolls a long list with the wheel and keyboard, and each host builds only the rows the window shows.
- Scope: connect the [extent index](crates/metis-ui-lang/src/layout/virtual_list.rs) to a shared keyed window, DOM spacers and software paint. The overflow declaration needs its admitted-style decision in [ADR 0013](docs/adr/0013-strict-style-contract.md) first.
- Acceptance: at each offset the built rows and spacers equal the fresh-list oracle; one wheel step moves the window by the scrolled extent; a 10,000-row capture is inspected before it enters the manual.
- basis: ce47b2b2ebc11c09b0d6f67d7c2e60487fe71cc6
- [patch] [#696](https://github.com/ryancinsight/metis/issues/696) bounds overscan before addition and excludes trailing empty rows from the visible interval. Keep the [prefix comparisons](crates/metis-ui-lang/tests/presentation/virtual_list.rs) in both profiles.
- [minor] Decide whether to admit `overflow`, then verify the [20,000-row jump](docs/adr/0003-framework-conformance/rune.md#what-the-hosts-still-need), focus and scroll anchors after prepend and resize. Measure key scans separately from row builds.

<a id="METIS-LIST-003"></a>
## METIS-LIST-003 — Measure the changed-row rebuild before adding per-row updates [tightening]
- Status: blocked; priority: tightening; needs: none; note: measurement closed the item
- milestone: M-input.
- Outcome: the `VirtualList` rebuild after a change is replaced by per-row Fenwick updates only if it measurably costs more than a frame.
- Scope: `metis-ui-lang` layout `virtual_list` and its future host projections under METIS-LIST-002. Measure before changing production code.
- Acceptance: a controlled local benchmark (median with confidence interval, pinned 10⁵-row model, one change per query) records the rebuild cost; per-row updates land only when that cost exceeds the frame budget, and match the rebuild oracle.
- basis: ce47b2b2ebc11c09b0d6f67d7c2e60487fe71cc6
- Measured (2026-10-23): `crates/metis-ui-lang/benches/virtual_list.rs` measures the pinned 10^5-row model of four repeating extents with criterion's 100 samples and 95% intervals — construction `VirtualList::variable` 113.21 µs (111.20–115.29), one changed row `set_extent` 5.96 ns (5.797–6.124), one window query 101.39 ns (98.06–104.66). A changed row is already a Fenwick update (`ExtentTree::set` walks O(log n) sums and `VirtualList::set_extent` delegates to it), so the rebuild this item anticipated does not exist: 5.96 ns is about 2.8 million times under a 16.67 ms frame, and even a full 10^5-row reconstruction is 0.7% of a frame. Per-row updates are therefore not warranted and none were added, which is this item's own acceptance condition. `VirtualList` has no production consumer yet — `METIS-LIST-002` wires it into a host — so these are a floor for that work, not a profile of a shipped path.
- next: none; the measurement closed the item. Re-run the harness when `METIS-LIST-002` lands, where the cost that matters is the row projection, not the extent index.

<a id="METIS-ANIMATION-001"></a>
## METIS-ANIMATION-001 — Admit bounded transitions on presented properties [feature]
- Status: blocked; priority: feature; needs: none; ADR: [0060](docs/adr/0060-bounded-property-transitions.md); note: delivered
- milestone: M-input.
- Outcome: a state change interpolates one admitted style property over a bounded duration on the software host, an idle surface schedules no frame, and the DOM host animates the same declaration through its own stylesheet.
- Scope: `crates/metis-ui-lang/src/style.rs` declaration admission, the command owner index in `layout`, a paint-boundary sampler in `metis-frontend`, the `next_tick` seam in `metis-platform`'s native host and the reduced-motion preference. Interruption and teardown semantics are part of the decision, not implementation detail.
- Acceptance: per [ADR 0060](docs/adr/0060-bounded-property-transitions.md) — both endpoints are exact, sampling is deterministic, a transition damages only its element, a tick allocates nothing, an idle surface schedules no tick, reduced motion applies the target in one frame, an interruption starts from the sampled value, and a capture records a multi-step transition. The DOM host's browser curve is not a pixel oracle; only the endpoints and the declared curve are.
- Rationale (2026-10-22): [Freya](docs/adr/0003-framework-conformance/freya.md) ships `freya-animation` as a first-class crate; `metis-ui-lang` declares no transition, animation or easing property at `13542f6`.
- Delivered (2026-10-22): `metis_ui_lang::transition` carries the vocabulary and the pure sampler — `Transition::{new, sample}`, `Easing::{control_points, progress}` with a 32-step bisection on the CSS cubic-bezier control points and exact endpoints — and `ComputedStyle::parse` admits `transition: <property> <duration> <easing>` with `color` and `border-color` as the admitted properties. Eight sampler tests and three grammar tests pass; `cargo clippy -p metis-ui-lang --all-targets -- -D warnings` is clean at the delivered revision.
- Delivered (2026-10-22, overlay): `DisplayList` carries a sparse owner index — `command_owner`, `elements`, `element_id`, `element_transition`, `element_index`, `element_color`, `recolor` — populated only for elements whose style declares a transition and shared as an `Arc` between a layout and the frames copied from it, so an unchanged render requests exactly one vector whether or not the document animates (`render_allocations` passes for the authored form, which now declares one). `Transitions` in `metis-frontend` samples at the paint boundary, re-resolves each run from its authored id across a relayout, retargets an interruption from the sampled value, and damages only the recolor extent; `FrontendApp::{painted_display, set_now, set_motion_preference, next_tick, advance_transitions}` expose it, and a palette change settles in one frame instead of interpolating. `NativeApplication::next_tick` (default `None`) shortens the host wait to `min(wait, tick)` and `MotionPreference` gates the cadence. The authored `status-badge` declares `transition: color 150ms ease-out`, so a session change animates on the software host. `cargo test -p metis-ui-lang -p metis-frontend -p metis-platform -p metis-app` passes (154 + 68 + 164 + 56 unit, 13 integration, 29 doctests) and `cargo clippy --all-targets -- -D warnings` is clean.
- Delivered (2026-10-23, capture): `capture_transition` steps the host clock through the declared 150 ms and writes the frame painted at 75 ms as `output/form-transition.png`; `scripts/visual.py` compares it pixel for pixel against `docs/manual/images/form-transition.png` as the `form-transition` asset, beside `image-placement`. The oracle is executable rather than a golden alone — both endpoints exact, every interior sample inside them and equal to neither, and no channel reversing or overshooting — with the samples in `output/form-transition-steps.json` (`0 → #9ae6b4`, `50 → #cbcdb3`, `75 → #dec2b3`, `100 → #eebab2`, `150 → #feb2b2`). The gate reports `status: passed` for ten captures, three probes and both assets. The figure is referenced from [Animated status color](docs/manual/applications.md#animated-status-color) and the authoring contract from [Animate a property](docs/manual/presentation.md#animate-a-property).
- next: none — every acceptance criterion above is met. `METIS-PERF-IDLE-001` is still absent from this board; its delivered record lives in `docs/VERIFICATION.md`, and restoring or re-closing it is a separate board reconciliation.

<a id="METIS-DOCS-ADR-001"></a>
## METIS-DOCS-ADR-001 — Compact the ADRs over their 150-line budget [patch]
- Status: todo; priority: verification; needs: none
- milestone: M-board.
- Outcome: each ADR records one decision in about 150 lines; the comparator matrices of ADR 0003 move to a gap register, with the Freya row from ADR 0055 added there.
- Scope: `docs/adr/0003-framework-conformance.md` (361 lines) and its `history.md` (455), `0014` (235), `0012` (222), `0002` (204), `0005` (194), `0015` (192), and `0059-windows-rust-pages/design.md` (346), measured at basis. ADRs 0046, 0029 and 0021 are compacted.
- Acceptance: every ADR is at most 150 lines; each decision, rejected alternative and evidence survives; the index keeps exact statuses; a line census reports zero over-budget ADRs.
- basis: 1ec2b8633e37577d37254aaf42da252771fce33f
- next: compact ADR 0003's `history.md` first, since its dated revision paragraphs repeat git and PR history.

<a id="METIS-BOARD-001"></a>
## METIS-BOARD-001 — Closed priority set and item-block budget [patch]
- Status: todo; priority: verification; needs: none
- milestone: M-board.
- Outcome: every open item uses the closed set (correctness, architecture, verification, tightening, feature), and no item block exceeds 15 lines.
- Scope: `backlog.md`. Once the first slice merges no `P0`-`P3` code remains. Three blocks still exceed 15 lines, measured from the heading line to the next `##` heading line (a following item's anchor line and the blank line before it count): METIS-PYPI-FIRST-RELEASE-001 91, METIS-CURRENT-PROVIDERS-001 47, METIS-PERF-001 18. Fifteen status lines name prerequisites under `dependencies:` instead of `needs:`.
- Acceptance: a board lint reports zero off-set priorities and zero blocks over 15 lines; the board stays under 1,000 lines. No committed instrument measures inline blocks: `atlas-artifact-budget.py` counts per-item files under `backlog/` only.
- basis: 9ba5695ec2d04a76b4d7258b8748cb0e78905185
- next: verify METIS-PYPI-FIRST-RELEASE-001 and METIS-CURRENT-PROVIDERS-001 against provider and registry state, then compact both; move METIS-PERF-001's falsified blending record to an ADR 0053 alternative before deleting it. The compacted INPUT, A11Y, ASSETS, FILES, MIGRATION and DESKTOP items keep their open lists unverified and lack outcome/`next:`/`basis:`; give each its DoR fields; convert the fifteen `dependencies:` fields to `needs:`, moving non-item prerequisites into Scope.

<a id="METIS-RESIDUAL-001"></a>
## METIS-RESIDUAL-001 — Give each residual that ADR 0003 cites a live owner [patch]
- Status: todo; priority: verification; needs: none
- milestone: M-board.
- Outcome: each open residual stated by ADR 0003 has a board item or a gap-register risk with a re-open trigger.
- Scope: `docs/adr/0003-framework-conformance.md` cites 19 item IDs with no board entry. Each has `Item:` commits on `origin/main`: METIS-BROWSER-001 96, METIS-FRAGMENT-001 37, METIS-COMMANDS-001 21, METIS-ASYNC-001 11, METIS-QUALITY-001 10, METIS-AUTHORITY-001 8, METIS-LAYOUT-001 8, and 12 more with 1–9 commits each. Also `gap_audit.md`.
- Acceptance: a scan finds no ADR reference to an ID without a board item, unless the sentence cites a gap-register risk and its re-open trigger.
- basis: ce47b2b2ebc11c09b0d6f67d7c2e60487fe71cc6
- next: list each residual sentence per ID, assign it, and delete the closed ones.

<a id="METIS-DISPLAY-ASPECT-001"></a>
## METIS-DISPLAY-ASPECT-001 — Reject malformed frames before upload in the browser
- Status: todo; priority: verification
- milestone: M-system
- target: 0.5.2
- outcome: `CanvasSurface::present` admits representable spacing and rejects malformed extent or physical aspect before canvas upload.
- acceptance: `<engine>-canvas-input.json` records three accepted frames with exact 2D readback and two `InvalidInput` rejections with the last accepted backing extent and all RGBA bytes intact. Existing screenshot, drag, input capture and teardown checks still execute.
- scope: `crates/metis-web/src/canvas/`, `crates/metis-web/examples/canvas_input/`, `scripts/browser_canvas_input.py`, `scripts/browser_canvas_aspect.py` and the unit suite.
- verification: dispatch `.github/workflows/ci.yml` on the delivery revision and retain the Chromium and Firefox raster traces. The WebKit result is owned by METIS-CANVAS-SAFARI-001.
- evidence: equal spacing cancels exactly and the division agrees bit for bit with the integer oracle on rectangle boundaries. The additive raster fixture exercises the shared extent, spacing and storage validation before renderer dispatch. The WebGPU provider has its own recovery evidence.
- next: attach both hosted readback traces at the delivering revision before closing this item.
- basis: 90a0b593e8122adabd2c98f033fe513ffd6d04f1
- driver: [RITK sample-aspect fitting](../ritk/backlog/RITK-SNAP-IMAGE-FIT-001.md). RITK owns DICOM spacing admission.

<a id="METIS-CANVAS-SAFARI-001"></a>
## METIS-CANVAS-SAFARI-001 — Diagnose Safari raster presentation
- outcome: Safari presents the known raster and passes the unchanged input trace.
- acceptance: Visible plain HTML/control and all canvas pixels, trusted drag, capture and held-drop values pass; preserve current failures and every existing Safari job.
- scope: scripts/browser_canvas_input.py; .github/workflows/ci.yml; browser/PAL canvas ownership
- next: Distinguish failed raster presentation from element capture using source/control readback and viewport evidence; finish Safari automation.
- basis: daf5638e563e920cdf51eadcff8367e8622a82ab
- needs: none
- Status: todo; priority: correctness; milestone: M-release

<a id="METIS-BROWSER-FRAME-DOCS-001"></a>
## METIS-BROWSER-FRAME-DOCS-001 — Date the screenshot-evidence record and the changelog constraint [patch]
- Status: todo; priority: verification; needs: PR #591 landed
- milestone: M-content.
- Outcome: no reader of `docs/VERIFICATION.md` or `CHANGELOG.md` takes the browser screenshot runner to leave the image uninterpreted or to accept any `--output`.
- Scope: `docs/VERIFICATION.md` (section "Browser canvas screenshot evidence — 2026-09-16", line 2184 "The runner does not interpret the image") and the `[patch]` Fixed line of `CHANGELOG.md` for the frame comparison, which omits that screenshot mode refuses an `--output` outside `output/browser`; both follow [ADR 0037](docs/adr/0037-browser-canvas-capture.md) as revised by PR #591.
- Acceptance: `git grep -n 0037 -- docs/VERIFICATION.md` has a hit inside that dated section and `git grep -n output/browser -- CHANGELOG.md` has a hit; both print nothing at basis.
- basis: d38cfb2058d3423ad29dbc67d3e373127be6eaa8
- next: after PR #591 lands, add one forward reference to ADR 0037's dated revision in that section, leaving its dated text unchanged, and name the `--output` constraint in the changelog line.

<a id="METIS-BROWSER-DECODE-DEADLINE-001"></a>
## METIS-BROWSER-DECODE-DEADLINE-001 — One decode deadline for browser screenshot reads [tightening]
- Status: todo; priority: tightening; needs: PR #591 landed
- milestone: M-content.
- Outcome: the 10 s deadline of `READ_SCREENSHOT_PIXELS` has one definition, `SCREENSHOT_DECODE_DEADLINE_MS` (added to `scripts/browser_canvas_capture.py` by PR #591), instead of the literal at `browser_canvas_input.py:175` and `WAIT_MILLISECONDS` at `browser_gpu_recovery.py:159`; the GPU runner's loader and status waits keep their own constant.
- Scope: `scripts/browser_canvas_capture.py`, `scripts/browser_canvas_input.py`, `scripts/browser_gpu_recovery.py` and their `scripts/tests/test_browser_*.py` suites.
- Acceptance: every line of `git grep -n -E 'READ_SCREENSHOT_PIXELS, \[' -- scripts` names `SCREENSHOT_DECODE_DEADLINE_MS` (at basis the constant does not exist); `python -m pytest scripts/tests/test_browser_canvas_input.py scripts/tests/test_browser_gpu_recovery.py scripts/tests/test_browser_drop.py -q` passes.
- basis: d38cfb2058d3423ad29dbc67d3e373127be6eaa8
- next: after PR #591 lands, import the constant at both call sites and delete the literal; keep the `WAIT_MILLISECONDS` value for the waits that are not decode reads.

<a id="METIS-BROWSER-FRAME-UNIFORM-001"></a>
## METIS-BROWSER-FRAME-UNIFORM-001 — Refuse a uniform non-black RGBA baseline frame [patch]
- Status: todo; priority: verification; needs: PR #591 landed
- milestone: M-content.
- Outcome: the rejection comparison of `scripts/browser_drop.py` cannot pass on a uniform RGBA frame; a baseline of one non-black colour is refused like a black one.
- Scope: `scripts/browser_drop.py` (`CANVAS_PIXELS`, `_sample_canvas_pixels`, the RGBA baseline check) and `scripts/tests/test_browser_drop.py`. At PR #591's head the in-browser script counts only non-black pixels, so a uniform non-black frame passes, and the branch without a canvas trace takes the oracle hash with no content check. Open, a design choice without an oracle yet: screenshot mode decides uniformity from all `width * height * 4` values copied through WebDriver as JSON (canvas bound 4096 x 4096), while `browser_canvas_input.py:174-180` compares the full buffer from the same read.
- Acceptance: `python -m pytest scripts/tests/test_browser_drop.py -q -k rgba_uniform_non_black_baseline` runs `test_rgba_uniform_non_black_baseline_is_refused` and passes; at basis it selects no test (exit 5).
- basis: d38cfb2058d3423ad29dbc67d3e373127be6eaa8
- next: after PR #591 lands, extend `CANVAS_PIXELS` to report whether every pixel equals the first and refuse on it; PR #591's commits carry no `Item:` trailer, so commits from here cite this id.

# Open capability and evidence risks

## Platform maintenance 0.5.1 [patch]

The [0.5.0 source](https://github.com/ryancinsight/metis/commit/0be8cb1b2d83d566c7a279ac5cf31b7e910c1a76)
builds with locked Eunomia 0.12.1. A clean application using only
platform 0.5.0 selected 0.12.3 and failed E0433 at both `Color` derives.
The platform owns the feature because it derives the traits. The public
type, provider minor line and byte layout stay unchanged.

A first archive using core 0.5.0 rendered both weights, but the resulting
lock selected Moirai crypto 0.12.1 and failed the existing dependency audit
on RUSTSEC-2026-0620. The source and fuzz locks now use
[Moirai aa24a8a](https://github.com/ryancinsight/Moirai/commit/aa24a8a75fa3fa2bab18e90f6905a5df4da7d5b9).
[Moirai #971](https://github.com/ryancinsight/Moirai/pull/971) retains the
published provider family with Dalek 3 and a curve dependency floor of
5.1. The earlier 2bb509c experiment below checks package order only.
The development branch has separate [archive requirements](https://github.com/ryancinsight/metis/issues/748).

- [x] [patch] Check both locks against the reviewed 0.12.2 revision and
  match all five new registry entries by version and checksum.
- [x] [patch] Check geometry on the published source. The inner clear
  incorrectly paints (2, 0). The [regression](crates/metis-platform/tests/nested_clip.rs)
  verifies every pixel and parent restoration in 18 cases.
- [x] [patch] In a temporary registry, add the verified archive of the
  provider at 2bb509c followed by core and platform from 254d6ef. Two
  fresh consumers pass in debug and release, with platform alone and
  with published frontend and UI language 0.5.0. Both pass the advisory
  check. This proves package ordering locally.
- [x] [patch] Bound the cold Windows build separately from test execution
  ([#752](https://github.com/ryancinsight/metis/issues/752)). At
  [225d697](https://github.com/ryancinsight/metis/actions/runs/51341903103/job/158615054630)
  the shared host target was already active. Release test compilation
  and execution took 279 seconds and passed. The 20-minute job stopped
  during benchmark smoke. Even the [faster run](https://github.com/ryancinsight/metis/actions/runs/51341434408/job/158620658824)
  stopped after doctests. Use the main branch limits of 30 minutes for
  the job, 720 seconds for compilation and 300 seconds for execution.
  Keep the 60-second per-test limit and all downstream stages.
- [x] [patch] Verify each published archive before releasing its dependent.
- [x] [patch] Run the [standalone text consumer](crates/metis-platform/examples/text.rs)
  with only `metis-platform = "=0.5.1"` and check the combined UI consumer separately.

### Registry receipts on 2026-12-23

GitHub Actions published these packages in order. Each archive matched
its crates.io index checksum and carried the reviewed Git revision.

| CI upload | SHA-256 |
| --- | --- |
| [moirai-crypto 0.12.2](https://github.com/ryancinsight/Moirai/actions/runs/51372935313/job/158723849701) | `0484c5c6c5d1326ec717c59f7859ccc70c278bcc9364850b77045a5a8a4f503a` |
| [metis-core 0.5.1](https://github.com/ryancinsight/metis/actions/runs/51376087176/job/158737967959) | `48378c38aaf0bc169d1e1d3b794cbf1b400d1ba69c146682b85580704b11cc09` |
| [metis-platform 0.5.1](https://github.com/ryancinsight/metis/actions/runs/51378517510/job/158744167597) | `641ba925ab061562fd200110520f0783cd15253a1528cc209ba3d6ec7c221648` |

Both Métis tags point to [daefbcf](https://github.com/ryancinsight/metis/commit/daefbcf8969cb5f349455eff8eba5e0ca2a86a14).
The [core](https://github.com/ryancinsight/metis/actions/runs/51373683880)
and [platform](https://github.com/ryancinsight/metis/actions/runs/51377712753)
comparisons against the 0.5.0 archives each passed 229 checks and skipped 31.
The [first core attempt](https://github.com/ryancinsight/metis/actions/runs/51376087176/job/158734659739)
stopped before upload. After [per-crate registration](docs/manual/distribution.md#configure-trusted-publishers-without-keys)
the failed job succeeded on retry. No release tag moved.

All 50 original files in core and 94 in platform matched Git byte for byte,
including the two fonts and their license. Cargo also supplied a normalized
manifest, lock and VCS metadata for each crate. Running the downloaded
archives with Rust 1.97.0 on Apple Silicon passed 73 core and 160 platform
tests with no skips, plus 8 and 12 doctests respectively.

Three new projects outside the workspace resolved only crates.io packages
without overrides. Each matched the applicable archive checksums, ran in
debug and release and passed `cargo deny --locked check advisories`.

- Core alone resolved 14 dependencies. Frame bytes matched the known CRC
  of `123456789` and empty input. Invalid magic was rejected.
- Platform alone resolved 235 dependencies. For each weight the clipped
  output matched the full image within the clip and transparent pixels
  everywhere else. The two 128 × 48 images differed.
- Platform with core, frontend 0.5.0 and UI language 0.5.0 resolved 253
  dependencies. The same drawing checks passed alongside layout of a
  label and the clinical form and rejection of a mismatched closing tag.

Both platform graphs enabled Eunomia 0.12.3 derives and used Mnemosyne
backend 0.6.2 with memory-core 0.3.1 and 0.4.0. The default client also
passed compile checks for Windows x64 MSVC, Linux x64 and wasm32, plus
Windows with `clipboard`. These cross-target checks did not execute the
client. The [Windows workspace run](https://github.com/ryancinsight/metis/actions/runs/51371976673/job/158718987444)
passed 897 tests with three skipped in each profile. The optional `desktop`
feature belongs to the [development line](https://github.com/ryancinsight/metis/issues/748#issuecomment-7999907801).

## Hosted publishing gates — 2026-10-29 [patch]

The [reviewed publishing candidate](https://github.com/ryancinsight/metis/commit/f08ccabd432296cce01a218643b7af3ff4390372) passes both normal delivery hooks, the complete
upload-free Python matrix and the real fuzz campaign. All 19 distributions
match the source receipt and strict package checks. The Windows cold run passes
839 debug tests, 123 minimal transport tests, 25 binding tests and 839 release
tests before its aggregate 20-minute allowance cancels benchmark compilation.
No command deadline fails. Setup, distinct compile profiles and installer
validation dominate elapsed time; a warm cache is unavailable. Packaging
selects the compiler host target explicitly while verification/Maturin used
the implicit host, creating separate artifact trees. A real dependency-free
Cargo build reproduces duplicate compilation. Align the Windows gate with the
explicit host, including native executable paths; the second packaging build
then reports the same executable as fresh. Keep the full serial gate,
features/profiles and existing job, command and 60-second nextest limits.
The [reviewed cache repair](https://github.com/ryancinsight/metis/commit/a4eaef918e7ad21f5dbaf7085c1c26d728b95e83)
passes all 29 Windows stages in 18m37s with no warm cache and the unchanged
20-minute cap. Packaging compilation falls from 152s to 19s. Its real fuzz,
native transport, Apple, Chromium and WebKit checks pass.

Firefox's initial authenticated fragment fails again on an unchanged focused
repeat, after its lifecycle trace passes. The browser reports its existing
HTTP deadline expiry; the 60-second driver bound is unchanged. Retain the
actual HTTP service/static-server logs with the trace instead of losing them
from the runner temporary directory. The renewed failure occurs during negative
probes after an initial fragment succeeds; a truncated peer precedes a fatal
transport error. Its underlying I/O phase/kind were missing.

The actual accepted-idle-peer regression fails after 5.012s on the serial loop
while keeping the production 30-second server and five-second client deadlines.
Bounded peer I/O with one authenticated state owner passes that oracle in 9ms.
All 21 HTTP tests and all 48 backend tests pass, including single-slot pool
backpressure, exact replayed grants and finite cancellation cleanup. No request
or test deadline changes. Diagnostics retain phase/kind without peer content.
Firefox causality still needs real hosted verification on the final reviewed
revision. Preserve protected owner work and all remaining release holds.

## Current provider reconciliation — 2026-10-28 [patch]

The isolated #505 supplement retains main #508's current manifest and root/fuzz
locks, all protected Rust source and native promotion planning. The old ZIP
cohort is superseded; a fresh unchanged complete supply-chain check passes at
the identical manifest/lock source. Preserve the owner's statistics-import and
fragment-failure diagnostics. Renumber its collided provider ADR to 0062.
Final exact-head/native/hosted/package/API review remains required, and no
upload or native promotion hold is removed. The following owner evidence is
historical at [held owner checkpoint](https://github.com/ryancinsight/metis/commit/0a9544957a1b748c32c89fe798e1e579637bbb9a) and does not qualify this merged supplement.

## Registry prerequisite renewed — 2026-10-19 (historical)

Consus raster0.3.0 is published from beae4ce7 with the original handoff archive
checksum, verified against the downloaded registry archive. All11 publishable
Metis names remain absent. PR505 preserves the landed PR507 board recheck;
normalized workspace packages, affected consumers and fresh final-head gates
must pass before any Metis merge or initial upload. Existing Cargo login may
be used without credential inspection or configuration. Pages is disabled;
no app/service deployment or setting change is authorized by this repair.

The fresh Windows gate rejects ZIP2.4.2 through the private Git Gaia0.6.0
dev dependency (RustSec2026-0367/8/9). Current Git Gaia0.6.9 at ea7411df
requires Git Moirai0.10; Metis/Consus0.3 require0.9.3. Targeted update and
normal manifest-driven online resolution both fail. This coordinated provider
migration is the remaining blocker, independent of the resolved raster upload.

Candidate [rejected registry candidate](https://github.com/ryancinsight/metis/commit/ebc1310400eab11ab4fc238c5a4a234e97805215) uses source-equivalent registry Gaia0.6.9 and ZIP9.0.5.
It passes the fresh advisory audit, strict all-target Clippy,698 native tests
(zero skips; two transient leak labels do not recur in focused reruns), and
424 Python tests. Its unchanged mesh example preserves exact BMP bytes,
decompressed PNG scanlines and raster statistics. Nevertheless, Windows jobs
117881269863/117881344606 reject registry Gaia under the committed direct-source
policy, which includes dev dependencies. Withdraw that candidate and restore
the original Git graph. These diagnostic passes do not establish acceptance.
No source-policy exception, advisory ignore, baseline, feature, oracle or time
budget is changed. No merge or Metis publication occurs while this hold remains.

## Provider checkpoint — 2026-10-15 (historical)

Consus0.3 is merged at beae4ce7. Its executed published-baseline consumer
requires a pre-1.0 minor release for the Moirai0.7 to0.9 public async identity;
the earlier0.2.1 claim is withdrawn and its publisher is cancelled before
publishing steps execute. Both earlier raster upload commands are obsolete.
The new0.3 source/archive handoff keeps first-upload authentication separate.

This owned Metis0.5 preparation resolves root/fuzz locks against Consusbeae4ce7,
Apollo0eab90e3 (core0.17 unchanged from published730f6262), Eunomia15fbb94c,
Hermesac60146a, Moirai44a962f0, memory481c7452, Gaia c0db650e and Leto8b4ab407.
The actual full graph passes698 native tests (zero skips),42 doctests, strict
all-feature/all-target Clippy, strict docs and formatting. Root registry tuples
are preserved; fuzz updates only the Moirai-required rustls0.23.45 to0.23.46.
All fuzz harnesses check, with the existing protected nightly output-reader
deprecation warning left untouched. No production Rust, feature, gate or
native budget changes occur; protected503/504 source remains separate.

## Full verification repairs [patch] — 2026-10-15

Run38794411669 at [earlier Consus boundary](https://github.com/ryancinsight/metis/commit/a7c08ac53b959f67e41888c13211b474525fbc4f) passes the real Apple bundle, Chromium, Firefox,
WebKit and cross-engine text jobs. Windows and conformance reject this task's
malformed board status/missing priority. The canonical blocked/P1 metadata
fix passes the existing plan tests and the exact pinned Atlas4cb1fe2
conformance instrument with zero regressions; no baseline is edited.

Local full Python verification also exposes a real import collision when Unix
stdlib `resource` is already loaded. The one numeric-summary implementation
moves unchanged to `measurement_statistics`; the resource CLI and browser
lifecycle call that owner directly, with no wrapper or alias. All424 existing
Python tests pass in14.477s after the repair, including loopback/process and
analytical-value assertions. Its60-second outer bound is unchanged. Files
changed for this import repair are absent from the protected504 changed-file
list; that branch is neither edited nor incorporated.

The next full run38797531486 at6bead6fc passes Windows, Chromium and WebKit.
Firefox's authenticated fragment scenario fails with a60-second asynchronous
script timeout; its old failure artifact omits the application response.
Capture the failing phase and bounded page state before session teardown.
This diagnostic repair preserves the failure and deadline; it does not claim
the Firefox contract passes or change any acceptance check.

The original run's final fuzz campaign and the repaired exact-head full gates
remain to be observed before merge/publication.

## Remaining current-provider acceptance [major]

The current0.5 graph passes the local native/strict/doc gates above, including
actual Consus0.3. External public-API proof and complete Windows/browser,
release, normalized-package and exact-head hosted gates remain outstanding.
The separate raster first-upload authentication is not granted by dependency
repair authorization. No source, gate, budget, credential or permission
workaround is supplied. The0.2.1 release claim and both earlier raster upload
commands are retired; do not treat historical checkpoints as current readiness.

Earlier unrelated capability evidence below is preserved; its historical
provider versions do not override this current checkpoint.

## METIS-PYPI-FIRST-RELEASE-001 [patch] — pending publisher; upload not attempted

The user confirms the `metis-ui` registration is pending. Required identity is
`ryancinsight/metis`, `python-release.yml`, environment `pypi`; the environment
exists, but the detailed PyPI binding and expiry are not available without an
account login. No duplicate registration or deadline is inferred.

Manual run 35507532874 validates the complete wheel set and skips publishing.
There is no matching `metis-ui-v0.5.0` GitHub release, and public PyPI JSON returns
404. This is an uncompleted first publication, not evidence of an upload failure.
#508 now merges as 406b13cb21cb6183fa29246af959463bd6cb09c4. Its exact final
head 919e37dc00030a9c87b7975c61cdb7c75ca4e5f1 passes lockfile, debt, Windows,
Apple, native QUIC and aggregate checks in run 40627800325. Browser, fuzz and
the release SemVer gate are skipped. The old run 40264713611 lockfile failure
and root-checklist debt are superseded. The continuation starts at current main,
retains its native promotion item byte-for-byte and adds only the PyPI item;
it does not replay the superseded checklist consolidation.

The member workflow now retains archive/source/hash receipts before upload,
compares the full public PyPI file set after publication and tests the exact
installed wheel. Bounded archive/index and caller regressions and Actionlint
pass locally; no current hosted wheel build or live receipt is claimed. Manual
verification still runs the complete build matrix without uploading. #505's
provider/security upload hold, #509/#551 hook/tool ownership, full source and
Atlas acceptance, final exact-head independent review and the unverified account
binding/expiry remain separate gates. Protected Pi work remains untouched.

Independent review of the initial candidate identifies mutable-tag source drift in the new
receipt/test checkouts and the shared sdist producer. The member pins its jobs
to the immutable event SHA and reproduces the sdist there with Maturin 1.14.1;
complete archive contents must match before upload. Source mode/type/link/byte
changes fail; packaging timestamps, ownership and ordering do not affect source
identity. Shared-builder ownership remains intact. Its existing raw-tag versus
PEP 440 prerelease comparison still needs separate upstream qualification.

## Native QUIC integration — 2026-10-13 [minor]

Current integration preserves consumer e8dd4c9 and main 1ef9409, including
PR 502 provider coherence and lossless audit identifiers. All 423 consumer Rust
and TLS-fixture paths retain exact bytes. Nine existing direct provider pins
and both canonical locks resolve the published Moirai provider revision recorded by metis PR #503; unrelated
identities and the intentional 0.8.3 provider lag remain. The full native
workspace passes 703 tests; default/minimal transport verification passes
178/115 tests. Four real mutually authenticated process pairs cover IPv4/IPv6
and default/explicit queues. Dyadic-input analytical results are 0.54375/2.175
and 0.360703125/2.885625; each matches its audited event and all processes finish
with acknowledged/drained teardown. Direct dependency ownership, all 23 verifier
tests and native diagnostics pass.

The fresh compatibility baseline fails resolution because main's unpinned
Moirai ^0.8.3 requirement sees the provider's newer main. Complete private/hidden
Rustdoc metadata generated from unchanged baseline source and its canonical
lock passes all 588 applicable native API checks. This does not prove generic
Send-bound compatibility; the existing pre-1.0 migration remains documented.
Provider Windows optional-module diagnostics are corrected at their source;
installed Windows default/minimal/WebView2 cross-compilation passes. Both
providers are merged to their default branches; the measured controlled-loss
performance limit remains open.

Historical consumer e8dd4c9 consumes the applied-UDP provider's shared PAL queue contract,
accepts independent positive receive/send requests and logs effective native
sizes. Invalid and overflowing inputs fail startup. All 178 default and 115
minimal transport/example tests and strict diagnostics pass locally; 23 verifier
tests and actual dependency-ownership checks pass. Both locks change only the
explicit provider revision, preserving unrelated source identities. Four real
IPv4/IPv6 process pairs retain mutual TLS, exact clinical/audited values and
acknowledged/drained shutdown. Socket queues do not resolve the recorded CUBIC
recovery limit. The provider's hosted Linux/Windows native gates pass; the
following provider change partitions unchanged tests into bounded leaf modules.

Metis 0.5.0 consumes Moirai's native QUIC provider through one generic
asynchronous IPC server. QUIC is required in native builds, including with
default features disabled; no QUIC feature flag exists. Real backend/IPC/core
verification passes 176 default tests; minimal IPC/backend builds pass 113 tests.
CI verifies minimal native sessions. Browser application graphs exclude native
QUIC, and browser library diagnostics deny warnings. The
full native workspace/all-target compilation and warning-denying diagnostics
pass against the published provider Git revision without path patches. Independent sessions of one principal require separate fresh MAC
keys, retaining foreign-token rejection as well as sequence isolation. TLS
server trust does not authenticate a client; the runnable example requires
mutual TLS plus exact client-certificate authorization.

The canonical lock pins published provider review source and preserves unrelated
locked dependencies. The default-built IPv4/IPv6 two-process mutual TLS CLI verifies the exact
computed result, audited event and FIN/drain lifecycle. All 588 applicable
default-API compatibility checks pass under the stronger minor override. These
checks do not prove generic-bound compatibility: the pre-1.0 explicit server
annotation/Send migration remains documented in CHANGELOG.md. Existing Iris/Gaia
provider lag retains Moirai 0.8.3, following Atlas overlay policy; no stack-wide
version migration is claimed.
Both hosted Linux and Windows pass 176 default and 113 minimal transport tests,
with strict diagnostics at published consumer revision ed72092. Current-main reconciliation retains its provider/Consus
contracts and lossless native audit identifiers; 703 native tests and synchronized
main/fuzz locks pass. Concurrent test handshakes use the existing Moirai executor;
canonical metadata passes the unchanged direct-provider gate. Dedicated native
transport jobs validate both hosted platforms. HTTP/3/WebTransport application mapping is
separate; loopback correctness does not establish wide-area performance.

The [full consumer gate](https://github.com/ryancinsight/metis/actions/runs/38460334046)
passes at ed72092, including Windows and the three browser engines. The first
Firefox fragment-startup attempt times out; its unchanged retry passes. Provider
measurement executes all 108 controlled pairs, with 105 exact-byte successes
and three 60-second deadlines in the maximum-frame/16-stream 1% loss case.
Kernel UDP errors remain zero; recovery-policy evaluation remains
open. The canonical consumer pin adopts the published
provider evidence and passive metrics API without changing session behavior.

## Standalone Consus adoption [patch]

Target: Metis 0.4.1, Consus compression/raster 0.2 and the delivered Moirai
WebView 0.2 contract. The Consus provider's consumed source trees match the
previous locked codec sources; dependency features and transitive requirements
remain standalone verification inputs. Both locks now select the normally
merged Moirai 0.8.3 provider from [PR 617](https://github.com/ryancinsight/Moirai/pull/617).
Historical evidence: [PR 499 CI](https://github.com/ryancinsight/metis/actions/runs/38412617056)
passes against its earlier consumer base. [PR 499](https://github.com/ryancinsight/metis/pull/499)
also records standalone workspace Clippy and 686 tests against Consus
`cf30dc29` and Moirai `81656cc6`. Those checks do not validate the combined
native-logo and capture/input module changes. The combined tree also corrects
native audit-ID precision: Rust emits decimal JSON strings while retaining
backend `u64` values; six private protocol tests reproduce two baseline failures
and verify full-range identifiers with actual adult/pediatric calculations.
The 213 authored Windows controller lines remain unchanged.
Implementation is complete; [PR 502](https://github.com/ryancinsight/metis/pull/502) owns protected delivery.
It retains PR 499 commits; the old remote head has a stale fuzz lock that
prevents baseline compilation. The normal gate verifies current main instead.
The intended graph retains every recorded provider except verified Moirai
17a680ff. All 713 Rust tests pass in 6.314 seconds; native, Windows and WASM
Clippy deny warnings. Three real Apple bundles preserve version, exact URL
authority and both lock bytes. Registry identities remain 272 root/209 fuzz.
Closure: branch script/CI checks and the normal protected consumer merge.

## RITK consumer verification boundary [patch]

Risk: Metis's passing suite does not validate RITK's independent dependency graph.
Evidence: the earlier [PR 499 CI](https://github.com/ryancinsight/metis/actions/runs/38412617056)
passes; combined Metis 0.4.1 checks above do not validate its independent graph.
Owner: RITK #827. Recheck: regenerate its standalone lock and run consumer gates.

Source baseline and full comparison: [ADR 0003](docs/adr/0003-framework-conformance.md).
Scope: current Metis host, browser bridge, target discovery and the RITK consumer
boundary, inspected 2026-09-20 at Metis `f4b0e35`,
RITK `b91c0f8b866e4799b59cecfccca1c90531d62ab6` and Moirai
`2a54e010532f76c88027fec8a468620c92fe66b3`. The hosted RITK viewport
replay is a separately pinned evidence record: its standalone lock uses Metis
`ab239d70bb561cbe665f852cc55ecbe4275be349` and Moirai
`2a54e010532f76c88027fec8a468620c92fe66b3`. Implementation status
belongs in [backlog.md](backlog.md); this register contains unresolved risks
only. The 2026-10-12 Tauri review is [the pinned native inventory](docs/conformance/tauri.json):
32 surfaces, 124 comparator-admitted pairs, 47 bounded implementation pairs
and 77 open pairs. A bounded pair still has unmet acceptance. The validator
rejects missing owners/boundaries and restrictions on admitted targets.

| Risk | Current evidence | Closure / recheck trigger |
| --- | --- | --- |
| Browser support inferred from compilation | `metis-web` builds and runs a live HTML5/CSS page through Moirai DOM handles. Its explicit asynchronous WebGPU constructors compile against Moirai merge `21b66ba424ad8f50d8574d6e9714be696f807e82` and return typed setup/unsupported errors, but no browser GPU device or visual run is claimed. Hosted RITK run [35512369724](https://github.com/ryancinsight/ritk/actions/runs/35512369724) binds the real 94-file study to four-cycle Chromium and Firefox pixel, file and cleanup oracles, a Chromium application-window capture and a scalar MIP projection; Safari accepts the chooser and fails all bounded reads before presentation. | BROWSER (`METIS-BROWSER-001`), [BROWSER-READ](backlog.md#METIS-BROWSER-READ-001) and [GRAPHICS](backlog.md#METIS-GRAPHICS-001): real GPU capability/output, corrected WebKit file authorization, physical input and provider-private resource evidence. |
| Browser lifecycle treated as complete upstream | Moirai owns DOM callbacks, listeners and cancellable tasks; Metis generation guards reject stale completions before remounted DOM mutation. Edge and Chromium lifecycle traces show clean stop/remount counts, while provider-private resource counts remain outside the Metis surface. | ASYNC (`METIS-ASYNC-001`) and [PERF](backlog.md#METIS-PERF-001): cross-engine service traces and post-drop/repeated-growth measurements. |
| Command capabilities mistaken for OS isolation | `HostPolicy` binds origin, window and session grants; the Windows process lifecycle and native window boundary are implemented. A positive bridge does not prove OS permission denial. | AUTHORITY (`METIS-AUTHORITY-001`) and the per-OS desktop denial suites. |
| Visual baselines preserve missing behavior | Software states and RITK-owned native/browser galleries have value-semantic and pixel oracles. Unsupported browser/OS events, assistive technology and GPU paths remain explicit rather than hidden by a baseline. | VISUAL (`METIS-VISUAL-001`), LAYOUT (`METIS-LAYOUT-001`) and the owning host items. |
| WebView2 pointer input hit-tests at the display scale | Measured 2026-10-12 on the development host (single 3072×1728 monitor at 120 dpi, DPI-unaware process): a trusted `SendInput` click at client (404, 490) hit-tests the packaged page's DOM at (505, 613) — the client point multiplied by `dpi/96` (1.25). A click grid over the dose spinner (sent client y 395–425 → DOM y 494–531, matching the dose label/input at client 474–565 at full scroll) and the compensated pointer-journey submission confirm the mapping; keyboard Enter and the compensated click both produce the audited Rate sentence, while the uncompensated button point (505, 613) lands on page background and submits nothing. The published 96-DPI capture manifest is unaffected (`native-captures.json`, captured at 96 dpi where the factor is 1.0). **Fixed 2026-10-12:** `metis-app` now writes `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` carrying `--force-device-scale-factor=<dpi/96>` (the scale probed under a per-monitor-aware thread context) before the WebView2 environment is created, so Chromium's input mapping and rasterization share one scale over the rendered layout. Verified live at 120 dpi: the uncompensated click at (505, 613) submits and produces the audited Rate sentence (`output/rec/webview-uncomp-*.png/.json`; its after frame differs from the compensated-click success frame by 5,018 pixels ≥32 of 849,230 and from the pre-submit form by 114,980). | METIS-DESKTOP-001 physical display-scale increment: measure the same uncompensated submission through a physical mouse and through a live monitor-scale transition (the forced factor is fixed at environment creation and a move to another scale requires a relaunch), then close the row only when the host maps input to the DOM 1:1 without changes that also relaunch the browser. Recheck on any Moirai WebView2 host, WebView2 loader or DPI-awareness change. |
| DICOM ownership drifts into Metis | Metis exposes a generic file chooser and bounded byte handoff. RITK configures the DICOM label/filter after mounting and owns scanning, decoding, geometry, clinical display and the real study galleries. | DICOM-003 (`METIS-DICOM-003`), DICOM-005 (`METIS-DICOM-005`) and [RITK-SNAP-DICOM-SUBSTRATE-001](../ritk/backlog.md#RITK-SNAP-DICOM-SUBSTRATE-001): recheck on any format-specific Metis change. |
| Tauri compatibility or toolkit breadth overstated | Metis has a Rust/WASM DOM host, one-executable distribution path, Windows WebView2 adapter and typed capability broker. The desktop services Tauri ships as plugins now have bounded counterparts: opener, deep links, file associations, window state, global shortcuts, tray with notifications and menus, single instance and autostart ([INTEGRATION](backlog.md#METIS-INTEGRATION-001)). Tauri API migration, update recovery, installed-OS click-through evidence and non-Windows native hosts remain open. | ADR 0003 matrix rows close through their linked items; re-audit after upstream or API movement. |
| Axum server capability inferred from documentation | Axum is a comparator only. Metis has no Axum dependency; the admitted loopback routes use the first-party Moirai transport with bounded authority, deadlines and typed fragments. | AXUM (`METIS-AXUM-001`) and [ADR 0025](docs/adr/0025-axum-server-boundary.md): public deployment and TLS require their own evidence. |
| Comparative claims lack matched evidence | Three-run eframe and native Métis samples bind public CT/MRI captures, and RITK run [35512369724](https://github.com/ryancinsight/ritk/actions/runs/35512369724) adds four-cycle Chromium/Firefox real-study raster evidence plus viewport controls. The browser runners can record aggregate user-agent memory when the secure API exists. Surfaces and process boundaries differ; no matched GPUI/Tauri, WASM allocator, input-to-frame, compositor or security comparison exists. | [PERF](backlog.md#METIS-PERF-001) and QUALITY (`METIS-QUALITY-001`): provide matched fixtures, controlled hosts and remaining denial/allocation probes. |
| Pull-request verification exceeds five minutes | On 2026-09-23, `gh run list --workflow 352699868 --limit 100 --json databaseId,name,event,conclusion,createdAt,updatedAt` returned 18 newest successful rows filtered to `Metis verification`/`pull_request`; the window is run [35887051832](https://github.com/ryancinsight/metis/actions/runs/35887051832) through [35804754265](https://github.com/ryancinsight/metis/actions/runs/35804754265). For each row use `updatedAt - createdAt` seconds: median = average of ordered observations 9 and 10 = 374.5 s (6.24 min); nearest-rank p90 = observation ceil(0.90 × 18) = 17th = 1,418 s (23.63 min). This successful-run turnaround includes queue/setup time and excludes failures/cancellations, so it is not isolated execution time. Windows gate job [107268967606](https://github.com/ryancinsight/metis/actions/runs/35886820730/job/107268967606) for run [35886820730](https://github.com/ryancinsight/metis/actions/runs/35886820730) ran 5m57s (16:09:53–16:15:50Z); that run’s end-to-end turnaround was 6m01s. `.github/workflows/ci.yml` gives the gate a 20-minute timeout. | Recheck with the same filter after workflow changes; close only when the latest 30 successful `pull_request` runs have a median at or below five minutes with current gate coverage. |
| Comparator inspected from pre-release crates | crates.io's latest stable `freya` is 0.4.3 (2026-08-30). The 0.5 line is `0.5.0-rc.9` and `rc.10` (2026-10-10 and 10-11). ADR 0055 (PR #484, not yet on main) pins the rc.10 sources of `VirtualScrollView` and `freya-testing`, so those rows may change before 0.5.0 is stable. | Re-inspect when `freya-components` 0.5.0 is stable or ADR 0055 is revised; closes when the comparator row is re-pinned. |

A closed risk is removed after its regression oracle or owning decision records
the durable lesson. Compile-only, simulated interaction, real host execution,
visual inspection and measurements are distinct evidence categories.

## Apple local increment — 2026-10-11

The shared Rust/WASM bundle compiles for macOS, device iOS and simulator iOS;
ad-hoc macOS/simulator signing, plist validation and iPhone/iPad installation
and launch succeed; each native host delivers the real WASM resource. The browser computes exact normal, Unicode and empty-name
greetings. CPU calculation and process cleanup pass with the Moirai fix.
Native development reload, compiler-error preservation and terminal-child
cleanup pass against real source changes with exact source restoration.
The macOS icon packaging gap is corrected: declared ICNS bytes and metadata
reach both normal and development bundles. Visible Dock branding remains part
of the pending unlocked-desktop verification.

The Mac is unlocked. Native macOS Greet returns exact normal, Unicode and
empty-name results through the packaged Rust application. Safari-specific
browser input, rotation and suspend/reconnect evidence remain open. The
physical iPhone is unavailable; the Mac has no valid
device-signing identity. Apple's iPad simulator reports duplicate accessibility
classes, which require interactive validation. Android native hosting, Apple capability/permission denial
and the full Tauri plugin matrix remain open. This does not close
METIS-MACOS-001 or METIS-MOBILE-001. The new provider sources are pushed;
standalone locks resolve their exact Git revision without an Atlas overlay.
Path-overlay locks remain derived development artifacts
before a release. Recheck through [backlog.md](backlog.md) and the
[Apple manual](docs/manual/apple.md).

## Rust browser delivery — 2026-10-12

[Metis PR 493](https://github.com/ryancinsight/metis/pull/493) merges after all
Windows, Apple, parser fuzz, API, lock and artifact checks pass. The Rust
shell/HTTP increment is complete and removed from the active backlog.
Moirai PRs 611/612/613 and Gaia PR 169 are merged providers. Current local
macOS Greet also passes after closing and reopening the final 0.3.0 bundle.
The native inventory still has 78 open admitted pairs and 46 bounded pairs
with remaining acceptance; this delivery does not close those owning items.

## Native application/window commands — 2026-10-12

The missing native exit path is reproduced: the AppKit host has standard window
style flags but no application main menu, and focused ⌘Q leaves it running.
Moirai's 0.1.2 adapter installs application, Edit and Window menus in Rust.
Local real-source journeys terminate on ⌘Q and ⌘W, preserve the exact Unicode
greeting through minimize/restore, zoom 800×632 to 1728×1034 and back, and
enter/exit full screen. Actual AppKit notifications provide the state/geometry
oracle; capturing the minimized window re-raises it, and captures may retain
their initial dimensions. Standard buttons have nonzero frames and are enabled
and unhidden in normal mode, while recordings place a purple capture badge over
their area. Unobscured glyph evidence remains separate. The native controls add
no JavaScript; the three initialization modules retain nine authored lines.
General programmable native window APIs and the remaining permission/mobile
capability pairs stay open. Moirai PR 615 merges at
`10a828f7e0a8cace10dd30e88e47ce2e64aec6e0`; all 701 consumer Rust tests pass
against that Git source. Both canonical dependency locks remain byte-identical
through the locked test run. The Tauri inventory counts retain their previous
admitted scope.

The Atlas launcher's unlocked metadata step reproduces lock source flattening.
Its corrected source contract removes dependency patches and locks metadata as
well as compilation. Real Atlas macOS bundling preserves both canonical locks,
verifies the ad-hoc signature and packages exact frontend resource bytes. The
shared cache, root build settings and live frontend paths remain intact.

## Authored JavaScript inventory — 2026-10-12

The nine-line count covers the workbench, HTTP page and starter initialization
modules only. `metis-app` also embeds the Windows WebView2 form (125 lines) and
permission probe (88 lines) in `frontend/webview/assets.rs`: 213 authored
JavaScript lines remain outside those loaders. Counts include blank/comment
lines within the raw-string bodies; generated wasm-bindgen output and test-only
script snippets are separate. METIS-WEBVIEW-RUST-001 owns migration of their
theme, command, form/bridge and capability-probe lifecycle into Rust, with real
Windows acceptance required before retiring the scripts.

## Native logo navigation — 2026-10-13

The starter's logo anchors request `_blank`, while the prior native provider
has no popup handler and rejects external destinations. Metis now declares
optional exact `external_links`, validates them through the owning Moirai
contract and serializes the array into signed Apple bundle metadata. Both logo
destinations match the HTML bytes; no JavaScript behavior is added.
Manifest rejection/bound tests and all-target plist serialization/escaping tests
pass against the delivered provider. The starter suite checks real-page
destination identity. Installed macOS opens the exact Metis URL in Safari and
retains the Unicode Rust greeting. Unlisted/existing-frame/subframe requests
and two executed onload popup attempts produce zero native handoffs; the real
logo control produces one. The portable decision matrix rejects download=true;
cross-origin HTML download attributes do not prove that WebKit flag.
`LinkActivated` is a navigation classification, not trusted-gesture proof.
The full admission contract and expected failures live in
[ADR 0057](docs/adr/0057-native-external-links.md). Physical iPhone execution,
capability denial and remaining native services retain their existing gaps.

## Portable native verification ABI — 2026-10-13

Concurrent default-branch reconciliation exposes two input-layout failures on
macOS: host C `long` is 64-bit, while Windows `LONG` is 32-bit. The canonical
ABI module now defines the documented scalar widths, three real `INPUT` union
arms and naturally aligned pointer fields. Virtual-desktop movement uses
`MOUSEEVENTF_VIRTUALDESK` 0x4000; 0x0100 denotes a different mouse event.
Computed record sizes, offsets, negative coordinates, boundary field values
and composed movement flags pass unchanged prior assertions plus new tests.
Capture/input implementations move into 27 acyclic domains; the largest leaf
has 249 lines, and the two public CLI scripts each have six. Importers use
canonical owners, and the wheel child retains the public entrypoint path.
Compiler binding checks reject local shadowing of real module/helper owners.
Evidence formatting checks eight input combinations, exact labels, hashes,
encoded lengths and observed click/scroll values without substituting Win32
delivery. The full suite passes 424 tests without skips in 15.311 seconds.
This verifies portable record construction and retained tool behavior;
physical Windows delivery and monitor transitions retain their existing
acceptance requirements. [Design](scripts/native_input/design.md).

<a id="canvas-source-readback"></a>
## Canvas raster observations
- Risk: Safari source-canvas readback and visible raster presentation have unresolved failures after the surface reports ready; neither cause is established.
- Evidence: [source readback](https://github.com/ryancinsight/metis/actions/runs/44514208123) fails with InvalidState; [run 44533119338](https://github.com/ryancinsight/metis/actions/runs/44533119338) passes Safari pixels/input/drop, but [run 44536135175](https://github.com/ryancinsight/metis/actions/runs/44536135175) captures a white element PNG. No passing source-only review certifies runtime.
- Re-open: compare source/control readback, context loss and a viewport PNG recorded before diagnostic probes; isolate PAL presentation from element capture. Keep exact pixel and input assertions; a screenshot result does not certify source readback.

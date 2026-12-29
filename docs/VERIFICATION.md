# Verification

The owning gate is `python scripts/verify.py`. It records bounded logs under the
ignored `output/` directory and checks formatting, strict Clippy, debug and release
nextest suites, plan identifiers/dependencies/local links, the generated
`wasm-bindgen` browser assets, doctests, documentation, example execution,
dependency closure and the built `metis-ui` Python wheel test. It also runs the pinned cargo-deny advisory, source, license
and ban checks and records the reviewed Cargo build-link inventory.
Native tests use `.config/nextest.toml`: slow at 30 seconds, terminate at 60 seconds,
zero retries. The demonstration executable has a 60-second outer budget.
Release test binaries compile in their own `release-test-build` stage
(`nextest run --no-run`, 720-second bound) before `release-tests` runs them, so a
partial compile cache after a lock change cannot consume the 300-second
execution budget.

The verification and mutation runners use `scripts/process_tree.py` to own
their launched descendants. Windows assigns a held launcher to a kill-on-close
Job Object before releasing the command; POSIX keeps a supervisor alive until
group termination. At the unchanged command deadline, the runner requests forced
termination. Confirmation and reaping have at most ten additional seconds; a
timed-out command remains a failure. Interrupted cleanup retains that deadline
and cannot signal a process group after releasing its identity. File-backed
output prevents an inherited pipe from blocking timeout reporting. Cleanup
failures remain explicit.
The focused subprocess tests run locally on Windows and in the Linux
browser-assets job.

## Verification workflow definition — 2026-09-07

`.github/workflows/ci.yml` is the one hosted verification pipeline. Its Windows
job installs `cargo-nextest` 0.9.143 and `wasm-bindgen-cli` 0.2.128, then invokes
the same `python scripts/verify.py` gate used locally. The workflow records its
source hash through the gate, uploads `output/verification.json` and bounded
stage logs on failure, and never updates visual baselines. Pinned Atlas reusable
jobs check workflow syntax, the standalone Cargo lock, the strict ADR index and
public-API changes on ready pull requests.
The Windows gate runs on `main`, ready pull requests, merge-queue events and
manual dispatch. The browser-assets and cross-engine runtime jobs run on the
schedule, manual dispatch, and ready pull requests changing direct browser
host, fixture, harness or verification workflow code. The aggregate gate
requires successful browser assets, runtime and text-comparison jobs for
those selected changes, including the Linux subprocess-tree test.

The workflow contract is covered by the Python gate tests, including full
revision pinning, draft suppression, guard references and the Windows target.
This local check validates the committed definition; a hosted run is required
before reporting GitHub runner results or CI timing evidence.

## Registry publication workflow — 2026-09-08

`.github/workflows/rust-release.yml` delegates release validation and crates.io
publication to the Atlas reusable `semver-gate.yml` and `crates-publish.yml`
workflows at Atlas revision `848e6649c52e8226a9abf7bc336f8cbf0e39ba08`.
The caller triggers on a published GitHub Release, an explicit
`workflow_dispatch`, a push to `main`, and a daily schedule; it carries no
registry secret and grants `id-token: write` only to the release-event publish
job and the `publish-pending` job. Manual dispatch calls the validation-only
reusable job without `id-token: write`. Push and schedule runs call only
`publish-pending`, Atlas's `crates-publish-pending.yml` at revision
`ee2b7200c4781e39b5ea3e379d2aa97947758099` (ADR 0068), which publishes each
workspace package whose manifest version the registry index lacks, so a merged
version bump publishes without a hand-created release. The Atlas workflow obtains a short-lived
crates.io token through OIDC and gates it with the `crates-io` environment.
No private-key prompt or local signing step belongs to this release path. If a
developer's Git installation asks for a signing key, that prompt comes from
their local Git configuration and can be cancelled; the repository workflows
do not invoke it.

The local package inventory contains ten publishable Cargo packages and one
`publish = false` tooling package (`metis-cli`). `metis-python` builds the
`metis-ui` PyPI distribution and `.github/workflows/python-release.yml`
delegates wheel construction to Atlas's `python-wheels.yml`, then uploads
through PyPI Trusted Publishing with `id-token: write`. This source-level
check does not prove registry publisher registration, first publication,
release authority or package upload; those are external release actions.
Public branch inspection at revision `f266180` confirmed the crates.io and PyPI
callers expose OIDC permissions without registry-token, SSH, GPG or private-key
secrets. A live GitHub API inspection on 2026-09-09 found zero repository
Actions secrets or variables and two empty environments, `crates-io` and
`pypi`, with no protection rules. The environments provide the named release
boundary; trusted-publisher registration, protection rules and release
authority remain external to the local source gate.

`cargo package --locked --allow-dirty --list` succeeded for `metis-core`,
`metis-web` and the root `metis` package. A local
`cargo publish --locked --package metis-core --dry-run` could not reach the
crates.io index in this environment, so hosted package validation remains
unverified.

Fresh hosted runners prime the exact locked Git and registry sources with the
pinned Rust toolchain before invoking the gate. The gate then resolves offline,
so source acquisition is explicit while verification remains reproducible.
The workflow installs cargo-deny 0.20.2 and primes its advisory database before
the same offline policy check.

## Python binding verification — 2026-09-09

`metis-python` is the only Metis crate that depends directly on PyO3. The local
gate invokes `scripts/python_binding.py`, which builds a locked release wheel
with `maturin`, validates the generated wheel's typed package members and
`abi3` metadata, extracts that artifact into a temporary directory and runs the
provider-owned pytest suite against the extracted `metis._metis` extension. The
suite compares adult and pediatric results with the Rust
formula, checks input sensitivity and rejects non-finite, out-of-range and
envelope-violating values. The wheel contains the `metis` package,
`py.typed` marker and `_metis.pyi` stub. The gate's wheel build and pytest
stages are required; an import-only check does not close the binding contract.

Entry baseline: `cargo check --workspace --offline` passes with documentation and
source warnings. The original native test build fails with E0382 in the threaded
process-isolation test. No original OS sandbox or native-window evidence exists.

The application lifecycle binding now performs a compile-time `Send + Sync`
assertion for every exposed class, uses PyO3's interpreter-aware mutex path and
declares `gil_used = false`. The extracted wheel suite covers concurrent reads
and concurrent event mutation on one `Application`; the free-threaded probe
runs on a free-threaded interpreter and asserts that importing the extension
leaves the GIL disabled. On this host, the release wheel build and extracted
suite pass with 19 tests and one expected skip under CPython 3.13.12, while no
free-threaded interpreter is installed. The release caller opts into the shared
Atlas `cp314t`/`cp315t` and Python 3.15 `abi3t` matrix at revision
`f19af27ce7b7ef6dd8a38dcc8d7e22c37fcdff2a`. `workflow_dispatch` selects Atlas
validation mode: it builds, installs, runs the provider-owned value tests,
validates the complete wheel set and uploads a retained verification artifact
without a release tag, GitHub Release attachment or PyPI publication. The
confirming [run 35507532874](https://github.com/ryancinsight/metis/actions/runs/35507532874)
at Metis merge `4b194f5e1bd914f61390688104d50dbb81f38c05` completed all 18
concrete wheel jobs and `Validate distributions`; the empty CPython matrix
placeholder and `Publish release distributions to PyPI` were skipped by their
conditions. The retained `verification-wheels` artifact contains 19 files (18
wheels and one source distribution), is 6,842,856 bytes, and has digest
`sha256:c85905c00574f2d052e2dd270486b91174f532d0373f352bf5982fa7062e3d33`.
The first manual run [35504120205](https://github.com/ryancinsight/metis/actions/runs/35504120205)
built the wheel matrix and its provider tests, then exposed an Atlas validator
defect on the compressed macOS universal2 tag
`macosx_10_12_x86_64.macosx_11_0_arm64.macosx_10_12_universal2`; it produced no
verification aggregate and had no publish job. Atlas fixed the parser in merge
`628dee69887e73948f74336806313511b2aa4df9`; Atlas corrected the aggregate
source-distribution metadata extraction in merge
`f747b8b4de9fb39dfdbe3d3731f0020bc04a947d`, and the caller now pins that
revision for the confirming manual run.

The free-threaded source configuration also passes a neutral standalone locked
compile and strict Clippy check with `--no-default-features --features abi3t
--all-targets`. The command runs outside the Atlas development overlay, so its
`Cargo.lock` resolution matches the standalone release caller. This is source
configuration evidence only; no free-threaded interpreter or hosted `cp3XXt`
wheel was available on the verification host.

## Python presentation verification — 2026-09-09

The presentation-surface increment adds Rust-owned `RasterImage`, `Rect` and
`Canvas` values to the same wheel. The extracted-wheel suite compares exact
row-major RGBA bytes after asymmetric nearest-neighbor scaling and destination
clipping, verifies source-over alpha over white, and rejects invalid crops,
dimensions and byte lengths with stable error codes. `Canvas.to_rgba()` is an
explicit cold-boundary copy; the wheel exposes no Python renderer, native
window, filesystem path or DICOM decoder. The image fixture and visual
semantics are shared with the inspected [software raster and vector presentation evidence](#software-raster-and-vector-presentation-evidence--2026-09-13).

## Typed browser action verification — 2026-09-09

[ADR 0022](adr/0022-typed-browser-actions.md) adds one presentation-only
action path to the existing authenticated plugin transport. `metis-core`
tests exact `FragmentAction` and `FragmentPatchSet` round trips, UTF-8 and
resource bounds, reserved bytes, unknown patch kinds, trailing data and
generation checks. The `metis-backend` service test performs a real handshake,
checks the `UI_RENDER` scope and decodes the input-sensitive `status.describe`
patch. `metis-frontend` preserves a missing-session error through the plugin
invocation seam. `metis-web` tests the closed target set, safe attributes and
literal text values; the WASM path preflights every target before mutation and
rejects stale generations.

The native focused suites pass 29/29 (`metis-core`), 32/32
(`metis-frontend` and `metis-backend`) and 34/34 (`metis-web`). The HTTP page
now probes an unallowlisted target in addition to malformed, unauthorized and
stale-generation inputs; the target patch is rejected before any DOM setter.
`scripts/browser_fragment.py` provides the configured WebDriver scenario for
these success/rejection/reset states and records three bounded screenshots.
A configured W3C WebDriver endpoint is not available in this environment, so
this increment claims the runner and its protocol-shaped tests, not a new
cross-engine capture. A live Codex in-app browser session did reach the local
service and showed `200 metis-http-ready`, the authenticated `session` patch,
all four negative-probe results and generation reset/remount behavior; that is
single-browser observation evidence, not the WebDriver matrix. The exact full
gate for this revision reached the visual stage, refreshed the reviewed
baseline and matched all capture pixels and semantics; the WASM library build
also passed. This action contract carries generic presentation data only.
DICOM scanning, decoding, series selection, geometry and viewer state remain
RITK-owned and are verified by the [RITK DICOM workflow](../../ritk/docs/manual/dicom-workflow.md).

## Desktop window verification

The [desktop matrix](../.github/workflows/native-transport.yml) runs the
supervised application on AppKit, Win32, X11 and Wayland. To drive
application events while presenting a real window, run this command
on a desktop with a display.

```sh
cargo nextest run --locked -p metis-app --features desktop-tests --test window --test-threads=1
```

Each native job inspects the dependency graph and runs `metis-app` with
`--no-default-features`. Add that flag to the command above for the same
configuration. The separate default Windows build exercises the packaged
WebView2 form through UI Automation, checking the edited value, the returned
rates, the audit sequence and process exit. The [workflow](../.github/workflows/native-transport.yml)
owns the commands for both configurations.

The X11 and Windows jobs also start the interactive form. They resize the
client to 900 × 700 logical pixels, submit with Return, wait for the first
result, then click the center of Submit. The [shared check](../scripts/native_input/submissions.py)
requires the initial session, audit records 2 and 3 from the original child,
the expected physical dimensions on both calculations and verified shutdown.
At 60 kg and 0.2 mcg/kg/min the dose is 0.72 mg/hr. Dividing by 2 mg/mL
gives 0.36 mL/hr.

Run the following on an isolated, unlocked Windows desktop. This test
activates its own form and sends actual keyboard and mouse input. It
checks the process tree and foreground window before delivery, rejects
an obscured click point and requires a new stable GDI frame after each
submission. The rate stays constant while the displayed audit sequence advances.
The ordinary JSON driver never needs to take control of the mouse.

```powershell
cargo build --locked -p metis-app
python -S scripts/windows_native_input.py target/debug/metis-app.exe
```

See [execution evidence and remaining host checks](../gap_audit.md#desktop-window-sessions).
Web app qualification runs separately through the browser jobs.

## Windows native provider and host evidence — 2026-09-08

Moirai PR #286 merged at `c91e2cdd` added bounded native IME composition events,
and PR #287 merged at `7ad8eeee` closed the empty-composition cancellation edge.
That evidence revision used `metis-platform::native::NativeSurface` to present
the production `Framebuffer` pixels while returning the provider's bounded
`WindowEvent` values. On `x86_64-pc-windows-msvc`, the provider suite
passes 61/61 with strict Clippy; the native tests create a real hidden HWND,
present a production frame, observe input/IME/resize/DPI lifecycle events,
validate bounded UTF-16 composition decoding, verify retained initial readiness
and an overlong-wait rejection, prove a posted event wakes the finite wait, and
close the window. A lifecycle regression test rejects reopening a live surface,
closes it, and creates a fresh hidden HWND from the same validated configuration;
pending events from the destroyed provider are not retained. A two-window test
creates independent hidden HWNDs with different dimensions, presents separate
frames, verifies each event batch and confirms closing one leaves the other live.

The same `metis-app` executable now composes that surface with the production
frontend and supervised private IPC under `--metis-native-window`. The focused
frontend/platform/application suite passes 26/26 with strict Clippy. Its tests
cover role selection, bounded Unicode editing, transient composition and commit
through the ordinary patient-field transition, an authored submit hit region,
resize replacement with rollback on invalid dimensions, input-sensitive process
results and child cleanup. The interactive role uses a finite five-minute
watchdog; the headless role retains the ten-second budget.

This establishes provider, lifecycle, bounded native IME event production and
code-level host composition evidence. The committed Windows host captures are
recorded below. The native form accepts Enter and Ctrl+Enter through the same
modifier-aware submit transition while leaving Alt/Windows-modified Enter to
the operating system. `scripts/python_native_input_capture.py --shortcut
control-enter` exercises that transition through the Win32 input queue when a
foreground desktop is available. An installed CJK/other IME keyboard journey, WebView2
composition, broader OS permission enforcement, screen-reader and host-preference
acceptance, two-window captures, and macOS/Linux support remain open under [V05](#V05) and
the linked backlog items; a hidden-window test and a passing build cannot
replace real visual, assistive-technology or denial-probe evidence.

### Format-neutral native application host — 2026-09-10

At Metis revision `dff3bd39aefb73a5c8f78f5e999392c804ac87dd`,
`metis-platform::native::NativeApplication` and
`run_native_application` now own the reusable Windows frame/event loop. The
application supplies its current `Framebuffer`, consumes complete Moirai
`WindowEvent` batches (including an empty batch after a finite wait) and returns
`NativeFlow::Continue { repaint }` or `NativeFlow::Exit`. The host owns only
initial presentation, finite waiting, repaint dispatch and terminal-window
cleanup. The `metis-app --metis-native-window` form runs through this contract;
text, IME, submit, resize and clinical state remain in the application adapter.

The focused platform/application gate passed 37/37 native tests with
warning-denied Clippy. The deterministic host-driver test records exact
initial and resized pixel vectors, changed dimensions, repaint dispatch and
orderly close; companion tests cover destroyed-surface handling without a
second close and surface destruction after an application error. Real hidden
HWND tests cover readiness, empty-batch delivery, typed application errors and
typed finite-wait errors. The committed `native_host_capture` example then
runs the public host loop with a real hidden `Moirai NativeSurface`, records the
two presented frames and finite empty tick, and validates the written BMP,
SVG and JSON artifacts against that execution. The reviewed artifacts are
[`native-host-frame.png`](manual/images/native-host-frame.png) and
[`native-host-trace.json`](manual/images/native-host-trace.json). This is a
lifecycle and format-neutral seam check, not DICOM or viewer migration
evidence; RITK remains the owner of DICOM parsing, geometry and medical display
semantics.

### WebView2 consumer seam — 2026-09-09

Metis `metis-platform::native::WebViewSurface` now consumes Moirai main revision
`a58344b00ccc4a062c71659a463dd188d67bf1f4` through a safe, thread-affine
adapter. The adapter creates the provider-owned HWND, sizes and maps visibility
for the controller, forwards combined window/WebView events and preserves the
provider's packaged-URI, new-window and bounded-JSON policies. The workspace
lock records one Moirai revision for every direct provider crate during this
co-evolution increment. Consumer configuration tests pass on
`x86_64-pc-windows-msvc`. On a Windows host with WebView2 runtime
`152.0.4191.66`, the ignored adapter smoke was run outside the sandbox with
`cargo nextest` and passed; it loads a packaged page, observes its ready bridge
message, verifies successful navigation, rejects an external HTTPS navigation
with a denied-navigation event and closes the surface. The direct Moirai
requirements no longer carry a temporary revision pin; the standalone lock
records `a58344b00ccc4a062c71659a463dd188d67bf1f4`. The test stays
ignored in the ordinary suite because the runtime and native host are not
available on every target. This is lifecycle and bridge evidence; the visible
form and bridge-result captures are recorded below.

### WebView2 feature graph — 2026-09-15

The Windows consumer opts into Moirai's `webview2` feature at the
`metis-platform` target dependency. A standalone locked feature-tree check
shows `moirai-pal feature "webview2"` and `webview2-com` for
`x86_64-pc-windows-msvc`; non-Windows target resolution does not activate that
consumer dependency. Moirai PR #355's default-graph check keeps the optional
COM binding out of consumers that do not request the feature. This is dependency
and target-selection evidence; the installed runtime smoke and visible captures
remain the behavioral evidence below.

The application now exposes `--metis-webview`, which uses the same executable
and supervised private pipe as the software-rendered native role. Its child
creates a bounded temporary HTML/CSS package, receives typed submit messages
through the provider callback, sends the existing capability-authorized
calculation to the backend and posts the value-semantic result back to the page.
The package applies a no-network CSP and is removed after the bounded session.
The CSP now denies image, font, media, connection, object, frame, child,
worker, manifest and form channels, while admitting only the package's own
script and stylesheet. The page script contains no WebView2 host-object,
network, popup, geolocation or process API; its only native bridge is the
bounded `chrome.webview.postMessage` call. Static package tests enforce these
restrictions, and the installed provider smoke supplies the runtime
outside-package navigation denial. This establishes the application/provider
boundary policy, not OS-level sandbox enforcement. The visible
`--metis-webview` initial and submit journey is captured below; provider-side
permission denial is verified by the contract section that follows, while
broader OS enforcement and assistive-technology evidence remain unverified.

### WebView2 permission denial contract — 2026-09-17

Moirai merge `b94f3ed7a0faa436ebe993dbfec49726cef853fa` adds a provider-owned
`PermissionRequested` callback. Every WebView2 permission kind is denied
synchronously before profile or operating-system prompting, and the callback
enqueues a bounded `WebViewEvent::PermissionDenied` carrying the URI,
`WebViewPermission` value and `user_initiated` flag. Unknown numeric kinds stay
observable as `WebViewPermission::Unknown`, so the consumer does not collapse a
new runtime request into an untyped string. Metis re-exports the enum through
its native platform boundary and maps the event to the typed page status
`permission_denied` with `ErrorCode::PermissionDenied` (`0x200f`).

The exact consumer checks for the capture source are `cargo nextest run
--locked -p metis-platform -p metis-app --all-targets` (55 passed, 2 ignored)
and the warning-denied workspace Clippy gate. The ignored installed-runtime
adapter smoke `installed_runtime_denies_geolocation_permission` was attempted
against WebView2 `153.0.4234.32`, but its file-origin page did not emit a
callback before the bounded wait; it is retained as a provider residual. The
frontend unit test still asserts the serialized page error, including code
`8207` and the stable `geolocation` label. These checks establish synchronous
provider denial and consumer translation. They do not establish revocation of
grants owned by another profile or broader Windows file/network/process
sandbox enforcement; those remain V05 host evidence.

### Windows WebView2 permission-probe capture

The permission-probe capture role routes the packaged page through the same
supervised private pipe and asks the WebView2 provider for its bounded
`CapturePreview` PNG. The host waits for the page's typed
`permission_probe_complete` message after all four requests settle, so the
image is a complete matrix rather than a first-event snapshot. Metis revision
`543edfb533be0c0422c38445174001b616c96ace` with Moirai revision
`0e2e1bbb2d81e16dd9c694ba46a9e9710e034417` produced a 1025×769 PNG on
`x86_64-pc-windows-msvc` with WebView2 `153.0.4234.48`; the file is 9,265
bytes, SHA-256
`0f36794bea61fe540e7a4603b2c56d943718344c68c4e46aa3b0d839e7ab3a36`, and
shows geolocation and notifications host-denied plus browser rejection for
camera and microphone. The command and full provenance are recorded in
[`manual/images/native-captures.json`](manual/images/native-captures.json). The
image proves the rendered page and message translation only. It does not prove
revocation of another profile's grant or broader OS sandbox enforcement.

### Windows visible host captures — 2026-09-09

The application capture increment is recorded in
[`docs/manual/images/native-captures.json`](manual/images/native-captures.json)
and is bound to Metis revision `0c8bcc32911c087bf686588cd4a7c56a29d0b92e`.
The executable ran on `x86_64-pc-windows-msvc` with WebView2 runtime
`152.0.4191.66`. The native framebuffer capture has an 800×600 client area in
an 816×639 outer window; its initial and trusted-Enter states show the waiting
form and `0.360 mL/hr (0.72 MG/hr)` at audit sequence 2. The WebView2 capture
has a 1024×768 client area in a 1040×807 outer window; its initial page reports
the connected host bridge and no submitted calculation, and a trusted
operating-system pointer click produces `Rate 0.36 mL/hour; drug 0.72 mg/hour;
audit 2`.

The four PNGs are committed beside the manual:
[`native-form.png`](manual/images/native-form.png),
[`native-form-success.png`](manual/images/native-form-success.png),
[`webview-form.png`](manual/images/webview-form.png) and
[`webview-form-success.png`](manual/images/webview-form-success.png). The
supervisor's runtime environment policy clears the child environment and admits
only nine operating-system path variables needed by WebView2; application
settings, registry tokens and the `github-cli` environment name are not passed.
The focused regression test verifies that a runtime child has no `PATH` and that
the allowlist does not contain `github-cli`. The capture parent and child were
closed after each workflow. This evidence does not establish physical
resize/DPI, native accessibility, installed-IME, broader OS permission
enforcement, two-window visual behavior or macOS/Linux support; the separate
permission-probe artifact above is the visible denial-state evidence.

### Windows packaged WebView2 theme captures — 2026-09-20

The packaged form now exposes the four browser theme modes through the same
local CSS contract. PR [#310](https://github.com/ryancinsight/metis/pull/310)
adds the bounded capture role and the inspected PNGs. On Windows, reproduce a
mode with:

```powershell
cargo run --locked -p metis-app -- --metis-webview-theme-capture C:\captures\metis-webview-theme-light.png light 60 2 0.2
```

Repeat with `system`, `light`, `dark` and `high-contrast`. The provider
`CapturePreview` artifacts are 1025×769:

| Mode | Bytes | SHA-256 |
| --- | ---: | --- |
| [System preference](manual/images/webview-theme-system.png) | 12,991 | `15c88ffd69531b815e71e28951b2b2bb09e274f2dd6c4c7bc6155b684499e6a6` |
| [Light](manual/images/webview-theme-light.png) | 12,529 | `ec3caec1fd604ffc1272cfdffc958661e40ed90057636c487c601fc601ab8b7e` |
| [Dark](manual/images/webview-theme-dark.png) | 12,492 | `75730d4d78b9b8cf499a15afb8d228c1b2ef71ecac9a0e081789ee582d418694` |
| [High contrast](manual/images/webview-theme-high-contrast.png) | 12,802 | `d1523c8f8bb5daff330ac90131e7b316ce6ce4c89d94ef043a923c4db827b160` |

Each image was opened and inspected. They establish visible palette selection
through the packaged provider; screen-reader behavior, installed-IME behavior,
physical high-DPI transitions and broader OS enforcement remain separate host
evidence.

The same packaged page now carries a local command surface: the navigation
landmark contains a toolbar, a **Commands** menu with dark/system theme
actions and a **Focus patient reference** action. Rust's packaged asset
contract checks the menu roles, state attributes, Escape handling and local
theme transitions. The actions do not send command messages through the
WebView2 bridge, so page authority remains bounded to the existing typed
calculation submission. Visual menu captures and installed accessibility
technology remain host-specific evidence.

### Windows native resize capture — 2026-09-13

The format-neutral capture utility now accepts a bounded client-size resize for
an external Metis executable. At revision
`cf3b20c5cd11b28bc5ab442d3f1ff881269f7024`, the real `metis-app.exe` form was
captured at 800×600 and after a Win32 resize to 1024×720. Both captures report
the active supervised session and waiting backend state; the resized frame has
different pixels and the process exits with status 0. The effective window DPI
was 96 before and after, which observes the current scale without pretending to
change the operating-system display setting.

The exact outer/client dimensions, image hashes and command are recorded in
[`native-resize.json`](manual/images/native-resize.json). The reviewed images
are [`native-resize-initial.png`](manual/images/native-resize-initial.png) and
[`native-resize-after.png`](manual/images/native-resize-after.png). This closes
the visible resize evidence for the Windows software framebuffer; physical
display-scale changes, accessibility technology, installed IME and permission
denial remain separate host journeys.

## Parser and diagnostic safeguards — 2026-09-08

The `METIS-QUALITY-001` increment is implemented in commit
`866822016d8ee02b2b38149efee2e26783c77bb2` and adds bounded property-style and mutation
coverage to the public wire decoders using a deterministic Rust generator.
`metis-ipc` runs 128 generated arbitrary-byte cases
with payload lengths capped at 1024 bytes, plus Unicode and IEEE-754 round-trip
properties, deterministic truncation and bit-flip mutations across every
payload, and explicit oversized-length rejection. The focused native suite
passes 96/96 tests and strict Clippy; the standalone `fuzz/Cargo.toml` manifest
passes `cargo check --locked` and carries a LibFuzzer target for the same
decoder boundary. A runtime campaign was attempted with nightly cargo-fuzz on
the Windows MSVC host but cannot link `clang_rt.asan_dynamic_runtime_thunk`;
therefore no LibFuzzer execution result is claimed for this host.

`MetisError` now has a structured redacted `Debug` representation and an
explicit `redacted()` view containing only `ErrorCode` and `trace_id`.
`ErrorResponsePayload` similarly redacts its message under `Debug`. Unit tests
assert that untrusted path, authorization and patient text is absent while
the typed code remains present. `Display` remains the user-facing full
diagnostic contract.

### Bounded decoder mutation evidence — 2026-09-08

The committed `scripts/mutation.py` runner pins cargo-mutants 27.1.0 and the
1.97.0 workspace toolchain. It mutates
`crates/metis-core/src/protocol/payload.rs` at `decode`, runs the `metis-ipc`
integration tests through nextest, uses `--locked --offline` with two jobs,
and bounds each test, build and suite at 30, 120 and 300 seconds. The
`--test-package metis-ipc` selection is material: a package-only run cannot
reach the decoder integration contract.

At revision
`6af70734965ceb5eb94dd4ce1d663a50e4f532ab`, the run generated 14 mutants,
caught all 6 viable mutants, and reported 0 missed, 0 timed-out and 8
unviable mutants (viable score 1.0). The exact command, source SHA-256,
toolchain and counts are recorded in the derived
`output/mutation/latest/manifest.json`. The report is a scoped decoder result,
not a workspace-wide mutation score. The Windows MSVC sanitizer limitation is
covered by the hosted Ubuntu campaign in the single scheduled and manually
dispatchable verification workflow. That job selects `nightly-2026-08-01`,
checks the locked fuzz manifest, and runs the combined protocol/SVG target with
a 300-second campaign, 2 GiB RSS limit and 25-second input timeout.

The hosted run at
<https://github.com/ryancinsight/metis/actions/runs/34293187709> completed the
`LibFuzzer parser campaign` job successfully at source revision
`0998e63748faa2c76f963574353374658329e20` (job
<https://github.com/ryancinsight/metis/actions/runs/34293187709/job/102289671960>).
Crash reproducers are uploaded from `fuzz/artifacts/` only when the campaign
fails; this run produced no failure artifact.

The runner follows cargo-mutants' [nextest integration](https://mutants.rs/nextest.html)
and [workspace test-package selection](https://mutants.rs/workspaces.html)
contracts; the pinned tool installation is documented in the
[testing manual](manual/testing.md#run-bounded-mutation-analysis).

## Evidence classes

- WASM portability: compile `metis-core`, `metis-platform`, `metis-ui-lang` and
  `metis-web` libraries for `wasm32-unknown-unknown`. Compilation is static
  evidence; it does not by itself validate host bindings or establish Tauri
  compatibility. The browser workbench has a separate runtime trace below.

- Types and compilation: frontend cannot import the backend through its declared dependency closure; validated policy fields cannot be overwritten externally.
- Behavioral tests: exact wire fixtures, canonical decoding, malformed corpus, scope/session/time rejection, audit event outcomes and bounded numerical error.
- Independent numeric evidence: dimensional infusion conversion and exact binary fixtures; arithmetic roundoff uses a stated gamma bound.
- Crypto evidence: Moirai `d879779247c8cfc5870f62f99a5364cbbf2d3c58` publishes the shared HMAC/SHA-256 and
  fixed-width comparison primitives; independent vectors and streaming/padding
  regressions run upstream, while Metis capability, audit, result-signature and
  CLI tests exercise those functions at their real boundaries.
- Process acceptance: separate instances of one application executable exchange real pipes; PID, result and standalone relocation checks distinguish executable packaging from process state. These do not prove OS least privilege.
- Visual evidence: software framebuffer generated from actual form state and inspected independently of compilation.
- Supply-chain evidence: cargo-deny checks the locked graph against the committed
  source/license/advisory policy; `output/build-links.json` inventories packages
  that declare Cargo build-link contracts. This inventory does not prove the
  absence of unsafe code in dependencies.

Use `python scripts/verify.py`. Resolving commands run with `--locked` outside
the Atlas overlay, following Atlas's standalone-lock workflow. Inside Atlas,
the gate preserves the configured shared build directory and profile budgets;
it never disables the shared overlay or creates another build cache. The
committed lock must describe Git sources, without local-overlay substitutions
or unused-patch records. Earlier `--stack` verification is superseded by this
standalone gate so publishing cannot ship an overlay-only dependency graph.

The user manual replaces a domain book. Its seven application snapshots are produced by
the Rust presentation example from real backend exchanges and actual framebuffer
pixels, checked against `docs/manual/images/form*.svg`. `--update-snapshots`
explicitly refreshes those files and the semantic baseline
`docs/manual/images/captures.json`; normal verification rejects drift and missing
local manual links. Schema 2 stores capture semantics and exact image hashes;
source and lock fingerprints remain in the run report as provenance. Comparator
unit tests and the actual capture-failure process
probe each run under a 60-second bound. A write failure must terminate the
Moirai session, collect the worker and preserve the primary diagnostic.

## Collected Windows evidence — 2026-09-05

The same pinned-toolchain gate also compiles `metis-core`, `metis-platform`,
`metis-ui-lang` and their Iris rendering dependency for
`wasm32-unknown-unknown`. No browser-runtime execution is claimed by this build.

The form-state gate passes on Rust 1.97.0,
`x86_64-pc-windows-msvc`: formatting, all-target Clippy with warnings denied,
88/88 debug tests, 88/88 release tests, twelve doctests, documentation with warnings
denied, real-process demonstration and presentation rendering. The 800×600 BMP
is inspected: title/status and all form labels fit; viewport background is filled.
The gate writes exact source hashes and the lock hash to
`output/verification.json`, rejecting source changes during a run.

The resolved host metadata contains 43 packages, including 19 registry packages
through Atlas providers. At that revision no Metis package declares a registry dependency; distribution
tooling subsequently admits the Serde JSON parser under ADR 0005.
Separate upstream evidence includes 39/39
Moirai transport tests and 18/18 Atlas overlay-generator tests, with a real Cargo
fixture detecting duplicate local/Git type identities before the generator fix.

The negative executable oracle matches `ERR_NUMERIC_INSTABILITY`, the wire error
code, rather than expecting rejected numeric input in diagnostic text. This
corrects the initial test's message assumption without relaxing rejection.

Windows tests do not prove Linux or macOS behavior. Miri does not execute Windows
native system calls; those require targeted lifecycle tests and further platform
instrumentation. That earlier increment resolved Moirai from pushed commit
`0514f11`, not local provider edits. The current browser-host increment advances
the standalone lock to merged provider
`d879779247c8cfc5870f62f99a5364cbbf2d3c58`; comparative security/memory evidence
against Tauri and live-service browser tests remain required by [ADR 0002](adr/0002-web-application-contract.md).
Advisory scanning, coverage,
mutation analysis and cross-platform sandbox probes remain uncollected.

## Collected Windows distribution evidence — 2026-09-06

The earlier two-executable distribution increment passes 102 debug and 102 release native tests,
36 Python gate/oracle tests, strict Clippy, doctests and documentation. The
actual MSI installs into a custom directory, both installed process scenarios
match independent rational conversion oracles, and uninstall without an
`INSTALLDIR` override removes owned payload/registration/shortcut while preserving
a user-created file. The empty application Start Menu directory is removed.
`output/distribution/latest/workflow.json` records package hashes, commands and
outcomes; this is host workflow evidence, not signing or OS isolation evidence.

At that revision, changing the dependency lock updated a source-bound fixture
hash although the seven images and semantic records stayed identical. The current
schema-2 baseline stores only rendered output; exact source and lock fingerprints
remain in verification reports, while unrelated source changes require no image
baseline edit.

## Linux archive lifecycle implementation — 2026-09-21

Commit `022aae9` adds the Linux USTAR installation boundary. The full verifier
at `9b198c0` passes all stages, including the locked `metis-cli` nextest run
(36/36), strict all-target Clippy, release tests, docs, native capture, image
and visual checks; its expected negative capture records `PermissionDenied`.
The follow-up focused `metis-cli` nextest run passes 37/37 after adding desktop
icon-rewrite and traversal-rejection regressions. Formatting and diff checks
pass, and the dependency-free Python suite passes 330/330 with one intentional
skip. Tests cover prefix installation, desktop path rewriting, pre-existing
conflicts, traversal rejection, user-file preservation and refusal to remove a
tampered package file. The implementation validates USTAR checksums, bounded
payloads, relative paths and schema-versioned ownership digests. Native Linux
launch, permission and removal captures remain open under
[METIS-DISTRIBUTION-003](../backlog.md#METIS-DISTRIBUTION-003).

## Single-application verification — 2026-09-06

`METIS-APPLICATION-001` and
[ADR 0006](adr/0006-application-entry.md) require a copied and renamed
`metis-app` executable to complete input-sensitive sessions from a directory
without companion executables. Verify distinct parent/child PIDs, calculation
values against the arithmetic oracle, private wire output and audit completion.
Unknown/malformed role arguments, missing inputs, invalid numbers and direct
child invocation with EOF or malformed protocol must fail without a result or
recursive parent launch. Existing supervision deadlines and descendant cleanup
remain required. The portable and installed payload must each contain exactly
one application executable; repeat the real MSI install/run/uninstall and
user-file-preservation workflow.

The historical Windows gate passes 126 debug and 126 release native tests,
40 Python checks, WASM library compilation, strict Clippy, doctests, rustdoc,
examples and seven unchanged visual snapshots. The real MSI workflow verifies
one installed application executable, both input-sensitive process sessions,
shortcut ownership, removal and preservation of the user-created file. The
collected report binds outcomes to the exact revision and source hashes.
The distribution binary uses its help/manual documentation; disabling its
colliding rustdoc output leaves the root `metis` library as that path's owner.

The shared image includes both libraries. Dependency checks establish that the
frontend library does not import backend authority; they do not establish OS
permission isolation or exclusion of backend code from the child process.

## Browser workbench verification — 2026-09-06

The `metis-web` package builds for `wasm32-unknown-unknown`, and
`python scripts/browser.py build` generates `metis_web.js`,
`metis_web_bg.wasm` and the HTML page with `wasm-bindgen` 0.2.128. A local
HTTP server at `http://127.0.0.1:8765/index.html` loaded those generated
artifacts in the Codex in-app browser. The captured viewport was 1280×720 CSS
pixels at device scale 1.25; the browser harness did not expose an engine
version. Console error and warning logs were empty.

The accessibility trace showed the semantic form, four labelled controls and
the submit button. Changing weight from 72.5 to 80 and dose from 0.5 to 0.75
updated the Rust-owned result values to `80.00 kg` and `0.750 mcg/kg/min`.
Replacing the concentration with `x` produced `Input rejected
[ERR_NUMERIC_INSTABILITY]`; restoring `4` and submitting produced
`Backend unavailable [ERR_CONNECTION_CLOSED]`. The latter is the required
failure when no authenticated service bridge is configured. Screenshots from
the initial, invalid-input and disconnected states were inspected during the
trace; they are runtime observations, not committed browser golden images.

This evidence establishes HTML5/CSS loading, Rust/WASM state updates, semantic
focusable controls and explicit failure handling for the pre-service local
workbench. The live service trace below establishes the authenticated loopback
path. The delayed-response stop/remount trace below closes service-boundary
stale DOM delivery; post-drop resource counts, cross-engine behavior,
accessibility technology support and OS permission isolation remain open in
`METIS-BROWSER-001`,
`METIS-MEMORY-001`,
[METIS-PERF-001](../backlog.md#METIS-PERF-001),
[METIS-SERVICES-001](../backlog.md#METIS-SERVICES-001) and
[METIS-DESKTOP-001](../backlog.md#METIS-DESKTOP-001).

<a id="browser-delegated-control-evidence"></a>
## Browser delegated-control and text-boundary evidence — 2026-09-08

At Metis revision `c08dcbd`, the generated workbench was rebuilt and loaded in
the Codex in-app browser at a 1280×720 CSS-pixel viewport and device scale 1.25.
The browser engine version was unavailable. With no service endpoint configured,
the trace exercised only the local Rust/WASM host and its semantic DOM state.

Changing **Weight (kg)** from `72.5` to `80` produced an accessibility update for
the same `weight-kg` control and changed the Rust-owned result to `80.00 kg`.
Changing **Result scale** from `100` to `120` updated the same `result-scale`
slider and the `options-state` text to `scale 120%`. Changing **Theme** from
system preference to **Dark** selected the existing `theme-mode` control and
updated `options-state` to `theme dark`. These three transitions arrived through
the delegated `input`/`change` listeners on `#metis-app`; the semantic control
identities and surrounding form remained present after each render.

The trace then selected **Clinical note**, replaced its value with the literal
`<img src=x onerror=alert(1)>`, and typed it through the browser input path. The
accessibility tree and screenshot showed the exact characters in the textarea and
the preview, with no added image or other element. This verifies the text-only
rendering boundary for that input; it does not claim cross-engine or
assistive-technology coverage.

<a id="browser-svg-asset-evidence"></a>
## Browser SVG asset evidence — 2026-09-08

At Metis revision `c1bc89f`, `python scripts/browser.py build` copied the local
`metis-mark.svg` (368 bytes), PNG alternate and ICO into the generated browser
directory. The Codex in-app browser loaded that exact output at a 1280×720
CSS-pixel viewport and device scale 1.25. Its accessibility tree exposed the
header image as `Métis mark`, and the inspected screenshot showed the teal and
indigo vector mark in the header while the surrounding form remained intact.

The focused `metis-cli` suite passed 19/19 tests, including the project SVG and
rejections for XML expansion, external references, remote paints, missing paths,
trailing markup and an oversized viewport. The browser asset suite passed 9/9
tests and checks the same-origin SVG favicon, PNG alternate, manifest resource
and copied output. This proves the local asset admission and generated browser
presentation for one engine; browser decode behavior in other engines, installed
MSI rendering and video/native media lifecycles remain open V06 evidence.

<a id="browser-native-image-decode-evidence-2026-09-17"></a>
## Browser native image decode evidence — 2026-09-17

The workbench runner now accepts `--asset-probe`. It creates a hidden,
same-origin probe container, decodes the shipped SVG and PNG marks with
`HTMLImageElement.decode()`, records each source path and intrinsic dimensions,
then removes the container before the lifecycle trace continues. A malformed
path, cross-origin response, failed decode, invalid dimensions or remaining
probe element fails the run. The probe is format-neutral: it does not read
DICOM bytes or infer clinical orientation.

The dependency-free probe suite covers valid dimensions, wrong sources,
cross-origin/unavailable results, leaked elements, bounds and CLI scenario
rejection. The scheduled Chromium/Firefox/WebKit workbench matrix invokes the
probe beside its existing screenshots and accessibility records. This evidence
closes the browser image-decoder slice for the local marks; native image decode,
video/native media playback controls, GPU vectors and RITK's clinical image
presentation remain separate V06 acceptance work. Browser font-resource loading
is recorded in the following evidence section.

<a id="browser-font-loading-evidence-2026-09-18"></a>
## Browser font loading evidence — 2026-09-18

At Metis revision `c936585423d2c4a383f858303ccfcd154c3d0eb3`, the Chromium
workbench runner used `--font-load-probe --lifecycle-cycles 2` against Edge
154.0.4258.12 at device scale 1.25. The trace is stored at
`output/browser/runtime/edge-font-loading-20260918.json` with SHA-256
`c97981885eedde369855eeb894c6a3bff9714c44facfad78414c536f4cd406a2`.

The 612-byte project-owned `metis-probe.woff2` fixture is loaded as
`Metis Probe` and measured against the `sans-serif` fallback using the sample
`AB01`. Initial, remounted and second-remount observations all report
`status=loaded`, `FontFaceSet.check=true`, a 158 px fallback width and a
308 px loaded width. Each observation registers exactly one face, deletes it,
returns the set size to zero and confirms the face is absent. Loading the
shipped SVG as a font is rejected with a bounded network error and never
registers a face. The focused font/assets/runtime suite passes 85/85 tests;
the test contract also checks malformed identity, bounds, release counts,
invalid resources and the CLI scenario boundary.

This closes the browser font-resource loading and teardown slice for one
engine. It does not identify which system fallback face the browser selected,
establish native or cross-engine font metrics, or provide native font-provider
and RITK clinical-image evidence.

<a id="browser-media-error-teardown-evidence-2026-09-18"></a>
## Browser media error and teardown evidence — 2026-09-18

At Metis revision `8f243443fbcd84dbc1c08461dfa2b036da96a069`, the Chromium
workbench runner used `--media-probe --lifecycle-cycles 2` against Edge
154.0.4258.12 at device scale 1.25. The trace passed and is stored at
`output/browser/runtime/edge-media-20260918.json` with SHA-256
`8f2f7fc4f1e868f6378ae46a071a72c2c348e82f1042776fea0418859b6a3880`. Three
`metrics.media` observations (initial, remounted and remounted-cycle-2) each
contain one audio and one video record. Both invalid local `data:` fixtures
raised `MediaError` code 4, returned `readyState=0` and
`NETWORK_NO_SOURCE` (`networkState=3`), cleared `src` and `currentSrc`,
detached the element and left zero probe nodes. The dependency-free validator
tests cover successful-decode rejection, unexpected fixtures, invalid error
codes, retained sources, leaked nodes, labels, timeouts and the CLI scenario
boundary. This closes browser media error and teardown evidence only; audio
playback controls are covered by the following Edge trace. Video controls,
native media providers, cross-engine traces and RITK clinical image
presentation remain open under V06.

<a id="browser-media-playback-evidence-2026-09-18"></a>
## Browser audio playback evidence — 2026-09-18

At Metis revision `9aaf7c05adaf09f41f2c96b62271d7d5fc8b17b8`, the Chromium
workbench runner used `--media-playback-probe --lifecycle-cycles 2` against
Edge 154.0.4258.12 at device scale 1.25. The trace is stored at
`output/browser/runtime/edge-media-playback-20260918.json` with SHA-256
`d25c1e961a6855e4cdb42780a931752b9cd4658d5aa73ca9739158f3b963eb56`.
Three `metrics.media_playback` observations (initial, remounted and
remounted-cycle-2) use the real same-origin
`examples/browser/assets/metis-tone.wav` fixture, whose committed SHA-256 is
`a73f574d016780d179f1aa728eb9a794b747dfb093f1e55e9db10c4feb13f507`.
Every observation records `loadedmetadata`, `canplay`, `playing` and `pause`,
the paused-to-playing-to-paused transition, a 0.2 second duration and enabled
controls. Teardown reaches `readyState=0` and `networkState=3`, removes the
`src` attribute, detaches the element and leaves zero probe nodes.

Chromium retains `currentSrc` as a resolved URL after this teardown. The
validator accepts that reflection only when the element is otherwise empty and
the URL path is exactly `/assets/metis-tone.wav`; it does not claim that
`currentSrc` is cleared. The browser media tests pass 9/9 and the combined
asset/runtime/distribution suite passes 98/98. This closes browser audio
playback controls only; video controls, native media providers and
cross-engine playback traces remain open under V06.

## Browser lifecycle evidence — 2026-09-07

After rebuilding the generated artifacts from the standalone lock at Moirai
`d879779247c8cfc5870f62f99a5364cbbf2d3c58`, the Codex in-app browser loaded
`http://127.0.0.1:8765/index.html` and exposed `Start host` and `Stop host`
controls in the accessibility tree. Clicking **Stop host** removed the form
and exposed the exact text `Metis browser host stopped.`; the inspected
1280×720 screenshot contained only the lifecycle controls and stopped message.
Clicking **Start host** restored the form with the default values, labelled
controls and idle status. Browser console warnings and errors were empty.

This trace demonstrates that the WASM host drops its Rust-owned listener
guards, clears the mounted DOM, and remounts fresh form state through the same
module. It is the disconnected lifecycle baseline; the authenticated bridge
trace below covers the service path.

<a id="browser-owned-lifecycle-evidence-2026-09-13"></a>
## Browser-owned lifecycle evidence — 2026-09-13

Metis revision `b963144aaa4e734b2b39ce3fa437ab20381689d8` publishes its
Rust-owned listener lifecycle on the mounted `#metis-app` root through
`data-metis-listener-count` and `data-metis-generation`. The visible status
line carries the same values so a host inspection and a user-facing capture
cannot disagree. **Stop host** clears the controls, reports zero listener
handles and advances the generation; **Start host** remounts the form with a
positive listener count and a strictly newer generation.

The dependency-free browser protocol runner now asserts those values in its
semantic snapshots and cleanup record. Its focused Python suite passed 20/20,
and the neutral full gate passed after this lifecycle change. The count covers
only Metis-owned listener guards returned by the Rust mount; provider-private browser
listeners remain outside the W3C surface and require configured provider
instrumentation before they can be claimed as evidence.

The generated page was also loaded in the Codex in-app browser at
`http://127.0.0.1:8092/index.html`. Its accessibility tree reported 31 listener
handles at generation 2. **Stop host** reported zero handles at generation 3,
and **Start host** remounted the complete workbench with 31 handles at
generation 4. The stopped-state screenshot showed the visible zero-handle
message; the remounted tree restored the form, pointer, file-drop, text and
result-explorer controls.

## Host authority and asset evidence — 2026-09-07

The `metis-core` host contract now parses canonical ASCII network origins,
rejects credentials/paths/wildcards/opaque schemes and invalid ports, canonicalizes
numeric ports including HTTP(S) defaults, and binds
one exact origin and window to a nonzero session principal. Seven core tests
cover positive authorization, origin/window/session substitutions, unbound
tokens and retargeted host signatures. `metis-backend` stores the trusted
context in each session and issues its fixed-width token with the host binding
as HMAC associated data; the default contained policy is `metis://native` and
window 1. Existing backend/IPC tests continue to cover one-handshake and
cross-session rejection.

The browser shell moved its CSS and module bootstrap to external same-origin
assets. Static asset tests verify that the document has no inline style or
module body, that its policy equals the `HostPolicy` source, that WASM is
permitted through `'wasm-unsafe-eval'`, and that the bootstrap blocks
cross-origin anchor navigation. The browser build rejects policy drift before
copying the page. The `frame-ancestors` directive requires a response header
from the native or service host; it is not an effective document-meta framing
control. The live service trace below supplies that host-side Origin check for
the loopback demonstrator.

This evidence establishes the local authority kernel, asset policy and its
consumer-side integration. It does not establish TLS endpoint policy, OS
permission isolation, post-drop allocation counts or cross-engine host parity.

## Live browser service evidence — 2026-09-07

The standalone lock resolves all Moirai packages to
`d879779247c8cfc5870f62f99a5364cbbf2d3c58`, including the bounded HTTP/WebSocket
service and the cancellation-wakeup fix. The focused command
`cargo nextest run --locked -p metis-backend -p metis-ipc -p metis-core`
passes 55/55; native all-targets Clippy for `metis-backend` and `metis-ipc`,
the WASM `metis-web` check and WASM-target Clippy pass. The browser build
command `python scripts/browser.py build` produces the same WASM loader used by
the trace.

For the runtime check, a Python static server served `output/browser` at
`http://127.0.0.1:8080/` and the one-connection `metis-app
--metis-browser-service` accepted `ws://127.0.0.1:8765/socket` with principal
`66666666666666666666666666666666`. The Codex in-app browser opened the page
with endpoint, process and principal query values at a 1280×720 CSS-pixel
viewport and device scale 1.25; the engine version was unavailable and browser
console warnings/errors were empty.

The accessibility trace observed `Authorized backend session ready`, submitted
the default values and received the backend result. It then changed weight to
`80`, concentration to `4` and dose to `0.75`, received the echoed values,
rejected weight `0` with `Backend rejected request [0x3001]`, stopped the host,
restarted it after the service exited to observe `ERR_TRANSPORT_BROKEN`, and
recovered after starting a new service session. The native loopback tests also
assert the exact response values (`0.54375` and `2.175`), verify that an
unauthorized Origin receives no `101 Switching Protocols` response, and reject
replayed sequences and a 65,561-byte WebSocket message through the same service
adapter.

This is runtime evidence for the Rust/WASM DOM host, Moirai transport,
pre-response Origin validation, target-surface discovery and bounded backend
session. It does not close post-drop JavaScript allocation, TLS,
accessibility/IME, cross-engine or native desktop/OS permission scenarios.

## Browser control evidence — 2026-09-07

The control model adds semantic HTML5 checkbox, radio, range and select inputs to the
same Rust/WASM workbench. `cargo nextest run --locked -p metis-web` passes
10/10, including a regression that applies visibility, display-unit, scale and
result-detail changes to a successful response without clearing that response. Native
warning-denied Clippy, the WASM-target check and WASM-target Clippy pass for
`metis-web`; `python scripts/browser.py build` regenerates the loader and WASM
from the standalone lock at Moirai
`d879779247c8cfc5870f62f99a5364cbbf2d3c58`.

In the authenticated service trace, the Codex in-app browser exposed the
semantic control names and values at a 1280×720 CSS-pixel viewport and device
scale 1.25; the engine version was unavailable. Pointer activation of **Drug
mass rate** selected the radio and changed the rendered metric to
`Drug mass rate: 2.175000 mg/hr` while retaining `Backend result received` and
the correlated event. Pointer activation of **Show remote events** changed the
event text to `Remote events: hidden by preference` while retaining the metric.
Two keyboard **Right** presses on **Result scale** changed its accessibility
value to `120`, updated `View options: ... scale 120%`, and left the visible
focus ring on the range. Selecting **Audit detail** changed the select value and
the result annotation to `Audit detail: sequence 4` while retaining
`Drug mass rate: 2.175000 mg/hr`. The browser console contained only expected
Moirai initialization entries and no warnings or errors.

The same trace verified the disabled-control lifecycle introduced by the
Moirai `WebElement::disabled`/`set_disabled` seam. Before the authenticated
handshake, the accessibility tree marked **Submit to authorized backend** as
disabled. The control became enabled when the bridge reported ready. With a
four-second response delay, submitting changed the status to **Request in
progress** and disabled the control; after the correlated response it became
enabled again and the metric was `Volume rate: 0.543750 mL/hr`. A disconnected
workbench rejected activation of its disabled submit control; the status and
accessibility tree stayed unchanged.

This closes the checkbox/radio/range/select and disabled-submit browser slices
with real pointer and keyboard demonstrations. Drag/drop policy,
multi-touch/pinch interpretation, IME, accessibility technology, cross-engine
parity, post-drop allocation and native-window input remain open under the
linked backlog items.

## Browser dialog evidence — 2026-09-07

The dialog increment consumes Moirai `WebElement::dialog_open`, `show_modal`,
`close_dialog` and `focus` from merged revision
`8f02b8b7de6cf6361b519bd79759d8508568fbdb`. `metis-web` passes 10/10 native
nextest tests, native warning-denied Clippy, the WASM-target check and
WASM-target Clippy; `python scripts/browser.py build` produces the generated
loader and WASM from that standalone lock.

The authenticated Codex in-app browser trace used the same 1280×720 CSS-pixel
viewport and device scale 1.25. **Session details** appeared as a semantic
dialog opener. Activating it opened the native HTML dialog; the provider-backed
open-state read returned the `open` attribute, and the accessibility tree
exposed **Authorized session details**, the ready status, the full capability
summary and **Close**. The captured modal screenshot showed the dialog backdrop,
the bounded panel and the visible focus ring on **Close**.

Activating **Close** called the Rust `close_dialog` seam. The browser `close`
event then called the provider `focus` seam, and the accessibility tree returned
to the workbench with focus on **Session details**. Pressing **Escape** closed
the modal through the browser's native cancel path; the dialog had no `open`
attribute afterward and focus again returned to the opener. The browser console
contained only expected Moirai initialization entries and no warnings or errors.

This closes the menu/dialog portion of `METIS-INPUT-001`. Drag/drop policy,
multi-touch/pinch interpretation, IME, accessibility technology, cross-engine
parity, post-drop allocation and native-window input remain open.

## Browser pointer-capture evidence — 2026-09-07

The pointer increment consumes Moirai `WebEvent::pointer_id` and the
`WebElement::set_pointer_capture`, `has_pointer_capture` and
`release_pointer_capture` seams from merged revision
`5a5e4b1540eff39bc3f082c6907f0c82fa14dcc8`. `metis-web` passes 10/10 native
nextest tests, native warning-denied Clippy, the WASM-target check and
WASM-target Clippy; `python scripts/browser.py build` produces the generated
loader and WASM from the updated standalone lock.

The Codex in-app browser trace used the generated page at a 1280×720 CSS-pixel
viewport and device scale 1.25, served from a separate loopback HTTP origin
without a backend bridge. The accessibility tree exposed the **Pointer
capture** heading and a group named **Pointer capture surface**. Activating
the surface delivered pointer ID `1`; Rust called `set_pointer_capture`, read
`has_pointer_capture` as true, and the `pointerup` listener called
`release_pointer_capture`. The status changed to `Pointer capture: released
(1)`, the browser tree retained the semantic surface, and the full-page
screenshot showed the pointer card beside the unchanged backend-result panel.
The same release path is registered for `pointercancel`, and a second active
pointer is rejected while the mounted surface owns its first identifier.

This closes the browser pointer-capture portion of `METIS-INPUT-001`. Drag/drop
policy, multi-touch/pinch interpretation, IME, accessibility technology,
cross-engine parity, post-drop allocation and native-window input remain open.

## Browser pointer-metadata evidence — 2026-09-07

The metadata increment consumes Moirai `WebEvent::pointer_metadata` and the
`PointerMetadata` value seam from merged revision
`a3c86cd183a18edc35db30f1d35e79fe80092df4`. `metis-web` passes 10/10 native
nextest tests, native warning-denied Clippy, the WASM-target check and
WASM-target Clippy; `python scripts/browser.py build` produces the generated
loader and WASM from the updated standalone lock.

The Codex in-app browser trace used the generated page at a 1280×720 CSS-pixel
viewport and device scale 1.25, served from a separate loopback HTTP origin
without a backend bridge. The accessibility tree exposed the **Pointer
capture** heading and named **Pointer capture surface** group. A normal click
ended with `Pointer capture: released (1) — mouse at (386, 519), button 0,
buttons 0, modifiers none, primary`. A Shift-click ended with
`mouse at (386, 540), button 0, buttons 0, modifiers Shift, primary`, proving
modifier state is read from the browser event. A right-click ended with
`mouse at (386, 540), button 2, buttons 0, modifiers none, primary`, proving
the changed-button value is input-sensitive. The full-page screenshot showed
the metadata status beside the unchanged backend-result panel.

Captured `pointermove` listeners render the same metadata record while the
surface owns the pointer, and `pointercancel` uses the same release path. This
closes the provider metadata portion of `METIS-INPUT-001`; drag/drop policy,
multi-touch/pinch interpretation, IME, accessibility technology, cross-engine
parity, post-drop allocation and native-window input remain open.

## Browser wheel metadata evidence — 2026-09-07

The wheel increment consumes Moirai `WebEvent::wheel_metadata` and the
`WheelMetadata` value seam from merged provider revision
`f634b3a802ec0355da22f111ed01067d2435c5cb`. `metis-web` passes 10/10 native
nextest tests, native warning-denied Clippy, the WASM-target check and
WASM-target Clippy; `python scripts/browser.py build` produces the generated
loader and WASM from the updated standalone lock.

The Codex in-app browser trace used the generated page at a 1280×720 CSS-pixel
viewport and device scale 1.25, served from a separate loopback HTTP origin
without a backend bridge. The accessibility tree retained the named **Pointer
capture surface** group and the semantic **Wheel** status. An upward scroll
action ended with `Wheel: delta (0.00, -129.60, 0.00) pixel at (386, 580),
modifiers none`; a rightward action ended with `Wheel: delta (426.40, 0.00,
0.00) pixel at (386, 580), modifiers none`. The status changed with the
scroll direction, proving that the deltas are input-sensitive, and the
full-page screenshot showed the wheel record beside the unchanged backend
result panel.

The scroll action is automation-generated browser input. The CUA surface does
not expose the browser event's hardware `isTrusted` flag, so this trace does
not claim physical-wheel or cross-engine parity. The provider's WASM
compile/clippy checks cover the browser binding; native provider nextest
remains 47/47. This closes the wheel metadata transport portion of
`METIS-INPUT-001`; the gesture policy is recorded below. Drag/drop,
multi-touch/pinch interpretation, IME, accessibility technology, cross-engine
parity, post-drop allocation and native-window input remain open.

## Browser gesture policy evidence — 2026-09-07

The gesture increment moves the pan/zoom state machine into the target-
independent `gesture_policy` module so its bounded behavior is tested on the
native target as well as compiled into WASM. `cargo nextest run --locked
--offline -p metis-web` passes 13/13 tests, including pointer ownership,
line/page normalization, zoom bounds and non-finite rejection. Native
warning-denied Clippy, the WASM-target check and WASM-target Clippy pass;
`python scripts/browser.py build` produces the generated loader and WASM from
the standalone lock.

The Codex in-app browser trace used
`http://127.0.0.1:8093/?cache=gesture-20260907` at a 1280×720 CSS-pixel
viewport and device scale 1.25, served from a loopback HTTP origin without a
backend bridge. An upward scroll at the pointer surface rendered
`Gesture: wheel pan; pan (0.0, -129.6) CSS px; zoom 100%`; a rightward scroll
then rendered `Gesture: wheel pan; pan (426.4, -129.6) CSS px; zoom 100%`.
Dragging from `(300, 590)` to `(420, 620)` after those scrolls rendered
`Gesture: release; pan (546.4, -99.6) CSS px; zoom 100%`. The screenshot showed
the translated content and the semantic gesture status beside the unchanged
backend result panel.

The trace is automation-generated. CUA does not expose the browser event's
hardware `isTrusted` flag, physical touch or IME injection, or another browser
engine, so it claims the observed Rust/WASM event flow and rendered transform
only. The native policy tests cover Ctrl-wheel zoom behavior and its 50–300%
bound; the live trace does not claim physical-input or cross-engine parity.

## Browser pinch gesture evidence — 2026-09-08

The pinch increment extends the Rust-owned capture and gesture policy to two
distinct pointer identifiers. A second pointer establishes a finite baseline;
centroid movement updates bounded pan and the distance ratio updates bounded
zoom. Duplicate and third-pointer presses are rejected, a zero-distance pair
waits for a valid baseline, and releasing either pointer clears the pinch
state. Commit `16e14afaf3ee8c993e840a06a539dfd3bb0ff5bc` carries this
implementation and documentation. `cargo nextest run -p metis-web --locked
--offline` passes 30/30;
native warning-denied Clippy, the WASM-target check and WASM-target Clippy
pass for the same package.

The generated browser workbench renders the pointer surface instruction for
one-pointer drag and two-pointer pinch. The policy's input-sensitive transform
is covered by native tests because the Codex in-app browser can inject mouse
and wheel actions but cannot provide trusted physical touch or expose the
browser `isTrusted` flag. The screenshot and source evidence therefore claim
the Rust/WASM policy and semantic surface only; physical touch and
cross-engine parity remain open.

## Browser file-drop evidence — 2026-09-08

This dated capture predates `METIS-DICOM-003`,
which removes the format-specific sample labels and decisions. It remains only
as historical provenance for the bounded handoff; current Metis uses the
generic **File drop** label and makes no format decision.

The file-drop consumer now captures Moirai `DropFiles` at merged revision
`5c8a9e8be32ad6beac14ed263c2f11c3663b87cb`. The provider bounds one event to 64
files, validates names/media types and owns each browser `File` handle without
exposing a filesystem path. Metis revalidates the copied metadata, retains a
bounded `Box<[FileDropEntry]>` for presentation and starts one cancellable task
for the accepted batch. Each file is read to its declared end through 64 KiB
continuations, with a 64 MiB per-file and 256 MiB batch budget. The captured
revision classified the first payload at a format marker; that decision was
removed by `METIS-DICOM-002`. Current Metis
exposes completed named bytes through one `FileDropBatch` handoff slot. Moirai
rejects any individual read larger than 1 MiB, and the consumer stays below
that provider bound.

The focused evidence against the updated standalone lock is:

```text
cargo nextest run --locked -p metis-web --profile default — 28/28 passed
cargo clippy --locked -p metis-web --all-targets -- -D warnings — passed
cargo check --locked -p metis-web --target wasm32-unknown-unknown — passed
cargo clippy --locked -p metis-web --target wasm32-unknown-unknown -- -D warnings — passed
```

The full repository gate passed against Metis commit
`eee0cd14bc8be102526b045ff46b4445a0314509`; every configured stage passed,
including the generated browser visual run.

The superseded policy tests covered empty names, NUL and oversized metadata,
empty and 65-file drops, the former format classification, UTF-8-safe display
truncation, payload budget edges, batch ownership, ownership-consuming
allocation preservation and bounded read-status transitions. The superseded
HTML5/CSS capture rendered the former format-specific card; current source
renders the generic **File drop** card and zone. CUA does not expose `isTrusted`,
cannot attach a local operating-system file to a synthetic browser event and
cannot establish the browser engine version, so this evidence does not claim a
trusted live byte read or DICOM opening. The handoff is ready for the RITK
adapter; full dataset parsing and study decoding remain RITK responsibilities.

The ownership increment adds `FileDropBatch::into_files` and
`FileDropPayload::into_parts`. The test records the collection and byte-buffer
addresses before and after the moves, then asserts the names, media type and
bytes; this is evidence of a move-only generic handoff, not evidence of a
format decode.

<a id="browser-file-selection-evidence--2026-09-12"></a>
## Browser file-selection evidence — 2026-09-12

Metis revision `8c105e1` adds a user-activated HTML5 file chooser beside the
drop zone. The chooser delegates its `change` event to Moirai's
`WebEvent::selected_files` at revision `3caa6c24`; both sources use the same
bounded byte reader. No browser path, filesystem authority or DICOM logic
crosses this boundary. RITK consumer revision `52f5c52fbe3b8df18f275159ba7d79bd2a57c9c0`
owns classification, decoding, geometry and the three viewer canvases.

The live Codex in-app browser run opened the packaged RITK WebAssembly module
and used an automation file chooser to select the saved public MRI-DIR CT
series from `test_data/3_head_ct_mridir/DICOM`. These are 409 real Part 10
files, not generated bytes and not private patient data. The observed DOM
states were:

```text
input: type=file, multiple=true, accept=.dcm,application/dicom
Drop status: accepted 409 file(s); 00000001.dcm (528502 bytes), 00000002.dcm (528502 bytes), 00000003.dcm (528496 bytes); ...
Byte access: read 216156416 bytes from 409 file(s)
ritk-snap-axial: 512x512, axis=0, count=409, frame=presented, load=ready, slice=204
ritk-snap-coronal: 512x409, axis=1, count=512, frame=presented, load=ready, slice=256
ritk-snap-sagittal: 512x409, axis=2, count=512, frame=presented, load=ready, slice=256
```

The live viewport was visually inspected and showed non-black CT anatomy in
all three planes. The committed [browser gallery capture](manual/images/browser-gallery.webp)
and [RITK orthogonal captures](https://github.com/ryancinsight/ritk/tree/main/docs/manual/images)
are the reviewable image baseline for this same public series; the trace's
source-neutral transfer is separate from RITK's pixel oracle. The chooser run
proves actual file-backed browser selection and rendering in the configured
in-app Chromium host. It does not claim physical file-manager drag input,
Firefox/WebKit behavior, provider-private listener/allocation counts, TLS,
accessibility technology support or native desktop packaging.

The same chooser path was rerun with the saved 94-file MRI-DIR T2 study from
`test_data/2_head_mri_t2/DICOM`. It accepted 94 files and read 49,807,236
bytes. RITK reported `ready`/`presented` for the axial frame at 512 × 512
(slice 47 of 94) and for the coronal and sagittal frames at 512 × 94 (slice
256 of 512); the live viewport showed non-black MRI anatomy. This second run
uses the same source-neutral handoff and keeps modality-specific interpretation
in RITK.

<a id="browser-mri-edge-evidence--2026-09-13"></a>
## Browser MRI Edge evidence — 2026-09-13

The saved public MRI-DIR T2 study was then replayed through the configured
`browser_drop.py` runner against Microsoft Edge 154.0.4258.12. The W3C session
delivered trusted file-backed `dragenter`, `dragover` and `drop` events; RITK
accepted all 94 files, read 49,807,236 bytes and presented the three
non-black canvases. The axial, coronal and sagittal RGBA hashes match the
consumer oracle, and the count, per-file byte and batch byte overflow probes
were rejected before reading. The driver session closed cleanly.

The [RITK Edge gallery capture](https://github.com/ryancinsight/ritk/blob/main/docs/manual/images/dicom-metis-real-browser-mri-edge-gallery.png?raw=true)
is the live browser viewport after the drop; the [RITK provenance record](https://github.com/ryancinsight/ritk/blob/main/docs/manual/images/dicom-metis-real-browser-mri-edge.json)
binds the images, canvas values, source revisions, transfer manifest, asset
hashes and cleanup result. This is consumer-owned DICOM evidence: Metis
interprets only the bounded file handoff and browser lifecycle, while RITK
owns scanning, decoding, geometry and clinical presentation.

The same live page's [component-state record](https://github.com/ryancinsight/ritk/blob/main/docs/manual/images/dicom-metis-real-browser-mri-components.json)
observes a mounted Métis root with 31 Rust-owned listener handles at generation
3, Dark theme selection, released pointer capture after a wheel gesture, idle
text composition and no authorized backend bridge. The component observations
are separate from the canvas pixel oracle and contain no patient identifiers or
DICOM metadata.

The run closes the configured Edge/Chromium file-backed workflow for this
study. Physical file-manager drag input, Firefox/WebKit, WebGPU, native file
dialogs and native process launch remain separate acceptance gates; the
application screenshot is a browser viewport and its RGBA oracle covers canvas
pixels only.

<a id="browser-mri-slice-control-evidence--2026-09-16"></a>
## Browser MRI slice-control evidence — 2026-09-16

The Metis gallery runner then exercised the native range controls against the
same saved 94-file MRI-DIR T2 study in Microsoft Edge. The trace completed 50
trusted slider actions and 18 invalid API probes across axial, coronal and
sagittal planes, observed generation-backed repaint and independent-plane
state, and restored the initial RGBA frame. It released all 24 diagnostic
listeners at teardown. The [RITK controls capture](https://github.com/ryancinsight/ritk/blob/main/docs/manual/images/dicom-metis-real-browser-mri-edge-controls.png?raw=true)
shows the actual anatomy and counters; the [RITK DICOM workflow manual](https://github.com/ryancinsight/ritk/blob/main/docs/manual/dicom-workflow.md)
records the study, pixel oracle and provenance.

This is consumer-owned DICOM evidence. RITK owns file scanning, decoding,
slice selection and clinical interpretation; Metis owns the HTML5 controls,
trusted input mapping and lifecycle cleanup. The trace does not establish
native file-dialog behavior, WebKit file reads, WebGPU rendering or allocator
and process-memory bounds.

The current responsive consumer replay is recorded in hosted run
[35681744137](https://github.com/ryancinsight/ritk/actions/runs/35681744137)
against RITK `37e28c0d541c50f845904543c202e8e055c4e093` and Metis
`3830fe7d3bf38c45de4258aeb8145b05c5f37436`. Chromium and Firefox accepted
the same 94-file, 49,807,236-byte study and rendered axial, coronal,
sagittal and display-only MIP panes through RITK's responsive layout. The
[RITK responsive workflow record](https://github.com/ryancinsight/ritk/blob/main/docs/manual/dicom-workflow.md)
is the provenance source; Metis remains responsible for the browser runtime
and lifecycle contract, while RITK owns DICOM interpretation. WebGPU adapter
availability, the Chromium window ROI lane and Safari's bounded whole-file
read remain explicit residuals in that run.

<a id="browser-file-chooser-matrix-contract--2026-09-15"></a>
## Browser file chooser matrix contract — 2026-09-15

`scripts/browser_drop.py` resolves the closed browser matrix through the shared
`BrowserEngine` contract and accepts a standard W3C file-input chooser for
Chromium, Firefox and WebKit. The chooser sends absolute local paths to the
driver; the browser performs the file read and emits a trusted `change` event.
The host runner records the engine, event source, per-file hashes, exact RITK
RGBA values, three sparse-file admission rejections and session teardown. The
existing Chromium CDP drag path remains explicit as `--input chromium`, and
manual file-manager input remains observation-only.

The dependency-free Python suite passes 140/140 tests, including the exact W3C
payload and path/count/value bounds and engine-name resolution. Hosted workflow
[34973438029](https://github.com/ryancinsight/ritk/actions/runs/34973438029)
exercised the saved 94-file MRI-DIR T2 study against the cross-engine chooser
with Metis `b374ca937ce6ddbcbce2fb55a0dd074a241ea956`, RITK
`67ed6db952414d7b611e57a8100deead0eba7e88` and Moirai
`2451a3155c44dcf76d5577e4eb8c08badde51a0a`. Chromium 152 and Firefox 155
accepted 49,807,236 bytes, matched all file hashes and the three RITK RGBA
canvas oracles, rejected the count, per-file and batch overflow probes,
validated trusted focused `=`/`-` cine-rate keydown/keyup traces with repeat
handling and frame-generation checks, and closed their sessions cleanly. The
actual galleries and per-engine provenance are recorded in [RITK's evidence
directory](https://github.com/ryancinsight/ritk/tree/main/docs/manual/images).

Safari 26.6.2 accepted all 94 chooser paths and closed its session, but the
first 529,864-byte `File.arrayBuffer()` read failed with
`Byte access: host rejected the selected file`. The isolated controls in the
same run report `NotReadableError` for the original file, bounded slice and
`FileReader`, and `TypeError` for the blob-URL stream. Safari therefore has no
DICOM pixel or keyboard claim; the WebKit file-backed read remains open. The
host independently verified the selected file digest and captured WebKit
WebContent `file-read-data`/`file-issue-extension` plus Networking
`file-read-data` denials. This is a host/provider boundary failure, not
evidence that the chooser or RITK decoding succeeded on Safari. Physical
file-manager input, native dialogs/processes, WebGPU and provider-private
resource observations remain separate acceptance gates.

The native Windows folder-selection consumer is also exercised in RITK PR
[#392](https://github.com/ryancinsight/ritk/pull/392), merged at `3f46a08bf`.
Moirai's bounded picker returns only the selected folder to the Métis host;
RITK scans and decodes the saved MRI-DIR T2 study and presents the three actual
planes in the existing window. The reviewed [picker capture](../../ritk/docs/manual/images/dicom-metis-picker-mri-window.jpg)
and [MRI provenance](../../ritk/docs/manual/images/dicom-metis-real-mri.json)
bind the image and executable to the public study. Cancel and unreadable-study
paths preserve the previous frame or return a typed error; this evidence does
not add DICOM logic to Metis.

Focused verification for the code revision passed:

```text
cargo fmt --all -- --check — passed
cargo nextest run --offline -p metis-web --profile default — 38/38 passed
cargo clippy --offline -p metis-web --all-targets -- -D warnings — passed
cargo clippy --offline -p metis-web --target wasm32-unknown-unknown --all-targets -- -D warnings — passed
cargo build --offline -p metis-web --target wasm32-unknown-unknown --release — passed
cargo build --offline -p ritk-snap --lib --target wasm32-unknown-unknown --release — passed
```

The local stack overlay was active for the cross-repository package build, so
the generated lockfile edits were restored after each offline command. The
standalone locked workflow remains the CI and release gate.

The full locked verifier for this increment passes all stages on Windows with
171 resolved packages. The intentional `capture-failure` probe exits 1 with
`PermissionDenied` and is accepted; no unexpected stage fails. The visual
comparison passes all seven captures, three mutation probes and the image
asset check with zero pixel or semantic differences. That report's source-bound
fingerprint is `493526c2f95221e40d5c9014ed2f94f796700dee1f407448fdbd2ee725cb1d1a`;
the current gate retains it as provenance while comparing output against the
schema-2 semantic and image baselines.

## Browser text and composition evidence — 2026-09-08

The text increment consumes Moirai's merged browser text contract at
`0862716265d657b8069d5a47fd1e77ae26ddd006`. `moirai-pal` bounds browser text,
event data, input-operation names and composition locales before copying them
into owned values; selection snapshots retain UTF-16 code-unit offsets and a
direction enum. `metis-web` keeps its own bounded `TextState`, validates
selection ranges against the current value and rejects offsets inside a
UTF-16 surrogate pair or Unicode extended grapheme cluster using the
`unicode-segmentation` UAX #29 implementation, and handles `input`, `select`,
`compositionstart`, `compositionupdate`, `compositionend` and
`compositioncancel` through Rust-owned listener guards.

The 2026-09-16 grapheme increment extends the Rust policy to reject split
extended-grapheme selections without mutating `TextState`; cluster-boundary
selections remain valid. The focused commands against the updated standalone
lock are:

```text
cargo nextest run --locked -p metis-web — 44/44 passed
cargo clippy --locked -p metis-web --all-targets -- -D warnings — passed
cargo check --locked -p metis-web --target wasm32-unknown-unknown — passed
cargo clippy --locked -p metis-web --target wasm32-unknown-unknown -- -D warnings — passed
python -m unittest discover -s scripts/tests — passed
python scripts/browser.py build — passed
```

The native policy suite covers an accented character and emoji UTF-16 span,
scalar and extended-grapheme boundary rejection, selection ordering and bounds,
forward/backward/unknown direction labels, input metadata rejection without
state mutation, composition start/update/commit/cancellation and the closed
navigation-key set. The generated page renders a labelled textarea, separate
text/composition/selection status regions, a bounded value preview and
selection/composition data attributes. The 2026-09-17 listener increment also
records post-default navigation selections and validates them before rendering
the navigation status. A CUA trace can inspect those semantic nodes and the
focus ring; it cannot synthesize a trusted operating-system IME or expose the
browser `isTrusted` flag. Bidi shaping, line metrics, fallback-font metrics,
trusted clipboard contents/permissions, assistive technology and native IME
evidence remain open under `METIS-TEXT-001` and `METIS-A11Y-001`; the explicit
bounded browser controls are covered below.

The 2026-09-08 CUA trace opened
`http://127.0.0.1:8095/?cache=text-clean-20260908` at 1280×720 CSS pixels and
device scale 1.25. The initial accessibility tree and inspected screenshot
showed `Résumé — 東京 / 影像` with a `16`-unit caret. Browser `typeText` input
appended ` typedX`; the observed value became `Résumé — 東京 / 影像 typedX`,
`text-status` reported `Text: input insertText applied; data X`, and
`selection-status` reported a `23`-unit forward caret. This validates ordinary
browser input and Rust/WASM state updates; it does not claim native IME,
trusted hardware input, or cross-engine behavior.

## Browser text navigation evidence — 2026-09-17

The navigation increment keeps the browser's default editing action and adds a
Rust-owned `keyup` observation for `ArrowLeft`, `ArrowRight`, `ArrowUp`,
`ArrowDown`, `Home`, `End`, `PageUp` and `PageDown`. The listener reads the
post-default UTF-16 selection through Moirai, rejects scalar or extended-
grapheme splits without mutating `TextState`, and renders the key, selection
coordinates and `data-text-state="navigated"` marker.

Focused checks against the standalone lock on the pinned toolchain passed:

```text
cargo nextest run --locked --offline -p metis-web --profile ci — 47/47 passed
cargo clippy --locked --offline -p metis-web --all-targets -- -D warnings — passed
cargo check --locked --offline -p metis-web --target wasm32-unknown-unknown — passed
cargo clippy --locked --offline -p metis-web --target wasm32-unknown-unknown -- -D warnings — passed
python -m unittest scripts.tests.test_browser_assets — 13/13 passed
```

The listener does not call `prevent_default`; navigation remains browser-native
and the Rust state records the resulting selection. No bidi shaping, line
geometry, trusted clipboard contents/permissions, native IME or
assistive-technology claim follows from this policy or these focused checks.

An interactive CUA smoke on 2026-09-17 opened the generated workbench at
`http://127.0.0.1:8095/?cache=text-navigation-20260917` in a `1280×720` CSS
viewport at device scale `1.25`. **Clinical note** accepted **End** followed by
**ArrowLeft**; the seeded value remained `Résumé — 東京 / 影像`, the caret moved
from offset `16` to `15`, the visible status became
`Text: keyboard ArrowLeft moved selection`, and the focused textarea exposed
`data-text-state="navigated"`. The screenshot showed the textarea, focus ring,
status and selection line. This is local Chromium presentation evidence only;
it does not establish bidi, line-metric, trusted IME or assistive-technology
behavior.

<a id="browser-text-geometry-evidence--2026-09-17"></a>
## Browser text geometry evidence — 2026-09-17

The format-neutral browser runner now accepts `--text-geometry-probe` for the
workbench scenario. It creates a detached same-origin element using the
**Clinical note** textarea's computed font, direction, writing mode, padding
and bounded width, then measures a fixed mixed-script Unicode specimen with
`Intl.Segmenter` grapheme boundaries and `Range.getClientRects()` line and
cluster rectangles. The validator checks UTF-16 length, contiguous grapheme
boundaries, finite rectangles, positive line heights, ordered line tops,
finite visual cluster bounds with valid line assignments, a complete
`visual_order` grapheme-start permutation, and the live textarea's bounded
selection and scroll metrics. The element is removed before the trace
continues; the application value and visual baseline are unchanged.

The 2026-09-18 local Microsoft Edge run used the exact command below at source
revision `6a708eeb311364d8b72a68322acfeccc5d3a9d7f` and returned
`status: passed` with five geometry samples. Each sample contained
27 visual clusters; the initial sample recorded the bidi order
`0,2,3,4,5,6,7,11,10,9,8,12,13,18,19,20,21,22,23,24,25,26,27,28,29,30,31`.
The generated JSON trace is `output/browser/runtime/edge-text-bidi-20260918.json`
and its first PNG is 1875 × 1903 pixels with SHA-256
`9880b1381aa2eb9b457e6e6d3efdca450ec8a0cc4393def7fd9189b891602ae7`.

The lifecycle runner now records `metrics.text_geometry_stability` after the
second observation. It rejects a change in fixture, UTF-16 grapheme
boundaries, visual order, line count, direction, writing mode or the requested
and computed font-chain contract across stop/remount cycles. Numeric rectangles
and widths remain host measurements for each observation; this invariant does
not claim exact cross-engine or native equality.

```text
python scripts/browser_runtime.py --engine chromium --browser-name MicrosoftEdge --driver-url http://127.0.0.1:9517 --serve-dir output/browser --text-geometry-probe --lifecycle-cycles 4 --output output/browser/runtime/edge-text-bidi-20260918.json
```

The focused dependency-free checks are:

```text
python -m unittest scripts.tests.test_browser_text_geometry — 7/7 passed
python -m unittest scripts.tests.test_browser_text_stability — 6/6 passed
python -m unittest scripts.tests.test_browser_runtime.BrowserRuntimeTests.test_cli_rejects_text_geometry_probe_on_canvas_scenario — passed
python -m py_compile scripts/browser_text_geometry.py scripts/browser_text_stability.py scripts/browser_runtime.py scripts/browser_runtime_cli.py — passed
```

The 2026-09-18 font-metric increment extends the same detached probe with a
bounded `CanvasRenderingContext2D.measureText()` record. A local Microsoft Edge
trace at source revision `b98f5881b3a528100e032e17892120f246bdf10a` returned
`status: passed` and five geometry samples. Each sample reported the effective
font `16px system-ui, sans-serif`, `fonts_status: loaded` and
`fonts_check: true`; the fixed sample widths were Latin `18`, combining mark
`10`, CJK `32`, Hebrew `37` and joined emoji `22` CSS pixels. The trace is
`output/browser/runtime/edge-text-font-20260918.json` (SHA-256
`32b487ea0ebd4e000c5b35b4ef70f75e04bf478027ada1754458d25590cc1283`). The
focused geometry/runtime suite passes 69/69 and rejects an oversized width and
an out-of-order sample list. The measurement exposes the host's effective font
string and loading check; it does not identify fallback-face selection or prove
native, cross-engine or assistive-technology parity.

The fallback-chain increment (landed as `44e9130`, PR
[#238](https://github.com/ryancinsight/metis/pull/238)) adds three detached
samples for the requested `system-ui`, `sans-serif` and `monospace` families.
The Edge 154.0.4258.12 trace at device scale 1.25 is
`output/browser/runtime/edge-text-fallback-20260918.json` with SHA-256
`a4dab6a5e134ce0495115f9d600dfb9e05fc2fd54a0a6bc5e734f8dd091800d9`, bound to
revision `92064d65542c9a686e2c5d7d306af0ddb704b915`, and contains three
observations (`initial`, `remounted`, `remounted-cycle-2`). All samples report
`fonts_status: loaded` and `fonts_check: true`; their widths/heights are
`132.8/46.4`, `132.0/44.0` and `136.0/44.0` CSS pixels in requested order.
Because the trace is git-ignored host state, the artifact cited here is a
re-capture of the same command on this host: the original capture was taken
inside the ephemeral `feat/text-fallback-fonts` worktree and did not survive
that worktree's removal. The validator requires the exact chain, finite
positive bounds and detached probe cleanup. This records fallback-chain
admission and host metrics; browser APIs still do not identify the selected
system fallback face or establish native/cross-engine font parity.

The scheduled Chromium, Firefox and WebKit workbench matrix invokes this probe
alongside the existing lifecycle and accessibility checks. A missing
`Intl.Segmenter` is retained as an explicit unavailable measurement. This is
host layout and font-metric evidence for the HTML5/CSS surface, not a claim
about native IME, selected fallback-face identity, clipboard permissions, assistive
technology or cross-engine pixel identity; those requirements remain open under
`METIS-TEXT-001` and `METIS-A11Y-001`.

The matrix then downloads the three schema-1 traces and runs
`scripts/browser_text_cross_engine.py`. The comparator requires all configured
engines to provide passed text-geometry traces and compares the fixture,
UTF-16 length and grapheme boundaries, visual-order permutation, line count,
direction and writing mode. Host rectangles, numeric widths and selected
fallback-face identity remain per-engine measurements. An unavailable engine or
semantic mismatch fails the comparison with its explicit reason rather than
being treated as parity.

The geometry probe derives visual bounds and line assignment from the
non-zero-width fragments, choosing the fragment with the greatest `top`
coordinate. If every fragment is zero-width, it uses all fragments. This
handles browser differences in how a `Range` reports a newline or a grapheme
at a wrapped-line boundary while preserving the complete grapheme permutation
and keeping rectangle measurements per-engine.
Hosted manual run [35368255350](https://github.com/ryancinsight/metis/actions/runs/35368255350)
passed Chromium, Firefox, WebKit and the cross-engine comparator from the
geometry correction. Its `metis-browser-text-cross-engine-35368255350`
artifact records five observations per engine and the shared semantic contract:
the mixed-script fixture, UTF-16 length `32`, grapheme boundaries, visual order
`0,2,3,4,5,6,7,11,10,9,8,12,13,18,19,20,21,22,23,24,25,26,27,28,29,30,31`,
two lines, `ltr` direction and `horizontal-tb` writing mode. The runtime
artifacts are rooted at the paths passed to the comparator, so this is a
complete three-engine semantic result rather than a partial download.

## Browser text input-operation evidence — 2026-09-17

The input listener now classifies the browser's bounded `InputEvent.inputType`
after the host applies its default edit. The mapping follows the W3C [Input
Events] vocabulary: quotation paste, line and word deletion, drag deletion and
transpose insertion join the existing edit, delete and paste categories.
`insertFromPaste`, `deleteByCut`, `historyUndo` and `historyRedo` render semantic
paste, cut, undo and redo statuses while retaining the raw operation name;
ordinary and composition input retain their existing status contract. The Rust
policy validates the resulting value and UTF-16 selection before rendering;
native keyboard history remains browser-owned, while the explicit bounded
clipboard controls use the Moirai provider described below.

[Input Events]: https://w3c.github.io/input-events/

Focused checks against the standalone lock on the pinned toolchain passed:

```text
cargo nextest run --locked --offline -p metis-web --profile ci — 49/49 passed
cargo clippy --locked --offline -p metis-web --all-targets -- -D warnings — passed
cargo check --locked --offline -p metis-web --target wasm32-unknown-unknown — passed
cargo clippy --locked --offline -p metis-web --target wasm32-unknown-unknown -- -D warnings — passed
python -m unittest scripts.tests.test_browser_assets — 13/13 passed
```

The policy tests cover edit, delete, composition, unknown, paste, cut, undo
and redo classifications. A value-sensitive sequence changes `before` to
`after`, applies `historyUndo` and `historyRedo`, then applies paste and cut;
each value, selection and status is asserted. Unknown operation names remain
ordinary input rather than being rejected, preserving forward compatibility
with browser additions.

An interactive CUA smoke on 2026-09-17 opened the generated workbench at
`http://127.0.0.1:8095/?cache=text-input-operations-20260917` in a `1280×720`
CSS viewport at device scale `1.25`. **Clinical note** accepted a browser-native
` X` edit, then **Control+Z** restored the seeded value
`Résumé — 東京 / 影像`; the visible status became
`Text: input undo (historyUndo) applied; data none`, the preview matched the
restored value and the selection was a forward caret at UTF-16 offset `17`.
The screenshot showed the focused textarea, focus ring, restored value and
operation status. **Control+Shift+Z** then restored the edited value and exposed
`Text: input redo (historyRedo) applied; data none`. This is local Chromium
evidence of the host's native history events and Metis value validation; it
does not claim trusted clipboard contents or permissions, cross-engine parity,
bidi/line metrics, native IME or assistive-technology behavior.

## Browser clipboard controls evidence — 2026-09-19

The workbench now exposes **Read browser clipboard** and **Copy note to
clipboard** in the text card. The standalone lock pins Moirai at merged
revision `88f837ea90c694c5c0b62793fe1edb02b39bdddc`. Its secure-context
provider creates the
browser promise synchronously inside the trusted click callback, bounds text to
1 MiB and returns an explicit unsupported, permission or activation error. The
read path validates the returned value through `TextState`, updates the
textarea and moves the UTF-16 caret to the accepted end; the write path reports
the bounded UTF-8 byte count after the browser confirms the promise. Rust owns
the status state and listener/task lifetime, and stale generations cannot update
the remounted page.

The focused Metis checks against the standalone lock passed:

```text
cargo nextest run --locked --offline -p metis-web --profile default — 50/50 passed
cargo clippy --locked --offline -p metis-web --all-targets -- -D warnings — passed
cargo check --locked --offline -p metis-web --target wasm32-unknown-unknown — passed
cargo clippy --locked --offline -p metis-web --target wasm32-unknown-unknown --lib -- -D warnings — passed
python -m unittest scripts.tests.test_browser_assets — 15/15 passed
```

The dependency-free Python suite passes 313/313 tests with one intentional
skip. The asset contract checks the button and status IDs, the bounded provider
calls, generation guards and task cleanup. A browser capture can show the real
HTML controls and status transitions; it cannot grant trusted OS clipboard
permissions or establish that the selected contents came from a trusted host.
RITK remains the owner of DICOM parsing and presentation, so this evidence does
not move patient-data handling into Metis.

The exact full verifier at revision `55b7eaa66d2cef6db7270f3f87678f16eb6b6d5e`
passed all 26 stages against lock SHA
`075a0cf9295d2d12568374de23187028eea25c8a4cdfd40b655f663105bca5c9` and source
SHA `aff016d81f8957b564fed7352962037accf1c7bddb9517318f3969d29f7364e8`.
The expected negative capture exited 1 with `PermissionDenied`; the seven
visual captures had zero changed pixels and empty semantic diffs. Updating the
dependency-bound fixture produced `captures.json` digest
`94706c8f2b8d18dca2e78416db9cbf890cf46420d3eb1c03c6ef48b799dd18e7`.

## Browser responsive-layout evidence — 2026-09-08

The browser stylesheet now constrains the page to `width: 100%` with a
`960px` bound, uses `minmax(0, 1fr)` columns above the `700px` breakpoint, and
stacks the form and options below that breakpoint. Shared box sizing, zero
minimum grid items and `overflow-wrap: anywhere` keep long status and clinical
strings inside their cards. Option rows and the result-scale slider use a
`44px` CSS hit target. The static browser contract suite checks the responsive
declarations.

Playwright 1.56.1 driving Chromium 141.0.7390.37 with classic scrollbars
captured the generated page at `360×640`, `800×600` and `1440×900` CSS pixels
with device scale `1`, after the stylesheet moved to single-declaration
`light-dark()` tokens. The runtime manifest and JPEG captures are committed
under `docs/manual/images/browser-layout-*`; its source hash binds the
measurements to `examples/browser/styles.css`. The narrow capture resolves to
one `313px` grid column; the fixture resolves to two `348.5px` columns; the
wide capture resolves to two `436px` columns. The earlier capture engine
reported `312.8px` and `348.4px`; the difference is sub-pixel rounding across
engines, not a layout change. All three have no horizontal overflow and every
required card or target ends inside the viewport. The full Metis gate passes on
the delivered revision.

The browser runner now accepts a bounded `--device-scale` value from `0.5` to
`4` and records the requested scale, effective `devicePixelRatio`, and CSS
viewport in every workbench, canvas, fragment, and file-drop trace. Chromium
and Edge use their native launch options; Firefox uses
`layout.css.devPixelsPerPx`; WebKit rejects non-1 overrides. A configured
engine endpoint is still required for live scale-2 screenshots. Physical
monitor transitions and platform fractional-scale cases remain V04/V05 host
evidence.

The protocol suite covers fixed-point parsing, engine-specific capability
payloads, effective-scale matching, malformed probe responses and the explicit
WebKit rejection. This proves the host contract and fail-closed behavior; it
does not substitute for an engine screenshot.

## Hosted browser device-scale evidence — 2026-09-13

Manual dispatch `34770298938` ran the current Metis revision
`f9cc81f0bf2e5b2868fa913832b470d42f8e5342` through the configured browser
matrix. Chromium 152.0.7977.82 and Firefox 155.0 both accepted requested scale
`2` and reported effective `devicePixelRatio` `2`; their CSS viewports were
`620×237` and `576×276`, with 1240×474 and 1152×552 screenshot pixels. Safari
26.6.2 accepted the scale-`1` control. All three browser jobs passed the two
input changes, four stop/remount cycles, zero stopped listener handles, 31
remounted listener handles, zero pending requests and session closure. The
sanitized [provenance record](manual/images/metis-browser-device-scale.json)
binds the artifact IDs and SHA-256 values for the inspected PNGs. This is
browser-host evidence for Metis layout and lifecycle behavior; RITK remains the
owner of DICOM decoding and clinical image semantics.

## Software style diagnostic evidence — 2026-09-09

`metis-ui-lang` now rejects `justify-content`, `align-items`, `min-width`,
`min-height`, `border-radius` and `font-weight` declarations because the
software renderer has no layout or paint semantics for them. The parser returns
`ERR_INVALID_CSS_STYLE` with the property name, and layout applies the same
check to programmatically constructed DOMs before emitting a display list. The
presentation fixture was migrated to the admitted subset, preserving its
software-rendered geometry and pixels. Focused strict Clippy and nextest cover
the parser and programmatic-layout paths; the full local gate is the acceptance
oracle for the synchronized documentation and visual fixtures.

## Browser accessibility presentation evidence — 2026-09-08

The capture below predates `METIS-DICOM-003`;
the current source names the same semantic group **File drop zone**.

The browser asset contract now checks semantic group names, polite atomic live
regions, dynamic `aria-busy` wiring for form/result loading, non-positive focus
order and the responsive presentation preferences.
The stylesheet honors `prefers-reduced-motion: reduce` by removing scroll and
transition motion, and `forced-colors: active` by mapping surfaces, controls
and focus outlines to system colors. The keyboard order follows the active
document path from **Session details** through the form, view options, pointer
surface, File drop zone and clinical note; the closed dialog remains outside
that path.

The focused native suite and full Metis gate pass on the committed revision.
The Rust view sets `aria-busy` on the form, primary status, result status and
result explorer from the same pending/loading states that drive the visible
messages, so assistive technology receives the same lifecycle as the visual
surface.
The available CUA browser can inspect the semantic tree and visible focus ring
at 1280×720 CSS pixels and device scale 1.25. It cannot change the browser's
reduced-motion or forced-colors media preferences, expose spoken screen-reader
output, or provide an operating-system accessibility bridge. The W3C runner's
`--accessibility-probe` records observed media flags, focus order, viewport
scale and bounded element geometry when a configured driver is available;
host-specific preference enablement, supported screen-reader traversal and
native host accessibility remain open under `METIS-A11Y-001`.

The host-neutral semantic projection also admits command-surface landmarks:
`navigation`/`nav`, `complementary`/`aside`, `toolbar`, `menu` and `menuitem`.
Menu items expose the typed `Activate` action, while hidden descendants and
disabled items are removed from focus and action sets. Native and browser hosts
can translate the same tree without a JavaScript command-state store. The
Windows native path consumes the matching Moirai PAL role contract from PR
[#432](https://github.com/ryancinsight/Moirai/pull/432) at merge
`0e2e1bbb2d81e16dd9c694ba46a9e9710e034417`. This increment proves
the projection and its value-semantic tests, not spoken screen-reader output
on every operating system.

The browser workbench now instantiates the same contract with a Rust-owned
command toolbar and dropdown. `command-menu-toggle` controls the
`command-menu` landmark, whose three `menuitem` actions focus the patient
reference or apply validated dark/system themes; `Escape` closes the menu and
returns focus to the trigger. `view::render` is the only DOM presentation
path for `aria-expanded`, `aria-hidden`, `data-command-menu-open` and the
command live status. The focused browser asset contract checks these exact
landmarks, IDs and focus order, while the WASM `metis-web` check and strict
Clippy gate compile the listener path. This is static and compile-time
evidence for the browser command surface; no native tray, notification,
global-shortcut or spoken screen-reader claim is attached to it.

The Windows software-rendered role now mounts the same navigation, toolbar,
menu and menu-item contract in `CLINICAL_SCREEN_XML`. Its typed
`metis_frontend::ApplicationCommand` state controls the `aria-expanded` and
`aria-hidden` projection, keeps hidden menu descendants out of the native
semantic action set, applies the dark/system palette and focuses the authored
patient reference. Pointer activation, AccessKit `Activate`, and Escape-first
menu dismissal are covered by the focused native suite (38/38); the changed
semantic capture is schema 1 with 34 elements and SHA-256
`0bb048549b94aabfda01c34d1c1239a35b797e67640b1b690fd2a21889bc4bd1`. This is
native component and event evidence; installed screen-reader speech, tray,
notifications, global shortcuts and other OS integrations remain open.

The fresh CUA trace started from **Start host**, advanced to **Stop host** and
**Session details**, then traversed **Patient reference**, **Weight (kg)**,
**Drug concentration (mg/mL)**, **Target dose (mcg/kg/min)**, **Show remote
events**, **Volume rate**, **Result scale**, **Result detail**, **Pointer
capture surface**, **File drop zone** and **Clinical note**. The disabled
submit control and the unselected radio option were correctly skipped by the
browser's tab sequence. Refocusing **Clinical note** produced the visible
yellow focus outline in the inspected screenshot. This is one-engine browser
evidence; it does not establish screen-reader speech, forced-colors rendering
or native host integration.

The service-backed CUA trace used the real loopback service with
`--response-delay-ms 4000`. Immediately after activating **Submit to authorized
backend**, the accessibility tree announced **Request in progress** and all
four busy targets (`metis-status`, `metis-form`, `result-state` and
`explorer-table`) returned `aria-busy="true"`; the button was disabled. After
the delayed response, those attributes returned to `"false"`, the tree
announced **Backend result received**, and the retained result row appeared
with the enabled submit control. This is one-engine lifecycle evidence from
the Rust view and real backend exchange; it does not establish spoken
screen-reader output or a native accessibility bridge.

The `--accessibility-probe` now records a second metric,
`metrics.accessibility_native_tree`, when the configured driver is Chromium or
Microsoft Edge. It calls the vendor WebDriver CDP endpoint
`Accessibility.getFullAXTree` at depth eight, bounds the response by bytes, and
checks the visible
role set (`main`, `form`, `button`, `textbox`, `table`) plus the required
workbench names (**Submit to authorized backend**, **Choose files**, **Clinical
note** and **Result explorer**). Firefox and WebKit carry an explicit `unavailable` record because
their configured drivers do not expose that endpoint. This is browser
accessibility-tree evidence; it does not establish spoken output, host
preference enablement or an operating-system accessibility bridge. The depth
bound retains every required workbench role/name while excluding deep text
descendants from the semantic count; ignored descendants remain inside the
byte-bounded response for validation.

## Browser theme and starter asset evidence — 2026-09-08

The browser host now exposes four Rust-owned modes: system preference, light,
dark and high contrast. Rendering writes the selected value to the document
body and application root; the external stylesheet maps it to semantic
`--metis-*` variables. The header and favicon use the local
`examples/browser/assets/metis-mark.png`; the browser build also copies the
multi-resolution `metis-mark.ico` required by native packaging.

The focused `metis-web` unit suite and `scripts.tests.test_browser_assets` pass
for the working tree. The complete `python scripts/verify.py` gate also passed
with 155 resolved packages, including the WASM build, strict Clippy, debug and
release nextest suites, docs and visual baselines. The manual contains the
starter mark and the exact mode-by-mode capture procedure. A 2026-09-08 CUA
trace at 1280×720 CSS pixels
and device scale 1.25 selected light, high-contrast and dark explicitly; each
accessibility snapshot reported the matching mode and the inspected screenshots
showed the expected palette with the unchanged local mark. A DOM read after
dark selection found `data-metis-theme="dark"` on both the body and
`#metis-app`, dark page/text colors and a loaded mark. This is one-engine
explicit-mode evidence; system media preference, forced-colors and the V04
viewport/scale matrix remain open. Native packaging additionally validates the
ICO header, PNG chunk CRCs, dimensions and non-overlapping ranges, then stores
the stream in `Icon` and references it from `Shortcut.Icon_`; the focused CLI
suite and distribution workflow cover those rows.

## Native icon asset evidence — 2026-09-08

The following records the original installer wiring. The
[current Windows workflow](manual/windows-identity.md#verify-on-windows)
supersedes the shortcut override and verifies the executable resources.

`examples/browser/assets/metis-mark.ico` is a local seven-entry PNG-in-ICO
asset generated from the project mark. Entries cover 16×16, 24×24, 32×32,
48×48, 64×64, 128×128 and 256×256 resolutions. `metis-cli` reads at most the
1 MiB icon budget, rejects invalid ICO headers, table/range overlap, truncated
PNG chunks, CRC mismatches and declared/decoded dimension mismatches, and only
then persists an MSI package. The package test reads `Icon.Name = MetisIcon`
and `Shortcut.Icon_ = MetisIcon`; the portable inventory includes
`assets/metis-mark.ico` as an explicit resource. Windows shell rendering is
exercised when `python scripts/verify.py --install` is run on Windows x64. The
install probe reads the real `.lnk` through `WScript.Shell` and requires its
`IconLocation` to end in the cached `MetisIcon,0` reference; the 2026-09-08
run produced `...\\MetisIcon,0` and then removed the exact test ProductCode.

## Software raster and vector presentation evidence — 2026-09-13

`metis-ui-lang` now exposes a bounded `RasterImage` and `ImagePlacement` display
command. Construction rejects empty, oversized and mismatched row-major RGBA
storage; placement rejects empty or out-of-bounds source crops and nonpositive
destinations. Rendering clips the destination before iterating, maps pixels with
nearest-neighbor sampling and composites source-over alpha into the existing
framebuffer without allocating in the draw loop.

The same display list admits one-pixel line segments and bounded polyline
strokes. Widened integer clipping runs before Bresenham traversal, while the
width-aware path clips its miter envelope and classifies each visible pixel
once. Butt, square and round caps plus miter, bevel and round joins preserve
the existing source-over rule without repeated alpha blending. The image
example draws identity, clockwise quarter-turn and normalized affine shear
placements from one shared 3×2 source, then frames the first two with
round/round and square/bevel polylines; the regenerated SVG below is the
inspected output of that combined path.

The focused `metis-ui-lang` suite covers exact asymmetric scaling, off-screen
clipping, painter order, alpha-over-background, all five pixel-grid orientation
transforms, affine identity/reflection/scaling and invalid-matrix rejection,
plus the stroke command's style/point bounds. The bounded
`examples/image.rs` workflow
renders a 3×2 fixture into a 240×180 surface, asserts eighteen source-color
positions across the identity, rotated and affine placements plus the untouched
background, and writes `output/image-placement.svg` plus
`output/image-placement.bmp`. The SVG
generated by that run is committed as the [manual image artifact](manual/images/image-placement.png)
and was inspected through the BMP rendering; it is derived from the example,
not hand-authored. This closes the software raster image, discrete
pixel-grid-orientation, normalized affine placement and bounded stroke subset
of V06. Browser and native format decoding, clinical orientation metadata,
font/media lifecycles and GPU vector paths remain open.

## Browser stale-response evidence — 2026-09-07

The service conformance host now accepts `--response-delay-ms` with a bounded
1–30,000 millisecond value. The delay is implemented by Moirai's asynchronous
timer in `AsyncIpcServer` and applies only to a successful clinical response;
handshake, rejection and event frames remain immediate. The probe was run at
revision `a8cc67c` with the standalone lock resolving Moirai to
`d879779247c8cfc5870f62f99a5364cbbf2d3c58`:

```text
cargo run --locked -p metis-app -- --metis-browser-service http://127.0.0.1:8080 8765 66666666666666666666666666666666 --response-delay-ms 4000
```

The Codex in-app browser used the configured workbench URL at a 1280×720
CSS-pixel viewport and device scale 1.25; its engine version was unavailable.
After observing `Authorized backend session ready`, the trace activated
`Submit to authorized backend` and observed `Request in progress`, then
activated `Stop host` before the four-second response deadline. The stopped DOM
contained only `Metis browser host stopped.`. It then activated `Start host`
while the old response was pending. The new generation rendered
`Backend unavailable [ERR_TRANSPORT_BROKEN]`, `Host capabilities: unavailable`
and `Remote events: none`. After waiting 4.5 seconds, the accessibility tree
was unchanged and contained no old result, event or request completion. The
service session ended when the dropped peer could no longer receive the delayed
frame; no stale response reached the remounted DOM.

The screenshot captured after the wait showed the remounted CSS form with the
typed disconnected status, default controls and no prior clinical result. This
is lifecycle evidence for one in-app browser engine and the real loopback
service. Browser engine comparison, post-drop JavaScript allocation counts,
TLS and native host permission evidence remain open.

## Final gate evidence — 2026-09-07

The delivered revision passes `python scripts/verify.py`. The gate reports zero
exit status for compiler identity, dependency metadata, revision and fixture
freshness, formatting, visual tests, WASM library checks, Clippy, debug and
release builds, distribution, debug and release nextest suites, doctests,
documentation, the runnable example, presentation checks and visual capture
comparison. The deliberate capture-failure probe exits 1 as its negative oracle;
the gate records that result as expected and still passes overall.

The debug and release native suites each run 197 tests with zero failures or
skips. The package workflow tests run 14/14. The gate resolves 155 packages and
records the exact revision, source hash, lock hash and visual report under the
ignored `output/` directory. All seven captures and three mutation probes pass.

## Typed command and event evidence — 2026-09-07

`METIS-COMMANDS-001` adds `CapabilityReq`/`CapabilityResp`,
`TargetCapabilityReq`/`TargetCapabilityResp` and
`PluginInvokeReq`/`PluginInvokeResp` to the existing versioned frame contract.
`CapabilityCatalogPayload` rejects unknown, response-only, duplicate and
over-limit identifiers before a caller can use the catalog. `IpcClient` and
`AsyncIpcClient` decode the same versioned results; the backend requires a
completed handshake and advertises its capability, heartbeat, clinical
calculation and plugin-invocation commands. A known but unadvertised audit
request returns the typed `ERR_UNEXPECTED_MESSAGE_TYPE` response.
Target discovery returns the host platform and only its installed surfaces;
the browser workbench also renders its local WASM/DOM/CSS descriptor. Native
window, operating-system permission, accessibility and IME surfaces remain
absent until a provider is implemented.

The focused command/event run `cargo nextest run --locked -p metis-core -p
metis-ipc -p metis-backend -p metis-frontend -p metis-web -p metis-app` passes
122/122 and covers the target descriptor, lifecycle guard and presentation
control state in addition to the earlier cases. It includes catalog round-trips,
version and malformed-entry rejection,
post-handshake service discovery, explicit unsupported-operation handling,
target descriptor round-trips and malformed-value rejection, remote event
envelope round-trips and bounds, synchronous send/receive,
event/response interleaving, identifier mismatch/replay rejection, typed plugin
invocation payloads and responses, bounded executor dispatch, scope and
unknown-plugin rejection, and the bounded `EventHub` tests for input-sensitive
fan-out, per-subscriber backpressure, unsubscribe and finite deadlines. Native
all-targets Clippy passes with `-D warnings`. The workspace
semver comparison rejected the exhaustive-enum extension under a minor
release, so the public `MessageType` change is classified as major and the
accepted ADR records that release classification; the manifests remain at
`0.1.0` until release authority assigns the next version.
The browser workbench renders the command catalog and target descriptor after
its authenticated handshake; the runtime trace remains a single Codex in-app
browser engine and does not close the cross-engine requirement. Core tests also validate typed
plugin manifest registration, duplicate and malformed metadata rejection,
operation-count limits and bounded registry capacity. The real backend
process-isolation test receives a backend-produced `clinical.result` event over
the synchronous memory transport after the correlated response and decodes its
typed body, identifier and rates. The authenticated Moirai WebSocket loopback
performs the same checks and then invokes a registered `websocket.increment`
plugin over the same framed transport, decoding its input-sensitive typed
response. Both client variants also exercise the typed target-discovery and
plugin invocation helpers and preserve peer error payloads. The asynchronous
client injection test also rejects a canceled sequence and then receives a
newer outstanding response. The browser-host delayed-response stop/remount
probe is recorded in [Browser stale-response evidence](#browser-stale-response-evidence--2026-09-07);
native desktop, OS permission and cross-engine coverage remain open.
The browser host maps local connection failures to `Disconnected` while keeping
remote handshake rejections in `SessionFailed` with their original wire code;
the mapping is covered by host-boundary unit tests. Lifecycle exhaustion is
terminal and rejects all completions from the exhausted generation.

The authenticated in-app browser trace also displayed `Registered frontend
extensions: workbench v1` after the Rust mount, alongside the host capability
catalog and `Remote events: none`. Submitting the default inputs rendered
`Remote event: clinical.result #3 (audit=3 rate=0.543750 ml/hr
drug=2.175000 mg/hr)`; the browser had decoded the typed event body and checked
it against the correlated response. A zero-weight submission displayed the
typed `Backend rejected request [0x3001]` state and
`Remote events: none (request rejected)`. Stopping replaced the root with the
stopped lifecycle state, and starting again recreated the form and plugin
metadata while surfacing `ERR_TRANSPORT_BROKEN` after the one-shot service had
exited. Restarting the service and starting the host again restored
`Authorized backend session ready`. The capture was made at a 1280x720 CSS
viewport with device scale 1.25; the engine version was unavailable. The tab's
console contained only the expected Moirai initialization log entries and no
warnings or errors. This is evidence for the single in-app browser engine and
does not close cross-engine or native desktop coverage.

<a id="visual-contract"></a>
## Visual and interaction contract

The software runner covers seven stable V01 states. CSV observations emitted by
the Rust example record actual inputs, actions, state, labels and text geometry
alongside independently supplied expected outcomes. The comparator binds these
to the current source/lock/compiler and rendering fixture, checks exact SVG bytes
and decoded BMP pixels, and compares reviewed semantic records. It rejects missing
captures, stale source mappings and wrong state even when an image appears valid.
Repository text and lock digests use the committed LF representation, so a CRLF
working-tree checkout cannot create a different fixture identity.

Three deliberately altered renders change a label, geometry and color. Each must
produce a nonempty pixel difference against the initial form. They test the
comparator and never enter the application gallery. The contract below also
specifies the remaining real host work; the browser workbench now has local and
authenticated loopback runtime traces, while native desktop execution remains
unimplemented.

Every scenario has one application source and one declared input/action trace.
Tests assert application state, displayed values, layout/hit geometry and
accessibility semantics before accepting its pixels. Drive actual production
actions and backend requests; a mocked command result cannot prove an application
workflow. A renderer-only fixture remains labelled renderer-only.

Capture each meaningful stable state: initial, focused/selected, pending,
successful, edited-after-success, rejected, disconnected/cancelled and recovered,
where that state exists. Synchronize on application events or injected clocks;
do not use sleeps, retry flakes or disable errors to obtain a screenshot.

For deterministic software rendering, require exact pixels and exact generated
SVG bytes. Deliberately perturb a visible label, geometry and color in a test
fixture to prove the comparison detects each class. For browser/GPU/OS rendering,
pin fonts, locale, timezone, color scheme, reduced-motion setting, viewport,
device scale, engine/OS/driver versions and application revision. Keep separate
baselines where rasterization differs. Derive any perceptual tolerance from
repeated unchanged-reference captures under that configuration; record the
distribution and excluded regions with a reason. Never widen a threshold to hide
a changed label, misplaced control, missing glyph or clipped value. Independent
semantic/geometry failures always block even when a pixel difference is small.

For the software runner, `output/visual/latest/report.json` collects all seven
states and all three mutation probes; successful runs also write `manifest.json`.
Known reports rotate to `previous` at the next invocation. The gate invalidates
prior success before reading toolchain configuration, and records each command,
its deadline and expected exit status. `--help` does not start a run. Current
software metadata explicitly marks focus, accessibility, pointer dispatch and
responsive cancellation unsupported. The browser trace separately records DOM
focus and editing; browser cancellation and assistive-technology evidence remain
unsupported.

The complete host capture manifest records scenario ID, source/tree hash, action trace and
fixture hash, expected values, target/engine/driver, viewport/scale, fonts, image
hash and observed outcome. An expected/actual/difference image and semantic diff
must be available on failure. Include focus order and accessibility tree/action
results; screenshots cannot establish screen-reader operation or permission denial.

Run ordinary deterministic scenarios under the committed 30/60-second native
budgets, with zero retries; browser/native harnesses receive committed finite
budgets before introduction. Keep one shared build cache. Timing suites use a
separate committed total budget (300 seconds unless an independently derived
scenario requires another reviewed profile), on a controlled local machine;
CI keeps build/smoke and behavior checks, not wall-clock benchmark comparisons.
New output retention is bounded: current evidence uses fixed filenames in ignored
`output/`; expanded runner outputs keep latest plus one previous run per declared
scenario/target, evicting older derived runs. Only reviewed golden fixtures and
explicitly retained experiment evidence enter the repository.

The manual entry is part of each feature's Definition of Done: runnable source
and commands, prerequisites and target support, inputs/actions, expected values,
actual screenshots and relevant errors/recovery. Reuse the executable source,
not copied snippets. Regenerate the screenshots and validate links in the same
change; no mockup or staged prototype represents an unavailable application.
Instructions for the currently runnable case are in
[Inspect application output](manual/testing.md).

<a id="visual-scenarios"></a>
## Demonstration scenario matrix

These are acceptance specifications for development, not twelve completed apps.
Extend a few cohesive applications rather than create one binary per assertion.
The board owns implementation status and dependency order. Each target uses the
same scenario semantics with its real host implementation.

<a id="V01"></a>
### V01 — Isolated form state gallery

Current evidence: seven 800×600 software frames cover initial, success, edit,
rejection, same-session correction, disconnect and new-session recovery through
the production form. The backend runs on Moirai with bounded MemoryTransport;
this gallery does not prove OS process isolation or responsive host events. For inputs
60 kg, 2 mg/mL, 0.2 mcg/kg/min, the dimensional oracle is
`60 × 0.2 × 60 / 1000 = 0.72 mg/hour`, hence `0.36 mL/hour`; doubling weight
doubles those values. Use the numeric test suite's derived roundoff bound.
Assert labels carry submitted inputs and the correlated result. Edit after
success: old result/MAC cannot remain presented as current. Reject invalid input,
inject transport failure, then recover; assert typed status and cleared stale
values before capturing each state. The initial fixture must remain labelled
software output, not a working native control demonstration.

<a id="V02"></a>
### V02 — Browser and settings workbench

Load actual Rust/WASM and HTML/CSS in Chromium, Firefox and WebKit jobs. Exercise
pointer, keyboard, touch where supported, focus traversal, editable/selectable
controls, disabled state and a cancellable backend operation. Two input changes
must produce independently expected displayed results; confirm pending→cancel,
disconnect→recover and delayed-response stop/remount rejection. Capture focus/error/success and
assert no remaining listeners, requests or tasks after teardown. A local-only
settings pane is allowed without backend authority; an authoritative calculation
must use the authenticated configured host/service and its real response.

<a id="browser-cross-engine-conformance-runner-evidence--2026-09-10"></a>
## Browser cross-engine conformance runner evidence — 2026-09-10

`scripts/browser_runtime.py` now drives the same Rust/WASM page through the W3C
WebDriver HTTP protocol for the closed `chromium`, `firefox` and `webkit`
engine set. It records negotiated capabilities, two input-sensitive DOM
changes, the authorized service result when a host session tuple is supplied,
bounded cancellation/stop/remount state, PNG hashes and explicit unsupported
native operations. Browser-side `MutationObserver` and timer callbacks provide
the waits; no host sleep or polling loop is part of the runner. Output and
screenshots are confined to `output`.

The browser and asset suites pass 51/51 tests; the full deterministic Python
suite passes 131/131 tests, and `python -m py_compile` passes for the runner and
its tests. The protocol-shaped driver tests verify
the exact displayed values (`80.00 kg`, `0.750 mcg/kg/min` and
`Volume rate: 0.900000 mL/hr`), disconnected privileged-submit rejection,
stop/remount stale-result rejection, cancellation, input and teardown failure
observations, screenshot transport/decoded bounds and the unsupported operation
list. These tests do not stand in for a browser engine.

The generic workbench and canvas runner still requires one configured endpoint
per engine for its workbench, pointer/wheel and lifecycle scenarios. A separate
`browser_drop.py` run now supplies configured Chromium/Edge evidence for the
RITK gallery: Edge 153.0.4234.19 accepted the public 409-file MRI-DIR CT study,
matched all file and RGBA hashes, rejected count/file/batch overflow, captured
the window and elements, and closed its session. The current Metis and RITK
revisions plus the complete trace are recorded in the [gallery manual](manual/browser.md#drop-a-study-into-the-gallery).
This does not prove physical file-manager input, Firefox/WebKit, WebGPU or
provider-private resource counts. Provider-private listener registries, native
handles, accessibility technology, IME behavior and post-drop allocation counts
remain owned by their Moirai, native-host and RITK items; the Metis runner
contains no DICOM parsing or viewer semantics. See the [RITK browser capture
record](../../ritk/docs/manual/dicom-workflow.md#three-orthogonal-canvases-from-the-complete-bounded-real-series).

The scheduled `browser-runtime` matrix now passes `--device-scale 2` to the
Chromium and Firefox jobs and `--device-scale 1` to Safari. Their traces carry
the negotiated ratio and CSS viewport, so scale-2 screenshots are collected
where the driver supports the capability; Safari remains an explicit scale-1
control.

<a id="browser-canvas-consumer-trace-evidence--2026-09-11"></a>
## Browser canvas consumer trace evidence — 2026-09-11

The conformance runner now has a format-neutral `canvas` scenario for an
application-owned list of HTML5 canvas identifiers. It records each canvas's
intrinsic and CSS dimensions, captures the complete browser window and each
element, dispatches bounded trusted pointer-drag and wheel actions, records the
Metis revision plus an optional consumer revision, and releases all WebDriver
input sources before session teardown. The scenario is reusable by RITK without
placing DICOM, series, slice or viewer state in Metis.

The Python script suite passes 131 tests, including the canvas scenario, element
screenshot endpoint, bounded identifier validation, cross-repository
consumer-revision field and trusted-event evidence. The file-backed gallery runner can emit the
same schema-1 canvas trace after the real study is loaded, reusing the canonical
pointer/wheel capture instead of a second browser session. RITK validates the
opaque consumer attributes, axis order, dimensions, screenshots and cleanup;
Metis continues to interpret none of the DICOM or viewer meaning. Firefox/WebKit,
physical input, WebGPU and provider-private resource counts remain open.

<a id="browser-canvas-offset-evidence--2026-09-13"></a>
## Browser canvas input-offset evidence — 2026-09-13

The first adaptive-input replay exposed a format-neutral runner defect: the
fixed wheel point `(64, 48)` was outside the 82.4 CSS-pixel coronal and
sagittal canvases, so Edge emitted no wheel event for those elements. The
runner now derives element-local points from each validated CSS width and
height, clamps them to `floor(css_size / 2) - 1`, and records the effective
offsets in the trace. This preserves trusted WebDriver events without adding
viewer or DICOM knowledge to Metis. The focused helper test covers both the
short 448.8 × 82.4 CSS surface and a 1 × 1 boundary; the full dependency-free
Python suite passes 132/132.

The exact live replay used the public 94-file MRI-DIR T2 study with Metis
`abd6578caffb92ad4ab9011507cdd89fc0c2c7e2`, RITK
`60044428572461ff94cc0396a1960e9cdc78304a`, and Moirai
`fd3ec288dd0f1e98912f1d439d4ff9129ca7e25a`. Microsoft Edge 154.0.4258.12
with msedgedriver 153.0.4234.19 accepted 94 files and read 49,807,236 bytes.
The trace contains six trusted actions and six semantic snapshots: axial slice
47→46 of 94 with wheel offset `(64, 48)`, and coronal/sagittal slice 256→255
of 512 with wheel offset `(64, 40)`. All pointer and wheel events were
trusted and targeted to their named canvas. The RITK validator passed the
three consumer attribute sets, six actions and eight screenshots; 12
diagnostic listeners and all input sources were released, and the session
closed. The final gallery is the actual decoded MRI study shown in the
[RITK capture](../../ritk/docs/manual/images/dicom-metis-real-browser-mri-edge-gallery.png)
with its [provenance](../../ritk/docs/manual/images/dicom-metis-real-browser-mri-edge.json).

The trace and screenshots are run output under `output/browser` and are
reproducible with the command in the [browser manual](manual/browser.md#replay-a-saved-mri-study-with-adaptive-canvas-input).
The result covers one Chromium-family engine and file-backed WebDriver input;
physical file-manager input, Firefox/WebKit, WebGPU, compositor/native latency
and provider-private resource counts remain outside this evidence.

<a id="browser-page-query-evidence--2026-09-16"></a>
## Browser consumer page-query evidence — 2026-09-16

The file-backed runner accepts a bounded repeated `--page-query KEY=VALUE`
argument and appends the encoded parameters to the existing same-origin
gallery URL. Keys and values are ASCII and delimiter-free, duplicate keys and
more than eight parameters are rejected before a browser session starts. The
runner treats the values as opaque consumer configuration; it does not infer a
renderer, file format or viewer policy. The dependency-free Python suite
covers the valid encoding and each rejection class. RITK can therefore request
its explicit `renderer=webgpu` gallery mode without a second transport runner
or DICOM behavior in Métis. WebGPU capability and visual evidence remain
consumer-owned and require a real browser artifact.

<a id="browser-canvas-screenshot-evidence--2026-09-16"></a>
## Browser canvas screenshot evidence — 2026-09-16

The generic file-backed runner now has an explicit `--canvas-capture`
selection. `rgba` retains the exact two-dimensional pixel oracle; `screenshot`
requires a bounded lowercase `--canvas-context`, verifies that context on each
consumer canvas, and records the real element PNG's digest and dimensions. The
screenshot path is limited to one lifecycle and compares the element digest
after each rejection probe, so a failed file batch cannot silently replace the
rendered frame. The runner does not interpret the image or claim cross-provider
equivalence. Consumer-owned RITK attributes and visual inspection supply that
meaning.

Each element capture first confirms complete viewport visibility, then yields
through two `requestAnimationFrame` callbacks so responsive layout and queued
presentation work settle before the PNG is read. The bounded settle script
fails closed when the document is hidden, when animation callbacks are
unavailable or when its 2,000 ms deadline expires; the same path serves the
initial and post-rejection captures.

Hosted Metis run [35684569511](https://github.com/ryancinsight/metis/actions/runs/35684569511)
passes the locked Windows gate, browser assets, Chromium, Firefox, WebKit,
LibFuzzer and cross-engine comparator at source `35e55db9d6297e53a05e911474b5ea4d7eae1564`.
The generic runner evidence is separate from the RITK responsive DICOM replay;
RITK remains the owner of the saved-study transfer, decoding and clinical
visual oracle.

<a id="browser-frame-timing-evidence--2026-09-13"></a>
## Browser frame timing evidence — 2026-09-13

The format-neutral canvas trace now records `metrics.frame_intervals` for each
named canvas before and after its trusted pointer and wheel actions. Each
measurement samples eight browser `requestAnimationFrame` callbacks and stores
the seven positive intervals plus their mean, population standard deviation,
minimum and maximum in milliseconds. The runner rejects unavailable frame
timing, malformed timestamps, non-monotonic intervals and observations beyond
the bounded callback and interval limits; it never substitutes a default.

The dependency-free Python suite passes 114/114, including a value-semantic
frame record and a non-monotonic timestamp failure. These checks establish the
trace contract only. A real engine run must regenerate the paired gallery
trace before its values can be used for V12 comparison; the committed Edge
gallery capture remains the visual and pixel oracle, and its existing
cross-engine, compositor, GPU and native-window residuals are unchanged.

The paired Edge run at Metis `1321bd434500744e4d80fb906d10d9aa74590003` and
RITK `0bad9eb2c77b91e57fff3e9dc472a42201e061aa` accepted the public 409-file
study, then moved the axial slice 204→203 and coronal/sagittal slices 256→255
through trusted wheel actions. The RITK validator passed the six semantic
snapshots, six actions, eight PNG scopes and released-input cleanup. The paired
trace additionally records trusted pointer and wheel events for every canvas
and removes its 12 diagnostic listeners before the final screenshot. Overflow
probes run after this paired capture and compare against the post-input pixel
baseline, so the committed final window shows the accepted study rather than a
later rejection diagnostic. The revision-bound artifact is [the paired canvas
trace](manual/images/browser-gallery-canvas.json).

<a id="browser-heap-observation-evidence--2026-09-13"></a>
## Browser heap observation evidence — 2026-09-13

The browser trace now has an opt-in `--browser-heap-sample` observation. When
the engine exposes Chromium's `performance.memory`, the trace records bounded
used, total and limit counters under `metrics.browser_heap`; otherwise it
records `available: false` with the browser-provided reason. Values are
validated as finite integer byte counts with `used <= total <= limit` and a
one-terabyte observation bound. The measurement is explicitly JavaScript heap
evidence and does not claim WebAssembly, native-process, allocation-profiler,
compositor or GPU coverage.

The dependency-free Python suite passes 23/23 for the browser runtime module,
including the engine-family override and lifecycle-status assertions. A live
Edge run through `MicrosoftEdge` 154.0.4258.12 and msedgedriver 153.0.4234.19
at Metis revision `23260cf82b12f0e8a00830a22baae26e9a6df525` passed the
disconnected workbench scenario. It changed weight `72.5`→`80` and dose
`0.5`→`0.75`, observed `80.00 kg` and `0.750 mcg/kg/min`, kept the privileged
submit disabled without an authorized bridge, then stopped at generation 3
with zero mounted controls and zero Rust-owned listeners before remounting at
generation 4 with 27 controls and 31 listeners. The session closed cleanly.

Edge exposed bounded JavaScript heap observations: used bytes were
1,096,117 (initial), 1,752,679 (after weight), 2,286,708 (after dose) and
3,487,959 (after remount), with totals 2,415,149, 5,039,759, 5,566,812 and
6,094,319 respectively; the heap limit was 4,395,630,592 bytes. These are
single-run `performance.memory` observations, not an allocation or memory
efficiency claim. The [sanitized trace and inspected screenshots](manual/browser.md#run-the-cross-engine-conformance-trace)
bind the values and hashes. WASM, native-process, compositor, GPU,
Firefox/WebKit and physical-input residuals remain open under V12.

<a id="browser-memory-observation-evidence--2026-09-16"></a>
## Browser aggregate-memory observation — 2026-09-16

The browser runners now accept `--browser-memory-sample`. Each sample calls
the standard [`performance.measureUserAgentSpecificMemory()`](https://developer.mozilla.org/en-US/docs/Web/API/Performance/measureUserAgentSpecificMemory)
only from a secure, cross-origin-isolated document and waits no longer than
five seconds. A successful result records the implementation-dependent
`estimated_bytes` aggregate under `metrics.browser_memory`; an unsupported,
rejected or timed-out call records its explicit reason. The runner rejects
non-finite, negative, non-integer and over-budget byte values.

This API estimates user-agent memory and its byte values are not comparable
across engines or browser versions. The observation does not measure WASM
allocator use, native process memory, compositor or GPU memory, and it does not
close the V12 allocation or matched-framework gaps. The dependency-free
runtime, canvas and gallery paths share the same validation function; live
availability remains host-dependent.

<a id="browser-accessibility-runtime-probe-2026-09-16"></a>
## Browser accessibility runtime probe — 2026-09-16

The workbench runner now accepts `--accessibility-probe`. It records the
browser's `prefers-reduced-motion`, `forced-colors` and increased-contrast
observations, CSS and visual viewport dimensions, device-pixel ratio, document
scroll extents, DOM focus order and the bounding rectangle of each focusable
control. The browser script focuses every visible enabled control in DOM order
with `preventScroll`, compares the observed sequence to that order and blurs
the final control. The validator rejects duplicate IDs, missing focus entries,
empty or off-viewport rectangles and horizontal overflow. Labels and roles are
bounded text; form values and DICOM/patient content are excluded from the
record.

The probe also records a bounded semantic inventory. The application root,
form, session dialog, submit action, file input, clinical-note textarea and
result table must retain their expected DOM roles and stable IDs. `aria-busy`,
live-region, expanded, popup, disabled and dialog-open states are preserved as
bounded values while form contents remain excluded. Input and stop/remount
records reject semantic identity drift.

The dependency-free focused suite
`python -m unittest scripts.tests.test_browser_accessibility scripts.tests.test_browser_runtime`
passed 63/63, including malformed media, overflow, focus-sequence, active-focus,
baseline-order and semantic-identity cases plus a full workbench trace with
four accessibility records. `python -m py_compile` and the plan/diff checks
passed. The scheduled
Chromium, Firefox and WebKit lifecycle jobs now include the probe, so each
configured engine uploads the accessibility records with its existing PNG
captures.

The probe observes the host configuration; it does not emulate operating-system
media settings, produce spoken screen-reader output, exercise an installed IME
or expose a native accessibility bridge. The optional
`--require-reduced-motion` and `--require-forced-colors` switches make those
two observed flags explicit host acceptance conditions. Screen-reader speech,
native bridge behavior and preference-enabled captures remain open under
`METIS-A11Y-001`.

<a id="browser-lifecycle-growth-instrument-2026-09-13"></a>
## Browser lifecycle-growth instrument — 2026-09-13

The W3C workbench runner now accepts `--lifecycle-cycles` with a bound of one
through eight. It repeats the real stop/remount controls after the existing
input and bridge trace, requiring zero mounted controls and zero Rust-owned
listener handles while stopped and a positive listener count on a newer
generation after each remount. The compact records are stored under
`metrics.lifecycle_cycles`; `cleanup.lifecycle_cycles` and
`cleanup.final_generation` summarize the run. Later remounts can also collect
optional `performance.memory` observations labelled `remounted-cycle-N`.

The dependency-free browser runtime module passes 27/27, including the
three-cycle value-semantic record, the cycle bound and the canvas rejection
path. A live Edge 154.0.4258.12 run with msedgedriver 153.0.4234.19 at Metis
revision `012ed7175268c283cb4b8cbd617f1a138d955532` completed four cycles.
Stopped generations 3, 5, 7 and 9 each reported zero mounted controls and zero
Rust-owned listener handles; remounted generations 4, 6, 8 and 10 each
reported 27 mounted controls and 31 listener handles. The run changed weight
`72.5` to `80`, changed dose `0.5` to `0.75`, kept the disconnected privileged
submit disabled, observed zero pending requests and closed the WebDriver
session. The [sanitized trace and inspected PNGs](manual/browser.md#repeat-the-workbench-lifecycle)
bind these values and hashes. This is lifecycle and JavaScript-heap evidence
only; native, WebAssembly-used-memory, allocation, compositor and GPU
measurements remain separate V12 work.

<a id="browser-cross-engine-hosted-matrix--2026-09-13"></a>
## Browser cross-engine hosted matrix — 2026-09-13

The `Metis verification` workflow now has a schedule/manual browser matrix. A
single Ubuntu build creates the locked Rust/WASM asset bundle, and three
runtime jobs consume that artifact: Chromium and Firefox on Ubuntu 24.04 and
Safari WebDriver on macOS. Each job runs the four-cycle disconnected
workbench trace, records the negotiated capabilities and lifecycle assertions,
and uploads its trace and PNG screenshots. Driver startup uses a finite
twenty-second `/status` readiness bound; Safari enablement is runner-local
`sudo -n` configuration and carries no registry or signing credential. The
browser jobs use a sixty-second WebDriver request bound for the slower Firefox
launch, have explicit ten-minute job bounds and do not run on pull requests;
the Windows gate remains the pull-request verification path.

Hosted dispatch `34759186816` at Metis revision
`67689e5001f65d22ac388397442eb99df9bfe0ef` passed the Chromium job
`103728939766`, the Firefox job `103728939877` and the WebKit job
`103728939761`. The [Chromium artifact](https://github.com/ryancinsight/metis/actions/runs/34759186816/artifacts/10318696257),
[Firefox artifact](https://github.com/ryancinsight/metis/actions/runs/34759186816/artifacts/10318098189)
and [WebKit artifact](https://github.com/ryancinsight/metis/actions/runs/34759186816/artifacts/10317374757)
each contain a passed schema-1 trace and five PNG captures. Chromium negotiated
Chrome 152.0.7977.82 at 1050×637; Firefox negotiated 155.0 at 1152×635; and
Safari negotiated 26.6.2 at 1024×674. All three traces recorded the two input
changes, four stop/remount cycles, stopped listener count zero, remounted
listener count 31, zero pending requests and a clean session close. Firefox and
WebKit reported JavaScript heap unavailability explicitly; Chromium recorded
its bounded `performance.memory` observations. This closes the configured
cross-engine workbench runtime evidence. Physical file-manager input,
provider-private resource counts, accessibility/IME, GPU, native-window and
post-drop allocation measurements remain open; RITK owns the cross-engine
DICOM viewer trace and image semantics.

<a id="V03"></a>
### V03 — Text and accessibility specimen

See [installed screen readers](#installed-screen-readers) for browser
speech evidence and the remaining host matrix.

Use fixtures with combining accents, emoji sequences, mixed RTL/LTR text and CJK
composition. Assert grapheme-safe editing, exact committed strings, selection
and composition ranges, undo/clipboard and caret/line geometry. Capture preedit,
selection and committed text. Complete the form keyboard-only; assert semantic
roles/names/values/stable identities and focus actions. Exercise actual platform
screen readers and document results. Capture zoom/high-contrast/reduced-motion
states; an accessibility-tree snapshot alone does not prove usability.

Current browser evidence covers the Rust-owned textarea, bounded Unicode value,
UTF-16 selection transport, extended-grapheme boundary rejection,
post-default navigation selection snapshots and composition lifecycle. It does
not yet close bidi/line metrics, trusted clipboard contents/permissions, native
IME or assistive-technology acceptance; those remain explicit residuals. The
bounded browser clipboard controls are a separate provider workflow and do not
claim those host capabilities.

The authorized workbench runner also accepts `--keyboard-submit` together with
`--accessibility-probe`. It traverses the observed enabled DOM focus order with
trusted `Tab` actions, activates the submit control with `Enter`, waits for the
backend result and records the focus path and post-submit semantic snapshot.
The dependency-free contract test covers the complete path and rejects missing
or disabled targets. This closes browser keyboard completion for the trace; the
native Windows bridge now covers the corresponding host boundary, while
screen-reader speech and preference enablement remain external evidence.

The custom software renderer now validates the same contract before every
frontend paint through `FrontendApp::semantic_tree`. `metis-ui-lang` tests
derive the authored form's application, text and button roles, label
references, disabled/hidden state and typed actions, and reject duplicate IDs,
unresolved references, malformed state values and oversized semantic text.
This is host-neutral semantic evidence for the source tree; native Windows
translation is covered by the contract increment below. NSAccessibility,
AT-SPI, spoken output and host preference enablement remain V05/native
residuals.

The native executable also exposes a reproducible semantic capture role:

```powershell
New-Item -ItemType Directory -Force output | Out-Null
$semantic = Join-Path (Resolve-Path .) "output\\native-semantic.json"
cargo run --locked -p metis-app -- --metis-semantic-capture $semantic 60 2 0.2
```

The reviewed [`native-semantic.json`](manual/images/native-semantic.json)
artifact is schema `1`, contains 36 elements, is 16,426 bytes and hashes to
`2a7b85234288daf146d9d5cb2d2d4730b78a6cebe169521b4c08576befbd26cd`. It is
regenerated from the production semantic capture command. Its value-semantic oracle finds the
`main-screen` application root, the focusable `label-patient` textbox with its
bounded current value and `set_value` action, and an enabled, focusable
`btn-calc` button with the single `activate` action. This exercises
the production native executable and semantic projection, not an in-memory
test-only tree. The Windows native consumer now projects this same tree into
Moirai's bounded AccessKit provider before showing the HWND. Its focused native
gate covers hidden installation, tree replacement, close/reopen retention and
typed focus delivery to the authored submit control. Moirai PR [#410](https://github.com/ryancinsight/Moirai/pull/410)
merged the provider at `bc6d100`; PR [#411](https://github.com/ryancinsight/Moirai/pull/411)
merged WebView2 0.39.1 at `88f837e`, aligning the existing WebView2 surface with
the provider's Windows 0.62 bindings. PR [#414](https://github.com/ryancinsight/Moirai/pull/414)
merged the Windows `ValuePattern.SetValue` action mapping at `d7b38d7`. These
are provider and consumer contract checks: no OS screen reader, spoken output
or host preference enablement is claimed.

### Authored flex alignment evidence — 2026-09-22

`justify-content` and `align-items` place children within the free space their
container leaves. Alignment cannot be decided while children are measured,
because a child paints as it is measured and the container's own extent is not
final until its automatic height is derived from those children. Redistribution
therefore runs after child layout and translates each child's emitted commands;
[ADR 0045](adr/0045-flex-alignment-redistribution.md) records why translating
beats a second paint pass.

The evidence is positional rather than structural. Three thirty-pixel children
in a two-hundred-pixel column leave one hundred and ten pixels free, and the
keywords place their tops at 0/30/60 for start, 55/85/115 for centre,
110/140/170 for end, and 0/85/170 for space-between — the first child holding
the start edge and the last reaching the end. Cross-axis alignment places
twenty-wide children in a hundred-wide container at 0, 40 and 80 for start,
centre and end, with stretch at 0.

Two tests carry the safety argument. A container its children exactly fill
distributes nothing: every keyword agrees with start alignment, so a document
without free space cannot move. And the default pair leaves children at
0/30/60, which is where child layout already put them — that zero-offset
default is what keeps every existing capture byte-identical, and the golden
baseline confirms it.

Translation moves every command kind a child emits, not just its box: a child
carrying a text run pushed to the end edge has its box and its run at the same
top, so the label cannot tear away from the surface it names. `ImagePlacement`
gained a crate-internal translation for the same reason.

Admitting these two empties the rejection category
[ADR 0013](adr/0013-strict-style-contract.md) created.
`validate_renderer_support` and `unsupported_style` are deleted rather than
left as a check that can no longer fail; `parse` still rejects unknown
properties and values outside each admitted grammar, which is where that
decision's protection actually lives. The bounded subset holds: `baseline`,
bare `end` and `justify-content: stretch` are typed errors rather than a silent
fall back to the default.

### Space-around and space-evenly distribution — 2026-09-27

`justify-content: space-around` and `space-evenly` join the admitted
distributions through the same post-layout translation, so no child is
measured or painted twice. The oracle is CSS Box Alignment 3, section 5.3.
For `n` children and free space `F`:

- `space-around` gives each child an equal share centred on it, so child `i`
  moves by `F·(2i + 1) / 2n`. The edge gaps are half the inner gaps.
- `space-evenly` makes all `n + 1` gaps equal, so child `i` moves by
  `F·(i + 1) / (n + 1)`.

Both round down in whole device pixels, the same way `space-between` does.

The three-child column from the evidence above has 110 pixels free. With
`space-around` the tops land at 18/85/151; with `space-evenly` they land at
27/85/142. A lone child is centred by both keywords, at 85, as the specification
requires. `space-between` keeps start alignment for a lone child, because it has
no gap to widen. A container its children exactly fill still moves nothing under
either keyword, and negative free space is still floored at zero, so an
overflowing container keeps start alignment.

### Flex growth — 2026-09-27

`flex-grow` shares a container's free main-axis space among its children. A
child's size is fixed while it paints, so the container plans every child's
main size before laying any of them out
([ADR 0054](adr/0054-flex-grow-planned-before-layout.md)). Base sizes come from
the intrinsic measures, and each child is laid out once at its planned size.

The evidence is positional.

- A 300-pixel row holding an 80-pixel label and a growing field places the field
  at 80 with width 220.
- Weights 1 and 2 across 300 pixels with a 30-pixel gap give widths of 90 and
  180, and the second child starts at 120.
- A declared width of 50 is the base that growth adds to, giving 250 beside a
  fixed 50-pixel sibling.
- Weights summing to less than one distribute only their fraction:
  `flex-grow: 0.5` alone in 200 free pixels grows by 100.
- Three equal weights over 100 pixels give 33, 33 and 34, and every tested
  combination sums to exactly the space it distributes.
- An overfull row grows nothing.
- At 200 percent display scale, every length and share doubles.

In a column, a body between 30-pixel headers and footers fills a 200-pixel
container, whether the 200 pixels are its declared `height` or its
`min-height`. The body lands at y 30 with height 140, and the footer at 170. An
automatic-height column has no free space, so its body stays at its natural
height of zero.

The column plan relies on a height measure that restates layout's height rule.
`measured_heights_equal_laid_out_heights` compares the two for every element of
a ten-document corpus at 100 and 150 percent scale. The corpus covers text,
padding and borders, gaps, margins, minimums, percentages, hidden children,
nested rows and columns, and growing children. Growing children are required to
be at least their measured height, and every other element must match to the
pixel. Dropping column gaps from the measure makes the oracle fail, at 56 pixels
laid out against 42 measured.

A document that declares no `flex-grow` is never planned. The 103 existing
layout, style and alignment tests pass unchanged.

### Linear gradient backgrounds — 2026-09-23

The software renderer paints `linear-gradient()` backgrounds
([ADR 0048](adr/0048-linear-gradient-backgrounds.md)); the demo header and
command controls use them in both themes.

The oracle is CSS Images 3. The fraction along the gradient line at sampled
pixel centers equals a direct transcription of section 3.1 within 1e-12 over
48 angles and three box shapes, and the four corners of every box span exactly
`[0, 1]`. The section 3.4.3 fixup resolves six stop lists as specified;
interpolation is premultiplied (a transparent-to-red midpoint is
`(255, 0, 0, 128)`) and clamps at both ends. Vertical and horizontal fills
match the closed form per row and column, and a gradient whose stops share one
color paints bitwise what `fill_rect` paints, rounded corners included.
Replacing the gradient length with the box diagonal fails three of these tests.

The theme tests hold white control labels to 4.5:1 over every sampled point
of both themes' control and header fills, and both status badge colors to
4.5:1 over both headers (WCAG 2.2, criterion 1.4.3). The previous green badge,
`#38a169` at 3.7:1 on the header, fails the badge test. The theme's own badge
color was dead state — each render overwrote it — and is deleted.

`fill/gradient_card_stack`, eight 520 × 72 cards with the header ramp on the
1280 × 800 surface, measured 3.96 ms with per-pixel `f64::round` and
2.13–2.16 ms after replacing it with a truncating conversion, pinned to one
P-core in alternating runs; `fill/card_stack`, `fill/rounded_card_stack` and
`fill/elevated_card_stack` stayed within 2% in the same runs. The rounding
change leaves every form capture pixel-identical.

### Control labels as words — 2026-09-23

The five control labels read as words in sentence case — `Commands`, `Focus
patient`, `Dark theme`, `System theme`, `Submit calculation` — instead of
bracketed capitals that stood in for a button affordance the renderer could
not paint. `Submit calculation` is the browser host's existing label, so both
hosts now name the action alike. The native accessibility constants, the
native semantic specimen (regenerated by its documented command; 34 elements,
16,246 bytes, only names changed) and the seven form captures follow.

Removing the brackets exposed a layout gap: every automatic-width element
filled its available width, so a column's `align-items: center` had no free
space to place a label in, and the labels sat at the left edge of their
buttons. Columns that do not stretch now size such children to their content
([ADR 0045](adr/0045-flex-alignment-redistribution.md)); layout tests pin
centred, start, end and stretched placement, declared widths, a row's summed
content and the cap at the available width, and fail when content sizing is
removed. The submit label lands at x 337, centred in its 328-pixel content
box.

### Installed screen readers

[#712](https://github.com/ryancinsight/metis/issues/712) uses the [installed reader procedure](../scripts/reader/README.md)
and [command-by-command results](manual/browser/installed-readers.md) for
[V03](#V03). On Debian 13, Orca 48.1 dispatched the expected names, roles,
positions, error and recovery for 34 command groups each in Chromium and
Firefox. The two panel descriptions differ. Keep the native, Windows and
macOS rows separate. No accessibility-tree probe earns a speech result.

Run `python3 -m unittest scripts.tests.test_reader` for the parser and
markup contracts. The [loopback exchange](../scripts/browser_component_exchange.py)
checks that clearing two numeric controls marks Weight first, advances to
Drug concentration after the first repair, clears the invalid state after
the second and returns 0.900000 mL/hr. It runs separately from Orca.

### Semantic control tokens

[#713](https://github.com/ryancinsight/metis/issues/713) maps one
[catalog](../scripts/design/README.md) to preset native panels, the authored
form, the localized gallery and the external workbench stylesheet. After a
catalog edit run `python scripts/control_tokens.py --write` and update the
[responsive captures](manual/browser/responsive.md) if the CSS changed.

```sh
python scripts/control_tokens.py
python -m unittest scripts.tests.test_browser_tokens
cargo test --locked -p metis-frontend --test control_tokens
cargo test --locked -p metis-frontend --lib presentation::theme
cargo test --locked -p metis-app disabled_copy
python scripts/browser.py build
cargo build --locked -p metis-app
python scripts/browser_tokens.py --engine chromium --headless --driver-url http://127.0.0.1:9515 --app target/debug/metis-app
```

The final command needs a running WebDriver. Use Firefox with geckodriver
on port 4444 or `--engine webkit` with safaridriver on that port. Omit
`--headless` and `--app` for Safari. The [browser measurement](../scripts/browser_tokens.py)
opens the actual WASM workbench. Light, dark, high contrast, then light
exercise the same document. Compare computed values to the source and sample
element PNGs before and after keyboard focus. Safari reported
`InvalidStateError` in the asynchronous scan with both a [Blob](https://github.com/ryancinsight/metis/actions/runs/52049061725/job/160939907521)
and a [same-origin image](https://github.com/ryancinsight/metis/actions/runs/52054180121/job/160962482455).
Decode the original element bytes with the [bounded PNG reader](../scripts/native_capture/images/png.py)
outside the page. Reverse the PNG filters at the encoded stride before
adding opaque alpha to RGB screenshots. Native frame files still require
RGBA. Reject implicit transparency keys and unsupported color profiles.
Check the normal Commands label and disabled Submit label against their
painted backgrounds. The optional service adds enabled Submit in all three
palettes with a real session on port 8765. The CI matrix requests those
extra samples on Chromium and Firefox.

| Surface | Measured spacing at unit scale | Visible focus | Disabled transition |
| --- | --- | --- | --- |
| [Native panel](../crates/metis-frontend/tests/control_tokens.rs) | 8 px between buttons, 6 px in compact dark | Two inset pixels with paper on both sides | Tab skips disabled Apply |
| [Software form](../crates/metis-frontend/src/presentation/theme_tests.rs) | 8 px between 44 px tall toolbar controls | Two pixels outside a two-pixel gap, preserving shadow underneath | Session loss disables Copy and restores its focus to Commands |
| Browser at 16 px root | 8 px between toolbar controls, minimum 44 px height | Three outline pixels, two pixels of surface, then border | Unbound Submit is disabled and opaque |

Require the exact computed CSS gap and a shared toolbar row. Measure the
distance independently from both left coordinates and the first width.
Firefox can round those three values separately to binary32. Bound the
difference by the sum of their half-ULPs, then report the raw distance.
The [Firefox regression](https://github.com/ryancinsight/metis/actions/runs/52039569644/job/160915913301)
measures 8 minus 2⁻¹⁶ px at a button width of 120 + 49/60 px. The test
rejects a displacement of 1/60 px in either direction.

Decode opaque sRGB samples to linear light. With relative luminance
`L = 0.2126 R + 0.7152 G + 0.0722 B`, compare
`(max(L1,L2) + 0.05) / (min(L1,L2) + 0.05)` before rounding. Require
at least 4.5 for text including the disabled labels and 3 for focus against
the adjacent surface. The browser reference ratios in light, dark and high
contrast are 5.42, 7.54 and 19.56 for focus, and 4.54, 6.58 and 11.54 for
disabled text. A correct outline declaration alone cannot detect a covered
ring. The physical scan must change the expected rows and preserve both
neighbors. These checks cover application palettes. Installed forced colors,
screen readers and custom palette overrides need their own measurements.

### Localized control gallery

[#714](https://github.com/ryancinsight/metis/issues/714) exercises the same [Rust export panel](../crates/metis-starter/examples/localized_gallery/model.rs)
in a software framebuffer and the browser DOM. With no items selected, activate
Export to get a validation message. Switching language recomputes the message
from a template and its named argument. Dismiss clears the error, disables
itself and returns focus to Export. Contrast changes the palette and the
label of the contrast button. Control IDs always stay `export`, `dismiss`,
`language` and `contrast`.

```sh
cargo test --locked -p metis-platform --lib typeface::faces
cargo test --locked -p metis-starter --example localized_gallery
python scripts/browser_gallery.py --build
python scripts/browser_gallery.py --engine chromium --headless --driver-url http://127.0.0.1:9515
```

Use the [starter prerequisites](../crates/metis-starter/README.md#run-it)
and a running WebDriver for the last command. The browser matrix runs the
[driver](../scripts/browser_gallery.py) with Chromium, Firefox and Safari.
For manual inspection run
`python -m http.server 8000 --bind 127.0.0.1 --directory output/browser/gallery`
and open [the gallery](http://127.0.0.1:8000/). Add `?missing` and switch
to Hebrew to exercise a missing Export translation. Only that row uses the
English source and left-to-right direction. The view records the missing key
in a tracing warning and exposes it to the driver as `data-missing`.

- The [software tests](../crates/metis-starter/examples/localized_gallery/tests.rs)
  compare all pixels against direct painting with independent strings, line
  breaks and origins at 216 and 480 px. They also check semantic names, actions,
  tab order and pointer hits. Across every integer width in that range, a run
  of `u` font units fits on one line iff `16 × u ≤ 1000 × (width − 52)`.
  Two 12 px paddings and a 2 px border on each side consume 52 px. The
  English and Hebrew export labels first fit at 385 and 383 px respectively.
- The browser probe reads visible text and WebDriver computed labels after
  each transition. It checks every non-space character's visual progression,
  text rectangles, line count, focus border, disabled state, original DOM
  handles and the delivered command count and ID. Both fonts and their
  licenses come from the [existing bundle](../crates/metis-platform/fonts/mplus/README.md).
- At `29077d20`, aleph painted the same frame as an unsupported character.
  The [font tests](../crates/metis-platform/src/typeface/faces/tests.rs)
  now check distinct ink, glyph indices and advances from fontTools 4.69.1
  for the 27 Hebrew letters in both weights. The software example wraps
  before ordering each unpointed Hebrew line. Mixed runs, combining marks,
  installed screen readers and OS contrast preferences require separate tests.

### Japanese identifier coverage — 2026-12-17

For [#695](https://github.com/ryancinsight/metis/issues/695), the 800 × 600
native driver sets each synthetic value in a fresh form and checks the model,
accessibility tree, semantic value and rendered field. In debug and release,
東京 and 大阪 differed at 0 pixels on `875e913a` and 275 with the
[fallback](../crates/metis-platform/fonts/mplus/README.md). The Latin pair AB
and CD differed at 158 on both builds. Each Latin frame matched its baseline
byte for byte. The test requires differences inside the field.

The two weights use independently derived fontTools 4.69.1 glyph IDs, widths
and quadratic areas. The original 5,497 mappings per weight decode and fit
the primary metrics. Check mixed runs, clipping and pointer midpoint ties
at 96 and 144 DPI. A reversed contour in 赤 exercises the winding rule
against independent point sampling. Flat coordinates in 乭 remain exact.
The sweep agrees with a full scan at shared vertices and adjacent floats.
A local release comparison of 112 complete buffers across both weights and
eight sizes from 1 to 1,024 px found zero changed bytes in 236,986,736.
This evidence covers software rendering. Installed IME and assistive
technology journeys remain open.

### Antialiased TrueType text — 2026-09-22

The software renderer draws text from Atkinson Hyperlegible Regular and Bold
through its own TrueType parser and exact-area rasterizer
([ADR 0047](adr/0047-truetype-text.md)); the 8 × 16 bitmap font is gone.

The oracle is fontTools 4.61.1 reading the same files. Glyph ids and
advances for nine characters per face, including the composite `é`, match it
exactly, and rasterized coverage totals match its analytic outline areas
within the flattening bound — the 1/256-pixel chord tolerance times the
flattened perimeter — at 11, 16 and 37.5 pixels and three fractional origins.
Drawn black-on-white runs darken the surface by those same areas, within that
bound plus half a level per inked pixel.

Area accumulation is exact only without overlapping contours. A test walks
dense rows of every simple glyph of both faces and finds the winding number
never exceeds one, proving that premise; composites, whose components can
overlap, are rasterized by the nonzero rule on 64 rows per pixel and match a
point-sampled winding reference on the same rows within half a sample column
per edge crossing. A font assembled byte by byte checks every component
transform branch against hand-derived bounds and determinant-scaled areas and
rejects out-of-range and cyclic components. Truncated and mutated copies of
the regular face fail with typed errors; none panic.

The oracles were shown to bite: dropping implied on-curve midpoints fails the
area test, shifting a `cmap` delta fails the mapping tests, swapping the 2 × 2
matrix entries fails the placement test, routing composites through
accumulation fails the union test, and recoloring the ready badge red fails
the status-color test.

An independent review of the first delivered form found composite overlaps
counted twice (up to 0.31 of a pixel too dark on `Å`), a test that claimed ink
stays inside the advance, work continuing past the segment bound, and glyphs
overhanging the right edge dropped. Each is fixed with a test that fails
without the fix. The review also verified the character map for every Unicode
scalar and the outlines and advances of all 369 glyphs per face against
fontTools.

Two status-color probes read one pixel of a bitmap glyph. At 12 pixels an
antialiased stem may never reach full coverage, so they now classify every
pixel of the status run's line box by its nearest candidate color; the first
version compared only against the background and failed, because pure red is
slightly nearer the green state color than the dark header is.

The demo form now carries a type scale — a 22-pixel title, 16-pixel section
headings, 14-pixel rows and control labels, an 18-pixel rate and 13- and
12-pixel secondary lines — that the bitmap font, which drew every size from 8
to 27 pixels identically, could not express.

Two gate scripts carried the bitmap metrics as well: `visual.py` validated
captured text rows as eight pixels per character and sixteen per line, and
pinned the capture's font label. Captured rows now carry the size and the
run's measured width and line height, and the gate checks those for clipping.
The embedded typefaces join the fixture provenance, since they decide every
text pixel, and the source digest covers each crate's `fonts` directory.

### Gaussian box shadows — 2026-09-22

`box-shadow` is admitted for one outer shadow and painted as CSS Backgrounds 3
§6.1 specifies: a Gaussian of standard deviation half the blur radius, cast
from the border box, clipped inside it and painted below the background
([ADR 0046](adr/0046-gaussian-box-shadows.md)).

The oracle is the specification's own tolerance. §6.1.2 accepts any image
whose pixels lie within 5% of the Gaussian result; the corner test compares
the rendered shadow against a continuous reference — exact along x through the
normal distribution, a 1000-row midpoint rule along y — for blur 1, 2, 3, 4, 8
and 16 with a 12-pixel radius, at every pixel for the three smallest, and every
pixel lies within 5% of full scale plus half a level of rounding. Read as
relative error the tolerance is unsatisfiable at 8 bits, since a pixel
expected at 0.4 levels must round to 0 or 1. On a straight edge the discrete
kernel is exact, so that test asserts the closed form within half a level plus
the kernel's truncation bound, `255 · 2Φ(−3.5) ≈ 0.12` levels. The region
decomposition — running-sum intervals away from the arcs, a ring of arc rows
integrated as slabs near them, 1024-column tiles — is checked within one level
against a direct evaluation of every slab for every pixel with independently
computed Gaussian masses, across a narrow shape, a shape of height `2r`, a wide
shape, a shape partly off the surface, square corners, a one-pixel blur on an
arc, a one-pixel crescent and a shape crossing a tile boundary. A zero blur
equals `fill_rect` of the offset shape outside the border box, pixel for
pixel. Extreme geometry at the `i32` limits paints nothing when the blurred
extent misses the surface or the border box covers it.

An independent review of the first delivered form failed it: convolving the
antialiased coverage mask adds a pixel-wide box on each axis at the arcs, and
at a one-pixel blur the worst corner pixel sat 15.6 levels from the reference
against a 13.25-level bound. The review also measured a scratch ring of 7 KB
per visible column at the maximum blur, allocated even for square corners.
Arc rows are now integrated as `S` slabs. A second pass showed the slab error
is first order near the flat apex of large arcs, up to half the largest slab
weight, and reached 13.16 of 13.25 permitted levels at `σS = 4` on a
67-million-pixel radius; `S` is now the smallest power of two with `σS ≥ 8`,
bounding it at 6.35 levels, and a test on radii of 200, 1,000 and 5,000 asserts
that bound. A one-pixel blur on a 12-pixel radius measures 0.5 levels; the ring holds `min(2K + 1, 2r)` arc rows of one
1024-column tile, at most 7.3 MB whatever the surface. The new extreme-geometry
test found a conversion panic on local columns past `i32::MAX`, fixed here.

The oracles were shown to bite: setting σ to the blur radius fails four tests,
and forcing one slab per arc row fails the corner test at a one-pixel blur.

`fill/elevated_card_stack` (eight 520 × 72 cards, 16-pixel blur, 1280 × 800
surface, pinned cores 2 and 3) measured 11.9 ms for the first per-pixel
formulation, 3.49 ms for the coverage-mask form and 2.49 ms [2.48, 2.50] for
the slab form. Host load rose during that last run; the identical-code control
`fill/rounded_card_stack` held at 204 µs against 202–208 µs before, so the
pinned cores were not disturbed.

The demo form casts elevation by role: a 4-pixel lift under controls, a
10-pixel blur under the cards, the header's own-colour 12-pixel blur, and the
strongest, 20 pixels, under the floating command menu.

The seven regenerated form captures keep their semantic projections unchanged
in the visual report; only pixels move. Inspected at full size and at
three-times magnification against the previous baseline: the header, both
cards and the controls lift off the page with a soft falloff, control shadows
land on the navigation band, the arcs stay smooth with no banding or seam where
the closed-form and arc-row regions meet, and no element moves. Regenerated
after each review revision, the captures moved by at most one level per pass,
in 164 and then 118 pixels of the 480,000 in the base capture.

### Demo form adopts the admitted declarations — 2026-09-22

The authored clinical screen now uses what the renderer paints, so the
demonstration shows the capability rather than describing it. The header, the
navigation band, both cards and every control carry a corner radius; the screen
title, both card headings and the rate output carry bold weight; the controls
declare a 44-pixel minimum height and centre their label inside it; and the
submit control takes a fixed width centred in its row instead of stretching
across the card.

Every declaration here was rejected by the style contract until this week, so
the capture is the end-to-end evidence: authored markup, through parsing,
layout and paint, to pixels. The regenerated captures were inspected at
four-times magnification — the card arcs are smooth, the one-pixel border
follows the arc rather than cutting the corner, bold headings are visibly
heavier than the body labels beside them, and control labels sit centred in
their hit target.

Label text is deliberately unchanged. `[ SUBMIT CALCULATION TO BACKEND ]` and
`[ COMMANDS ]` carry bracket decoration that stood in for a button affordance
the renderer could not paint; with a rounded, centred control at hit-target
height the brackets are redundant, but the strings are oracles in the native
accessibility journey and the semantic baseline, so removing them is a
coordinated change filed as METIS-FORM-LABELS-001.

One test changed, with its derivation. `dpi_event_repaints_and_scales_the_submit_hit_region`
asserted that the hit region's left edge grows with the display scale. That
held only while the control was left-aligned at a scaled padding offset. A
centred control sits at half the space its card has left over, and on a fixed
physical surface the control grows faster than that card, so its offset falls
as the scale rises. The assertion was incidental to the test's subject; it now
asserts the region scales on both axes, which is what the name claims.

### Authored minimum-size evidence — 2026-09-22

`min-width` and `min-height` are admitted and raise the used extent of an
element. A minimum resolves on the same length grammar as `width`/`height` —
pixels, percentages against the available extent, and `auto` meaning no
minimum — and is display-scaled identically, so a minimum and an extent written
the same way resolve to the same number. It applies after the declared or
automatic value resolves, so it raises an automatic extent as readily as a
declared one.

The tests assert the raising behavior rather than the plumbing: a minimum above
the resolved extent raises it on both axes and one below leaves it unchanged; a
minimum raises the automatic height of an empty element, which is otherwise
just its edges; a percentage minimum resolves against the available extent; and
a minimum scales with the host display scale exactly as width and height do.

One assumption this exposed is worth recording: an element with no declared
width is `auto` and already fills its available extent, so a width minimum
below the viewport never binds on such an element. The scaling test declares a
small width so the minimum is what decides the result.

`justify-content` and `align-items` keep their typed rejection; the
programmatic-rejection test now exercises `justify-content`. They redistribute
free space between items rather than sizing one box, which is a separate layout
capability under its own item.

No golden capture changes: no authored surface declares a minimum yet.

### Authored font-weight evidence — 2026-09-22

`font-weight` is admitted for the two weights the renderer can paint and
reaches rasterization. `GlyphWeight::Bold` smears each glyph row one column
toward the trailing edge of its cell rather than carrying a second glyph table,
so the authored table stays the single source of the letterforms.

The safety argument is a property the table already had to satisfy. Bits pushed
past the last column are dropped, so a bold glyph cannot reach into the next
cell; and because no glyph paints the leading column in either weight, the
one-pixel gap at the `FONT_WIDTH` advance survives. The test asserts both: bold
sets strictly more pixels than regular for every glyph that has any (over
eighty of them), and no bold row touches the leading column. A rendered run
additionally confirms the advance is unchanged, so a weight change never
reflows a line.

Adding the weight as an eighth parameter tripped the argument-count design
lint. The lint was right: the device scale and the stroke weight are parameters
of a text run, not separate functions. The run's presentation now bundles into
`TextStyle`, and `draw_text` has one entry point where `draw_text` and
`draw_text_scaled` were parallel variants a parameter covers.

Layout maps the authored `FontWeight` onto the platform weight and carries it
on the text command. An end-to-end test lays out the same markup at `normal`
and at `bold`, asserts the emitted command carries the matching weight, and
asserts the bold render paints strictly more pixels.

The subset is deliberately bounded: `normal`/`400` and `bold`/`700` are
admitted, and `500`, `lighter` and `bolder` are typed errors. Rounding an
unpaintable weight to the nearest paintable one would be exactly the silent
drop [ADR 0013](adr/0013-strict-style-contract.md) exists to prevent.

With this, the software renderer covers both shape affordances the browser
stylesheet already used — rounded corners and bold text — against the shared
palette tokens. `justify-content`, `align-items`, `min-width` and `min-height`
remain rejected; each needs layout semantics rather than paint semantics.

### Authored border-radius evidence — 2026-09-22

`border-radius` is admitted by the software renderer's style subset and reaches
paint. It parses as a nonnegative pixel length on the same grammar as `gap` and
`border-width`, scales by the host display scale, and clamps to half the shorter
side of the laid-out rectangle — a bound that can only be applied after child
layout, because an automatic height is not known before it.
`DisplayCommand::FillRect` and `DrawBorder` carry the value, so the border
follows the same arc as the fill it encloses.

The end-to-end oracle is a rendered comparison rather than a field check:
authored markup with `border-radius: 10px` and the same markup without it are
laid out and painted to two framebuffers. The square fill paints its extreme
corner, the rounded one leaves the background there, both keep the centre and
the straight-edge midpoints, and the rounded corner carries partially covered
pixels. Layout tests additionally assert that the authored radius reaches both
the fill and the border command, and that an oversized request clamps to half
the shorter side instead of failing.

`justify-content`, `align-items`, `min-width`, `min-height` and `font-weight`
keep their typed `ERR_INVALID_CSS_STYLE` rejection; the programmatic-rejection
test now exercises `min-width`. [ADR 0013](adr/0013-strict-style-contract.md)
carries the dated revision recording why the rejection lifted for this one
property.

This closes a parity gap rather than adding decoration. The browser stylesheet
already rounds cards at `0.75rem`, menus at `0.55rem` and controls at `0.4rem`
against the same palette tokens the software theme uses, so the framework's two
render targets shared colors while only one of them could paint a radius.

### Rounded rectangle paint evidence — 2026-09-22

`fill_rect` and `draw_rect_outline` take a validated `CornerRadius`. A square
radius takes the existing span path and a test asserts the framebuffer is
bit-identical to `fill_bounds` over the same rectangle, so every existing
capture and pixel oracle is unaffected. A rounded radius composites through one
scanline routine that fills the area inside an outer shape and outside an
optional inner shape; a border supplies the outer shape inset by its width, so
the border follows the same arc as the fill it encloses.

Horizontal coverage is exact within each sampled row and the vertical direction
is integrated over sixteen subsamples. Three column classes bound the work:
columns every subsample covers completely are filled as a span, columns the
inner shape covers completely contribute nothing and are skipped, and only the
transition bands take the per-pixel path, so per-pixel cost is proportional to
the radius rather than the width of the shape.

Eight tests cover the contract: radius clamping to half the shorter side,
bit-identical square output, corner clearance with a fully covered centre and
straight edges, antialiasing with horizontal and vertical symmetry, a border
whose interior keeps its background, a radius clamped past the shape, empty and
off-surface geometry, and a transparent source.

No golden artifact changes here. A rounded panel was rendered and inspected at
four-times magnification during development — the arcs are smooth, the border
follows them and the interior stays clean — but the `image` example emits a
golden-compared artifact, and enlarging it by a quarter to carry a
demonstration the next increment supersedes is not worth the tracked bytes.
The authored form captures regenerate once, under review, when
METIS-RASTER-ROUND-002 makes surfaces actually round.

The committed differential test is the oracle for the classification itself:
`span_classification_matches_the_coverage_definition` composites fills and
borders through `composite_shape` and through a reference that evaluates the
coverage definition per pixel, and asserts the framebuffers are equal across
sizes, radii, border widths, origins and both destination-alpha regimes. A
translucent rounded border additionally asserts no pixel exceeds one pass of
its source, since compositing a pixel twice compounds opacity in a way an
opaque source hides.

Cost, measured through `scripts/bench.py` on the same pinned configuration as
the span-fill evidence:

| Case | Time |
| --- | --- |
| `fill/card_stack` (8 square cards, fill and border) | 15.62 us |
| `fill/rounded_card_stack` (the same cards at radius 12) | 198.12 us |

Rounding costs about 12.7 times the square path for the same rectangles. It
remains about seven times faster than the square path measured before the
span-fill change (1.3631 ms) and is roughly one percent of a 60 Hz frame
budget, so the arc integration is affordable at interface sizes.

The display commands still pass `CornerRadius::SQUARE`, so no authored
declaration changes and `border-radius` keeps its typed rejection under
[ADR 0013](adr/0013-strict-style-contract.md). [ADR
0043](adr/0043-rounded-rectangle-paint.md) records the paint contract and names
the follow-up that admits the declaration.

### Software renderer lowercase glyph evidence — 2026-09-22

The bitmap table mapped both cases of every letter to one uppercase bitmap, so
authored mixed-case text rendered in capitals regardless of its content, and
fifteen common ASCII punctuation marks fell through to the replacement box.
Each letter now carries its own lowercase bitmap on the shared baseline: the
x-height band is rows 4 to 9, ascenders start at row 2 and descenders run
through row 11.

`metis-platform` asserts the contract rather than the artwork: every letter
renders a different bitmap in each case and neither case is the replacement box
or blank; ascender, x-height and descender letters occupy their documented row
bands; every added punctuation mark differs from the replacement box; unmapped
characters still render it; and no glyph paints the leftmost column of its
cell, so a glyph cannot touch its neighbour at the `FONT_WIDTH` advance.

Rendered evidence is reproduced by the committed example, which paints the
authored form through the production framebuffer:

```powershell
cargo run --locked --example presentation
```

At revision `HEAD` the emitted `output/form.bmp` shows `Patient Demographics
and Drug Prescription`, `Drug Concentration: 4.00 mg/mL` and `Target Dose:
0.500 mcg/kg/min` as authored, with visible descenders on `g` and `p`. The
surfaces whose source text is genuinely uppercase — the header, the session
badge and the command labels — are unchanged.

The window captures recorded in the [native capture
manifest](manual/images/native-captures.json) are provenance bound to revision
`0c8bcc32911c087bf686588cd4a7c56a29d0b92e` and remain valid for it. Their
`observed` text is capitalized because that revision predates this change; they
are historical records, not a current expectation.

### Software rasterizer span-fill evidence — 2026-09-22

`crates/metis-platform/benches/rasterizer.rs` is the first committed measurement
instrument for the software renderer. `scripts/bench.py` builds it through the
same neutral workspace the gate uses, pins the timing process to reserved
performance cores at raised priority, records the host load either side of the
run, and terminates the suite if it exceeds the committed 300-second budget.
The gate runs the same binary in single-iteration `--test` mode only; wall-clock
comparison stays on the controlled local machine.

The measured surface is the 1280x800 physical extent used by the V12 fixtures.
Before and after values are medians of pinned runs on an Intel Core Ultra 9
285K (24 cores, reserved cores 2 and 3), host load 22 to 47 percent:

| Case | Before | After | Ratio |
| --- | --- | --- | --- |
| `fill/opaque_full_surface` | 4.4057 ms | 52.26 us | 84x |
| `fill/translucent_full_surface` | 4.4175 ms | 3.0150 ms | 1.47x |
| `fill/card_stack` | 1.3631 ms | 15.49 us | 88x |
| `text/label_scale_one` | 14.107 us | 7.326 us | 1.93x |
| `text/paragraph_scale_two` | 561.73 us | 138.73 us | 4.05x |

Repeating the unchanged opaque case across four runs produced 52.26, 53.04,
56.66 and 58.92 microseconds, so this host drifts about six percent on identical
code; only differences beyond that spread are read as real. The translucent case
is stable to under two percent across the same runs.

Correctness is a differential oracle, not the timing: `metis-platform`
composites 512 randomized clipped rectangles over both transparent and opaque
destinations, and every supported glyph at three scales, through both the span
route and per-pixel `blend_pixel`, and asserts the framebuffers are equal. The
change is therefore bit-identical, not an approximation traded for speed.

### Windows UI Automation observations — 2026-12-17

[Issue 701](https://github.com/ryancinsight/metis/issues/701) records three
timeouts at the process limit. For the packaged WebView2 form, continue
to require the initial value `demo`, the exact edit `A11Y-V03`, the live
submit action and the terminal rate and audit text. Keep the 256-node
bound. A [UI Automation cache request](https://learn.microsoft.com/en-us/dotnet/framework/ui-automation/caching-in-ui-automation-clients)
batches the five properties for each returned element. Discovery uses
one observation for both controls and the tree. Full element references
keep the action patterns live. After editing, rediscover the field and
read its current value. After invoking, poll fresh status observations.

[The observation script](../scripts/native_capture/windows/observe.ps1)
runs as a file in `pwsh.exe` when installed, otherwise in the built-in
`powershell.exe`. The trace identifies the selected engine in `uia.engine`.
The driver sends the validated value over standard input and records
`uia.process_elapsed_ms` around the whole subprocess call. This measurement
includes OS process creation and teardown.
`uia.phase_starts_ms` records monotone elapsed milliseconds from inside
PowerShell for load, discovery, edit, submit, result and completion.
Subtract adjacent offsets for phase durations. The parent enforces 20
seconds for communication, including script startup and serialization.
Discovery and post-edit
polling each have an inner 15-second limit. Neither extends the outer
deadline. A timeout exposes only the last recognized phase and timestamp,
or reports the phase as unobserved when the temporary marker file lacks
a complete entry.
The real Windows job validates the controls. A pass cannot establish
screen-reader speech or eliminate the possibility of future timeouts.

### Windows UI Automation action evidence — 2026-09-21

The optional `scripts/python_native_accessibility.py` journey exercises the
visible production `metis-app.exe` through Windows UI Automation. It captures
the initial window, finds the real `Patient ID` edit and submit button, sends
`ValuePattern.SetValue`, invokes `InvokePattern.Invoke`, waits for a non-pending
backend result and captures the changed window. The runner bounds the tree at
256 named nodes, the value at 128 UTF-8 bytes and the PowerShell trace at 256 KiB;
missing controls, an unchanged value, a pending result or malformed output is a
failure. The command is:

```powershell
cargo build --locked -p metis-app --bin metis-app
$target = (cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json).target_directory
$binary = Join-Path $target "debug\metis-app.exe"
New-Item -ItemType Directory -Force output/native-uia | Out-Null
python -S scripts/python_native_accessibility.py `
  --command $binary `
  --argument=--metis-native-window --argument=60 --argument=2 --argument=0.2 `
  --initial-output output/native-uia/initial.png `
  --output output/native-uia/after.png `
  --manifest output/native-uia/trace.json
```

Local Windows evidence: process return code `0`; window `818×647`; DPI `120`;
10 named UI Automation nodes; `ControlType.Edit` / `Patient ID`;
`ControlType.Button` / `[ SUBMIT CALCULATION TO BACKEND ]`; value `demo` →
`UIA-PATIENT`; submit action `InvokePattern.Invoke`; result
`Backend Calculation Output Rate: 0.360 mL/hr (0.72 mg/hr)`; and changed pixels.
The initial PNG digest is
`60adf0767bb162e55ea9f21351b18a16d1c20aa870cad9c631abd3eb34109962`; the
after digest is
`54ccf53bda8713b130a50cf916d32c11b137c336fb271c80c1c3b9e6a47df1af`.
The locked build resolved all Moirai packages at merged PR [#414](https://github.com/ryancinsight/Moirai/pull/414),
revision `d7b38d7`; the standalone `Cargo.lock` SHA-256 is
`95bf4b497677c141308de3ad4d44e3be58e90a000d4eb48befb524779009c568`.
The focused locked native gate passed formatting, warning-denied Clippy and
32/32 `metis-app` nextest cases before this capture. It establishes the native
provider action and rendering path, not installed screen-reader speech, host
preference enablement or non-Windows accessibility.

### Windows WebView2 UI Automation control evidence — 2026-09-22

The same bounded runner accepts `--surface webview2` for the visible packaged
WebView2 form. Its Win32 focus step sends exactly two `Tab` actions before the
UI Automation query because WebView2 exposes its renderer accessibility tree on
keyboard traversal. The runner then finds the real `Patient reference` edit,
the `Submit calculation` button and the `result` status bar, applies
`ValuePattern.SetValue` with `A11Y-V03`, invokes the submit control with
`InvokePattern.Invoke`, reads the terminal status text and closes the process.
The trace is bounded to 256 named nodes, a 128-byte patient value and a 15
second UI Automation deadline.

```powershell
$target = (cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json).target_directory
$binary = Join-Path $target "debug\metis-app.exe"
New-Item -ItemType Directory -Force output/native-uia | Out-Null
python -S scripts/python_native_accessibility.py `
  --surface webview2 `
  --command $binary `
  --argument=--metis-webview --argument=60 --argument=2 --argument=0.2 `
  --patient-value A11Y-V03 `
  --initial-output output/native-uia/webview-initial.png `
  --output output/native-uia/webview-after.png `
  --manifest output/native-uia/webview-trace.json
```

The run used application revision `c29d8a3`, executable SHA-256
`86512d11fe28516ab9ad5dc2db4fb836c37d82402a756be7191f0a4f679061f2`,
WebView2 runtime `153.0.4234.32`, a 1024×768 client in a 1042×815 window at
120 DPI, and 29 named UI Automation nodes after focus priming. The value
changed from `demo` to `A11Y-V03`; the status bar exposed
`Rate 0.36 mL/hour; drug 0.72 mg/hour; audit 2`; and the process returned `0`.
The rendered page was separately checked through WebView2 `CapturePreview`:
1025×769 pixels, 12,883 bytes, SHA-256
`1b9c3bfde1c32c374edfcfab0303df3742c3772881d1c06aaf345b62e295282e`.
The bounded record is [`webview-uia.json`](manual/images/webview-uia.json).
This evidence establishes WebView2 rendering and Windows control behavior. It
does not assert spoken output or screen-reader certification; no screen-reader
process was started for this trace. No semantic or owning WebView2 host defect
was observed.

### Windows native Unicode and installed-IME evidence — 2026-09-22

The production `metis-app.exe` was rebuilt with `cargo build --locked
--offline -p metis-app --bin metis-app` and exercised by
`scripts/python_native_ime_capture.py` at Metis source revision
`6c0d553d48dc71bed0311c7c5ce813962eca153b`. The lock resolved all Moirai
packages at provider revision `0c2f752e28c6683d91440783a8b5967a78fa909d`,
which contains the surrogate-preservation correction. The measured binary
SHA-256 is
`d163fcf2b8c5189775a4ebb1d9d9cc30820a3ac64bc8564c254095c3545fdb9`; the
trace manifest is
`output/native-ime-measured/trace.json` with SHA-256
`bc1be3276628f450206f8b94ac0da60108fcf4353adaa9136ff9b585376ee0e`.

The host inventory returned only `en-US` with input-method tip
`0409:00000409`. The three direct Unicode fixtures used Win32
`SendInput(KEYEVENTF_UNICODE)` through a fresh production host and each
reported exact UI Automation value text and changed pixels:

| fixture | before value | after value |
| --- | --- | --- |
| combining mark `é` | `demo` | `demoé` |
| emoji `👩‍🔬` | `demo` | `demo👩‍🔬` |
| mixed direction `ABC אבג 123` | `demo` | `demoABC אבג 123` |

Each host capture used an 800×600 client area, 818×647 outer window and
120-DPI effective scale. The image SHA-256 pairs in fixture order are
`0935d4a2a53cde937e8eaf375f4f358c6ef4e25be6657bcca07efb70d7ff171b` /
`5f850a93fd4da172f07981a8c9a03241aa1c96b72b92cc7a87f59d4ace5a93ca`,
`0935d4a2a53cde937e8eaf375f4f358c6ef4e25be6657bcca07efb70d7ff171b` /
`0cccab7a86e47c63bbc4d34d1cec04f1503008fbebc724c0e3e02d2cc02ad03d`,
and
`0935d4a2a53cde937e8eaf375f4f358c6ef4e25be6657bcca07efb70d7ff171b` /
`56ffd6f65b5cb1e3cce64ba966dd5046be1717eaec74881681e7c362bcce4f12`.
These fixtures prove committed Unicode transport and rendering only; they do
not substitute for IME composition.

The same runner captured `cjk/before.png`, focused the real HWND, attempted the
Japanese layout and toggled the native IME. Both bounded `ImmGetContext` probes
reported `context: false` and `open: false`; the exact result was
`layout japanese did not expose an open installed IME (before={'context':
False, 'open': False, 'conversion': None, 'sentence': None}, after={'context':
False, 'open': False, 'conversion': None, 'sentence': None})`. The journey
therefore failed closed with no preedit, commit or cancel state captured. The
physical-key sequence is capped at 32 keys, UI Automation reads at 5 seconds,
and process shutdown at 10 seconds. V03's CJK preedit/commit/cancel acceptance
remains open until a CJK IME is installed and exposed by this host; no CJK
composition claim is made from this run. The procedure and measured command
are also recorded in the
[native manual](manual/native.md#exercise-the-installed-windows-ime).

<a id="V04"></a>
### V04 — Responsive layout and clipping

Exercise nested row/column and DOM flex/grid layouts, minimum/maximum sizes,
overflow/scrolling, alignment, theme and scaling. Use 360×640, 800×600 and
1440×900 CSS/logical viewports, at scale factors 1 and 2: these deliberately
partition narrow portrait, existing fixture and wide desktop, plus integer
high-DPI mapping. Assert box/clip/hit-target coordinates and no occluded required
controls. They are coverage points, not performance claims. Custom presentation
has explicit supported properties and returns `ERR_INVALID_CSS_STYLE` for
unknown or malformed declarations; browser semantics are not inferred from
similarly named custom enums. Add platform-specific fractional scale cases where
the declared host contract admits them. The Metis software renderer now covers
the Windows fractional cases in the component suite; physical host transitions
remain V05 evidence.

<a id="V05"></a>
### V05 — Desktop lifecycle and isolation

Run actual Windows, macOS, Linux/Wayland and Linux/X11 hosts. Open two windows,
transfer focus, resize/move across display scales, enter text with native IME,
navigate allowed/denied content, close/reopen and terminate during an in-flight
request. Capture real windows and error states; assert process/handle/task drain,
positive authorized IPC and independent unauthorized file/network/process denial
probes. OS windows cannot be replaced by browser screenshots. Engine/driver
requirements are recorded per host; cross compilation is not runtime evidence.

The 2026-09-11 Python-host increment adds a Rust-owned `NativeApplication`
facade over the Windows `NativeSurface`. The extracted release wheel built with
`python scripts/python_binding.py` and passed 22 value-semantic tests; the
free-threaded probe was skipped because no free-threaded interpreter is
installed. The suite includes two independent hidden windows and confirms that
closing one leaves the other usable. This is lifecycle evidence for the thin
binding only. Trusted installed-IME and visual two-window capture, plus
macOS/Linux provider evidence, remain open; the facade has no DICOM or viewer
authority, which remains in RITK.

The same revision also produced a visible Python-host capture through the
committed `scripts/python_native_capture.py` tool. The tool presented a
checkerboard RGBA frame, pumped the provider while GDI rendered the HWND, and
closed generation `0`. The inspected 336×279 window contains the 320×240
client frame and two bounded resize events; the exact image and SHA-256 digest
are recorded in [`python-native-captures.json`](manual/images/python-native-captures.json).
This closes only the single-window Python binding capture. Two-window focus,
native IME, resize/DPI journeys, broader OS permission enforcement and
non-Windows providers remain open under V05.

The same host path now presents a real RITK application frame. The capture tool
reads the public RITK CT/MIP PNG as bounded 8-bit RGBA input, validates its
checksums, dimensions and scanline filters, and presents the decoded pixels
through `NativeApplication`; it performs no DICOM parsing. The 1296 × 839
visible window contains a 1280 × 800 client area with four non-black panels
(axial, coronal, sagittal and axial MIP), and the source digest
`989a1f66b43a39ec753180cdd882b08e11adfc2ab4009c416a694c1fd12efe42` is bound
to the output digest
`678fc0741b505a2be2692c5f8a653fb56021a5207650b129b3f6c58114b6e605` in
[`python-native-captures.json`](manual/images/python-native-captures.json).
The source and client crop match exactly at window offset `(8, 31)` with zero
pixel differences.
The reviewed image is [`python-native-real-ct-mip.webp`](manual/images/python-native-real-ct-mip.webp).
The source is the public 409-file porcine-head phantom; private patient
captures use the same local command and remain outside version control.
Moirai's provider-side `WM_PRINT`/`WM_PRINTCLIENT` rendering is required for
the visible capture and is tracked by [Moirai PR #329](https://github.com/ryancinsight/Moirai/pull/329).

The native capture tool also has a bounded physical-monitor probe. It
enumerates attached Windows monitors, moves a real HWND to a selected work
area, waits one finite owner-queue turn, and records the initial and moved
images, effective DPI, fixed-point scale and pixel/scale-change flags. The
optional `--require-dpi-change` guard fails closed when the host has only one
monitor or both monitors use the same effective scale, so an unavailable
transition is never counted as evidence. The deterministic DPI mapping and
injected `WindowEvent::DpiChanged` tests remain the contract oracle; a physical
transition is accepted only from a host run that reports `dpi_changed: true`
and whose two images are inspected. This closes the capture seam while
retaining the explicit residual for hosts without a heterogeneous monitor
setup. The development Windows host used for this increment reported one
`3072×1728` monitor at `96` DPI; the real initial/moved captures were identical
(`a021194e4ef9406ee6789a9ea2eea00d25223e06d8d6f13e65975e9004acb442`) and
correctly recorded `dpi_changed: false`, so no physical
transition claim is made here.

### Fractional native display-scale mapping — 2026-09-13

The native adapter now converts each `WindowEvent::DpiChanged` value through
`DisplayScale::from_dpi`, stores it in `FrontendApp`, and repaints the same
framebuffer and layout used for hit testing. The fixed-point mapping resolves
96, 120 and 144 DPI to `1.000x`, `1.250x` and `1.500x`. Explicit pixel spacing,
automatic extents and bitmap text use the scale once; percentage dimensions use
the physical viewport once.

The focused Metis nextest run passes 93/93 tests (one test skipped) across
`metis-platform`, `metis-ui-lang`, `metis-frontend` and `metis-app`, including
typed zero-DPI rejection, fractional geometry/text assertions, repaint-state
retention, deterministic extreme-scale clipping, and the existing native
resize, close/reopen, IPC and process-isolation coverage. Warning-denied
Clippy and formatting pass for the same packages. This is deterministic
software/component evidence; the visible window capture records 96 DPI, so a
monitor move that changes the operating-system scale remains an open physical
V05 journey.

<a id="V06"></a>
### V06 — Asset and graphics gallery

Render known-color/alpha geometry, images, vector paths, fonts, transformed and
nested-clipped content, with aspect-ratio/orientation oracles. Include malformed,
oversized and inaccessible assets and media load/playback failure/teardown.
Capture both successful content and diagnostic states. Test custom GPU output
against the software/analytical reference using the declared raster contract;
device loss/recreation is a lifecycle test, not an opportunity for silent fallback.

Native PNG/JPEG evidence (2026-09-21): the [Windows asset gallery](manual/native.md#native-image-assets)
shows five discrete PNG transforms, eight JPEG/EXIF orientations, aspect-
preserving letterboxes, exact straight-alpha compositing and actual truncated
PNG/JPEG rejection. A visible Windows capture at 120 DPI contains an 800×580
client inside an 818×627 window. All 464,000 client RGB pixels at offset (9,38)
equal the asserted framebuffer BMP. The [capture record](manual/images/native-image.json)
binds the executable, source, capture and expected-frame digests. Decoder tests cover every fixture prefix and
single-byte corruption, every compressed-stream prefix and split, invalid
checksums, excess scanlines, trailing IDAT bytes, oversized dimensions/input,
rejected metadata and scoped-path escape attempts. Shared Consus JPEG
entropy decoding and EXIF/TIFF traversal cover sequential/progressive scans,
restart/refinement structure, both byte orders, all eight orientation values
and bounded directory references. Consus owns Huffman/arithmetic sequential and
progressive DCT decoding at eight/twelve bits, single-component lossless decoding
at two through sixteen bits, and nearest full-range display conversion. The
gallery additionally checks twelve-bit gray/RGB samples, arithmetic sequential
and progressive agreement, and arithmetic lossless samples before display.
The capture utility enters a scoped per-monitor-aware thread context, including
its worker threads, so geometry and GDI pixels use the same physical units.
This closes the admitted static
PNG/JPEG/native placement increment; clinical orientation, color management,
heterogeneous-DPI and the broader V06 media/GPU acceptance remain separate.

#### Synthetic frame diagnostics

[#716](https://github.com/ryancinsight/metis/issues/716) covers the software
[render cache](../crates/metis-frontend/src/presentation/cache.rs) and
[damage contract](adr/0051-damage-limited-repaint.md). Run the fixtures
with output capture disabled to see individual readings and totals.

```sh
cargo test --locked -p metis-frontend --lib presentation::diagnostics -- --nocapture --test-threads=1
```

The [meter](../crates/metis-frontend/src/presentation/diagnostics/cost.rs)
counts successful frame copies and layouts separately between presentations.
It uses document and focus revisions, viewport changes including round trips,
and pending damage. A batch that changes several of these keys counts once
under the combined cause.
Command bytes cover initialized slots, excluding spare capacity and shared
payloads. A private plane starts with every RGBA byte complemented. Running
`write_rgba8` there counts the destination bytes written even if the displayed
color stays the same. Dirty area counts device pixels in the clipped damage
rectangle. Reading twice leaves counters, pending damage and live pixels alone.

The [8 × 5 scene](../crates/metis-frontend/src/presentation/diagnostics/sequence.rs)
uses five commands per build, including two metadata entries. On macOS arm64
with Rust 1.97.0, all 280 pixel observations agree with fresh layout and
paint, retained RGBA and the independent opaque-destination blend rounded
after each layer. The four document changes dirty 2, 8, 10 and 1 pixels
in order. A separate [800 × 600 form run](../crates/metis-frontend/src/presentation/diagnostics/form.rs)
measures 15,428 RGBA bytes for a one-character edit and none on repetition.

| Cause | Frame builds | Layouts | Command bytes on arm64 | RGBA bytes | Dirty pixels |
| --- | ---: | ---: | ---: | ---: | ---: |
| Initial | 1 | 1 | 240 | 160 | 40 |
| Two unchanged renders | 2 | 0 | 480 | 0 | 0 |
| Two tint edits and two moves | 4 | 4 | 960 | 84 | 21 |

At (2, 1) the initial fill commands 0, 1 and 3 produce RGB (16, 32, 48),
(120, 24, 56) and (91, 85, 69). The [pixel replay](../crates/metis-frontend/src/presentation/diagnostics/pixel.rs)
samples coverage at the requested coordinate and reports painter order,
isolated source and before/after colors. It keeps at most 16 entries and
counts omitted contributors. Gradients, shadows, glyphs, images and unknown
effects lack internal attribution. Their visible outputs still participate in
replay and their kinds remain counted beyond the cutoff. The form redraw
test requests the first differing pixel on failure. All diagnostics compile
only under `cfg(test)`. These synthetic counts establish neither timings nor
device or browser behavior.

#### Incremental repaint comparison

[#715](https://github.com/ryancinsight/metis/issues/715) uses the
[#716 meter and contributor trace](#synthetic-frame-diagnostics) to check
[damage-limited painting](adr/0051-damage-limited-repaint.md). Run both
the manufactured sequence and the public form edits with

```sh
cargo test --locked -p metis-frontend --lib presentation::diagnostics::redraw -- --nocapture --test-threads=1
cargo test --locked -p metis-frontend --lib presentation::repaint_tests
```

The [retained path](../crates/metis-frontend/src/presentation/diagnostics/retained.rs)
keeps the cache, previous display list, framebuffer and RGBA plane. For each
document revision the [comparison](../crates/metis-frontend/src/presentation/diagnostics/redraw.rs)
calls `compute_layout` from scratch. It clears a new surface to the backdrop
and draws the complete list with no damage input. Both paths use the software
rasterizer. To detect shared mistakes the test also specifies each layer's
half-open box and painter order independently. It folds all covering colors
over the opaque backdrop using [integer source-over](../crates/metis-frontend/src/presentation/diagnostics/reference.rs)
with rounding after each layer.

All 1,330 pixel positions across 19 frames of 10 × 7 pixels agree in retained
color, presented RGBA, fresh color and independent arithmetic. Device bounds
also match for every visible layer. The 14 regional frames cover 324 dirty
pixels, the three full frames cover 210, and the two repeats transfer nothing.
The total is 2,136 RGBA bytes. Frame numbers start at zero.

| Frames | Change | Expected result |
| --- | --- | --- |
| 0–2 | Initial paint, repeat, grow the anchor by one row | Both boxes move down one row. Damage covers both old and new extents. |
| 3 | Raise red to a popover without moving either box | At (4,2) the order reversal changes RGB (165,119,179) to (198,105,152). |
| 4–8 | Set red alpha to 0, 1, 254, 255 and 128 | Recompute the overlap and expose blue at zero alpha. |
| 9–14 | Move blue across all four edges, fully outside and back | The fully offscreen move has a nonempty damage rectangle and copies no bytes. |
| 15 | Replace blue with green at equal command count | Repaint 24 pixels, including the vacated footprint. |
| 16–18 | Detach the red subtree, hide the last fill, repeat | Each shorter list repaints the whole surface. Uncovered pixels return to the backdrop. |

The first mismatch in frame and row order reports the coordinate, retained
and fresh values, RGBA bytes, independent result and both bounded traces.
The negative test corrupts presented (4,1) and retained (0,2) before an
unchanged frame and requires frame 1 at (4,1). Withholding the stacking or
removal repaint during fault injection first diverged at frame 3 at (4,2)
or frame 16 at (2,2), respectively.

On [the base](https://github.com/ryancinsight/metis/commit/0f90f18f0a5b3d7f2969d007702454003eda21ae)
the [form reference](../crates/metis-frontend/src/presentation/repaint_tests.rs)
replayed the painted list. Changing the page before the next render left
the reference at RGB (240,244,248) instead of (13,97,211) at (0,0).
The test now lays out the current document and rebuilds the focus ring
at the current display scale. These edits use no animation clock. GPU,
browser and timed animation parity require separate evidence.

#### Browser WebGPU recovery — 2026-09-19

The `canvas_recovery` example exercises `CanvasSurface` directly with bounded,
format-neutral RGBA8 frames. Edge 154.0.4258.24 on Windows reports an NVIDIA
Blackwell adapter, not a fallback adapter. At device scale 1, the initial
32×32 screenshot matches every opaque red/green reference pixel. The runner
destroys the device acquired by the provider and awaits its actual `lost`
promise (`reason = destroyed`). Explicit recreation acquires a distinct
device, configures the same canvas and draws the changed blue/white frame;
all 1,024 screenshot pixels match exactly. Retained input guard counts are
7 initially, 7 after recreation and 0 after stopping.

The baseline with Moirai `8a8daa60cca5484822c772bc6b574acaa8f133ad` exposes a
provider defect: drawing after confirmed loss still returns success. The
regression gate rejects that result before attempting recovery. With Moirai
correction `98579514ae96ca49475a7a0f14d47b65e6872a41`, it passes: the rejected
draw reports `Other: WebGPU device is lost`, configuration and upload device
sequences are exactly `[1, 2]`, and there are no uncaptured GPU errors.
WebDriver session closure succeeds. See [ADR 0036](adr/0036-browser-webgpu-canvas.md)
for ownership and the asynchronous observation limit.
Delayed `drawImage` readback returns transparent pixels on this browser;
the oracle checks decoded compositor PNGs without resizing or tolerance.
This establishes deliberate device-destruction recovery for opaque frames
on this browser/adapter only. Driver-reset recovery, alpha, vector parity,
other browsers, GPU memory and performance remain unmeasured.

Reproduce with `python -S scripts/browser_gpu_recovery.py --webdriver
http://127.0.0.1:9515 --browser-name MicrosoftEdge` after starting a matching
Edge WebDriver. The bounded, gitignored `output/browser/gpu-recovery/trace.json`
records the source/lock/WASM hashes and dirty-tree state; `initial.png` and
`recreated.png` are the inspected compositor captures. The initial pixel digest
is `531b42afea4ea2a6c8dac4c2bcb69b70d38b405f2256530effad6a4deb9991b9`;
the recovered digest is `c31e623eb32f125f8f9a1342cd10e7bd7e13978b30b907c9ccbb06f885adae43`.

<a id="V07"></a>
### V07 — Result explorer

Use seeded rows with stable identities. Sort/filter/select, expand a tree, scroll
past the visible range, stream an update and remove a selected item. Assert exact
ordered IDs, values, selected identity and empty/error outcomes; capture top,
middle, selected and loading/error views. Measure allocated visible rows and
subscriptions against explicit capacity. Do not equate a screenshot of a large
list with virtualization or bounded-memory evidence.

<a id="result-explorer-evidence--2026-09-08"></a>
### Result explorer evidence — 2026-09-08

The bounded explorer landed at `e34830f9cac9553dbe2357edcbed88eba0a94633` after the
implementation commit `56aae2b` and rustdoc fix `f93a556`. The shared
frontend contract owns typed rows, bounded patient labels and filters, exact
ordering, stable selection, group disclosure and an eight-entry visible page.

The exact-revision focused run `cargo nextest run -p metis-frontend --locked`
passed 10/10 tests, including the four explorer value-semantic cases. The
browser asset and plan checks passed 14/14 tests. The full `python scripts/verify.py`
gate passed on the pinned 1.97.0 Windows toolchain: supply-chain, format,
visual, plan, WASM libraries, browser assets, clippy, workspace build and
tests, Python binding, release build/tests, doctests, docs, example and the
capture-failure probe all returned their required outcomes.

The software visual report has seven existing form captures with zero changed
pixels and zero semantic differences; its fixture digest is `7fd54e7f34e0adc241bbc3710576b1f7aa07a78d02f528b2d6240b1c1219ed3f`.
A separate CUA trace inspected the generated browser page at
`http://127.0.0.1:8095/?cache=explorer-20260908` in a 1280×720 CSS-pixel viewport
at device scale 1.25. It showed the empty result card, live status, filter,
order select, table caption and disabled pager; changing the filter to `PT`
and `X` returned `Entries 0 of 0`, and keyboard deletion cleared it.

The CUA page had no configured backend bridge, so this capture does not prove
live-row rendering. Connected-service rows, native host rendering, and the
RITK DICOM result-history workflow remain required under V09.

<a id="V08"></a>
### V08 — Scoped services and recovery console

Exercise real file/dialog/store/audit, clipboard/menu/notification/deep-link,
network and sidecar operations as implemented. Pair every grant with a denial:
path/origin/argument escape, revoked grant, tampered record, expired request or
unsupported browser operation. Use temporary user-data fixtures and local test
servers. Capture user-visible outcomes and independently assert effects, audit
events, restart recovery and cleanup. No credentials or real patient data enter
the fixture, diagnostic trace or screenshot.

The loopback HTTP boundary is exercised by the `metis-backend` native suite:
the real Moirai TCP server completes a typed handshake followed by an
authenticated fragment request, serves an exact-origin CORS preflight, rejects
a mismatched origin and unknown route, and proves malformed or oversized
bodies, a disconnected peer and an idle peer's request deadline terminate
before application dispatch. The `metis-app` invocation suite also parses the
bounded `--metis-http-service ORIGIN PORT PRINCIPAL_HEX` role and its bounded
asynchronous `--response-delay-ms` probe. The generated `http-health.html` page
visually exercises the real cross-origin `/health`, binary handshake and
generation-bound fragment response, then records malformed, unauthorized and
stale-generation probes. The delayed service trace resets the page while
`/health` is pending and confirms that the new generation retains an empty
response, fragment and negative state after the delayed completion window. The
service binds the launcher-supplied principal: a handshake naming any other
principal receives HTTP 403 and never occupies the session slot. It retains one
session, replaced by the next valid handshake once its lifetime has elapsed, and
closes after a finite request budget.
This is local presentation transport evidence;
it does not claim public deployment, TLS, or DICOM behavior. DICOM parsing,
study selection, geometry and viewer state remain in the [RITK
workflow](../../ritk/docs/manual/dicom-workflow.md).

An in-app browser capture at the pre-change revision
`cadb684ca7c8bda3f1c873f93286871e620e6196` rendered the generated page and
reported `Authenticated fragment boundary ready`, `200 metis-http-ready`,
handshake `200`, fragment `200 (1 patch)`, accepted `session` action, malformed
`400`, unauthorized `401`, unchanged stale state and lifecycle generation `1`.
This remains the baseline visual evidence for one live browser surface; configured Chromium,
Firefox and WebKit WebDriver captures remain open and are not inferred from
this result.

The current increment at revision
`e6b84432bc8a94515f0a332592ff392127788f00` adds a second in-app browser trace
against the same loopback service with `--response-delay-ms 4000`. The page entered
`Probing the local Metis service…`, **Reset mount** advanced the lifecycle from
generation `1` to `2`, and after the delayed response window the page still
reported `Mount reset; the previous fragment generation is stale`, response
`—`, fragment `—`, and negative `—`. The screenshot showed the same controls,
the reset status and no prior fragment result. This is direct stale-completion
evidence for one browser engine; it does not claim cross-engine or provider
allocation proof.

The current live capture at Metis revision
`ed3806811f23271310cb04078dff55aba5c90944` reran the boundary in the Codex
in-app Chromium host at `http://127.0.0.1:8080/http-health.html` against the
loopback `metis-app.exe` service on port `8766`. The [provenance record](manual/images/metis-http-fragment-live.json)
records the executable digest, service command, 1704 × 944 JPEG hashes and
the exact observed states. The [success capture](manual/images/metis-http-fragment-live-success.jpg)
shows health `200`, handshake `200`, fragment `200 (1 patch)`, accepted
`session`, malformed `400`, unauthorized `401`, target rejection, unchanged
stale state and generation `1`. [Reset](manual/images/metis-http-fragment-live-reset.jpg)
advances to generation `2` and leaves response, fragment and negative fields
empty; [recovery](manual/images/metis-http-fragment-live-recovered.jpg)
accepts a new fragment patch on that generation. These are live viewport
artifacts from the real page, not generated images, and the probe carries no
DICOM bytes or patient identifiers. This closes the current in-app Chromium
visual increment only; configured cross-engine WebDriver, provider-private
allocation/listener counts, TLS and operating-system permission evidence
remain open.

The configured WebDriver follow-up now passes for Chromium-family Microsoft
Edge. At Metis revision `77b1c278d610562b04d138aea2d37b828ff097a5`, Edge
`154.0.4258.12` with WebDriver `153.0.4234.19` ran the fragment scenario at
device scale `1.25`, recorded a 1500 × 1074 CSS viewport, captured three
1875 × 1343 PNGs, and closed the session with `request_state: idle` and
`session_closed: true`. The [sanitized provenance record](manual/images/metis-http-fragment-webdriver-edge.json)
contains the semantic actions and hashes. The [success](manual/images/metis-http-fragment-webdriver-edge-success.png),
[reset](manual/images/metis-http-fragment-webdriver-edge-reset.png) and
[recovered](manual/images/metis-http-fragment-webdriver-edge-recovered.png)
captures show the same accepted patch, rejection probes, generation `2`
reset and remount state. This closes one configured Chromium-family driver
path only; Firefox/WebKit, provider-private allocation/listener counts, TLS
and operating-system permission evidence remain open.

The scheduled and manual Metis verification workflow now exercises this
scenario in the Chromium, Firefox and WebKit matrix jobs. Each job builds the
real `metis-app` HTTP service, serves the generated `http-health.html` page,
waits for the service health response, and uploads the bounded
`<engine>-fragment.json` trace plus its three PNG states. The workflow records
driver or service failures directly.

The native process provider now supplies the first executable slice of the
sidecar contract. `ScopedProcessProvider` accepts only a host-selected
absolute regular executable, a bounded argument-value allowlist and an
optional bounded environment; it requires `CapabilityScope::RUN_PROCESS`,
clears the environment by default and passes arguments directly without a
shell. A real test child proves value-bearing stdout, while a separate child
writes a secret token to the private stderr pipe: Metis returns the byte count
and never exposes the token in its output or debug representation. The same
suite rejects an unsupported argument and an insufficient capability, rejects
a relative executable and zero deadline, and terminates a blocked child under
the finite cleanup bound. This is host-boundary security evidence; it does not
claim an operating-system sandbox, descendant containment for
`DirectChild`, network/TLS policy or DICOM behavior. The remaining network
provider and broader sidecar lifecycle work stays on
[METIS-SERVICES-001](../backlog.md#METIS-SERVICES-001).

The scoped network provider now supplies the bounded native HTTP slice of the
sidecar contract. A host constructs ScopedHttpProvider with a finite HTTP(S)
origin allowlist; each request requires a NETWORK capability witness and is
validated before Moirai sends it. Hop-by-hop headers are denied, redirects are
disabled, and request, response and header budgets are finite. A real loopback
TcpListener exchange proves status, header and body values; rejection tests
cover invalid origins, URL fragments, forbidden headers, oversized bodies,
excessive headers and missing capability. Debug output does not expose URL,
header values or payload bytes. This evidence does not claim WebSocket policy,
certificate pinning, browser APIs, an operating-system network sandbox or DICOM
behavior; those residuals remain under
[METIS-SERVICES-001](../backlog.md#METIS-SERVICES-001).

The implementation is Metis revision `e02ad62c781000506738c2d34d842985d128137b`;
the locked full verifier for this increment passed all 26 named stages,
including the expected `PermissionDenied` capture-failure oracle, and the
focused platform run passed 42/42 tests with two intentional skips. The visual
stage reported zero changed pixels and zero semantic differences across the
seven existing captures after the lock-derived fixture digest was refreshed.

The native audit recovery path is covered by `metis-backend` unit tests and the
`audit_recovery` example. The example writes a real handshake record through
`BackendService::with_persistent_audit`, drops the service, restores the record
from the next process instance and probes a wrong checkpoint key. The probe
returns `ChecksumMismatch`; the snapshot contains only typed sequence/event
fields and chain hashes. Two fixed-size slots and a 1,024-record ring bound the
on-disk and resident memory. A local keyed snapshot is recovery evidence, not
proof of an independent remote or hardware trust anchor.

<a id="browser-fragment-hosted-cross-engine-evidence--2026-09-16"></a>
### Browser fragment hosted cross-engine evidence — 2026-09-16

Manual workflow run [35143857171](https://github.com/ryancinsight/metis/actions/runs/35143857171)
passed the Windows gate, parser fuzz campaign, lockfile, workflow, ADR,
asset-build and Chromium, Firefox and WebKit jobs. The browser artifacts bind
to Metis revision `d6e52068708b72becf2a4173d875a4b367789c6e`, which is included
in merged main `07fe83175b7952177199340ad078fd0cfd90f012`.

All three schema-1 traces report the same value-semantic sequence: health
`200`; authenticated fragment `200` with one patch; malformed `400`,
unauthorized `401`, target `rejected` and stale `unchanged`; reset with stale
state cleared at generation `2`; remounted fragment `200` at generation `2`;
and cleanup with `request_state: idle`, stale generation unchanged and
`session_closed: true`. The traces and screenshots are stored in the
[Chromium artifact 10465999174](https://github.com/ryancinsight/metis/actions/runs/35143857171/artifacts/10465999174),
[Firefox artifact 10466158759](https://github.com/ryancinsight/metis/actions/runs/35143857171/artifacts/10466158759)
and [WebKit artifact 10466530215](https://github.com/ryancinsight/metis/actions/runs/35143857171/artifacts/10466530215).

| Engine | Browser / host | CSS viewport / DPR | Three PNG dimensions | Artifact zip SHA-256 |
| --- | --- | --- | --- | --- |
| Chromium | Chrome 152.0.7977.82 / Linux | 620 × 237 / 2 | 1240 × 474 | `d4371804a4484642a577ebaa82b38fb7bdc9c5c0ad8ff05ddbfcc687563a960d` |
| Firefox | Firefox 155.0 / Linux | 576 × 276 / 2 | 1152 × 552 | `d601cc767cdba7e6d7353c15919565662d1af78a0cacfa33a1d181e253eb43cf` |
| WebKit | Safari 26.6.2 / macOS | 800 × 600 / 1 | 800 × 600 | `19bb72f285dd92552c523fa2a3b7c46fbf7c099fc22c16e1b88164c3b9f083fe` |

The PNG hashes are, in action order `authenticated-success`,
`reset-stale-generation`, `remounted-success`:

- Chromium: `c00d31345898f15e1ceb76b21d40e00c7ce51c9619afc313d0baa7d8c6560116`,
  `2476aee9b21de4b6c47ce39f68123a10f44439734b5c5ae99278f2addc5d4ed1`,
  `7c943f2c7a0ad051abe9b7d77e7e54aaeb666f683699b9e179c7f94862ef2b9d`.
- Firefox: `ce4b757d263341b346b59e0dfb3ebcdf472fb7f03b6f4138565aabfe8956b25d`,
  `286dae2bcb4a74b571be5ff3e3217022107346145198325eca3f7334562f546d`,
  `43a70999c84805c579ea546761e0d38b072e47deb1a81147303ed1f44c2f3f18`.
- WebKit: `c012d0ff34a0be7bd345fc9d332302062337d6048685327c84f6db7824adfe63`,
  `220e4f63210e16d88a984403bb839d3665f6c5139f9f6d3d27cef955643ec5c2`,
  `d5f334c1c8b7ac271cc1c5325433d7faf4781447134adfac98dd36245793b221`.

Chromium exposed `performance.memory` for bounded heap observations;
Firefox and WebKit reported it unavailable. This is cross-engine protocol and
render evidence, not a provider-private allocation comparison. The page has
no DICOM bytes or patient identifiers. RITK owns DICOM parsing, study
selection, geometry, viewer state and actual clinical pixels; its [saved-study
workflow](../../ritk/docs/manual/dicom-workflow.md#inspect-the-browser-canvas-visual-smoke)
contains the corresponding MRI gallery. TLS, operating-system permissions,
physical input, accessibility/IME behavior and provider-private listener or
allocation counts remain separate evidence requirements.

Revision bcd3a0c (2026-09-10) added explicit native assertions for a missing
session, an inadmissible method, the eight-session capacity boundary (since
replaced by the single launcher-bound session), the configured response-byte
limit and the bounded HTTP delay. Its focused `cargo nextest` run passed
114/114 tests across `metis-app`, `metis-backend`, `metis-core` and
`metis-web`; warning-denied Clippy passed for `metis-backend` and `metis-app`.

The authentication slice uses the Moirai provider with its TLS feature
disabled. `cargo tree --locked -p metis-core --edges normal` and the Metis
WASM check show the protocol graph contains only the provider's `hmac` and
`sha2` dependencies; `rustls` remains outside this graph. The frontend still
displays a received MAC without claiming it can verify that MAC. This is
dependency and value-semantic evidence, not a universal side-channel timing
proof or a security comparison with Tauri.

<a id="V09"></a>
### V09 — Migrated viewer and Tauri application

Pin a representative app and its command/event/channel/config/plugin inventory.
Run the same input traces against original and migrated builds, asserting
behavior and comparing relevant screens. Record the source/configuration delta,
retained JavaScript, Rust/WASM substitutions, unsupported target APIs and native
Metis implementations. Use a form/settings application and a document/result
explorer to exercise different native surfaces. Neither canvas resemblance nor
forwarding requests into Tauri proves migration completion.

The named viewer target is RITK's `ritk-snap`, inspected at the merged
Métis-host increment `2f2058062c56acf7baffcdb1a9ed170a7ab7cbcc`. Its original
path still uses egui/eframe, including the web canvas entrypoint, and the same
binary now exposes `--metis-native`; no Tauri dependency was found in its
manifest or workspace lock. It supplies the concrete egui migration scenario;
a separate real Tauri fixture still establishes Tauri API/configuration coverage.
Implementation and DICOM prerequisites belong to the
[RITK viewer item](../../ritk/backlog.md#RITK-SNAP-METIS-001) and its
[decision](../../ritk/docs/adr/0026-viewer-presentation-migration.md).
These are acceptance specifications, not a Métis viewer availability claim.

| Opening/display boundary | Required evidence |
| --- | --- |
| Actual input | Open a file, directory, DICOMDIR and browser-provided byte batch through their real host paths; select series explicitly. Mixed studies or tied series counts cannot silently combine. |
| Pixel decode | Known stored values, signedness, modality rescale and decoded color channels; pin the admitted transfer-syntax/photometric matrix, test each row and reject unsupported rows explicitly. A decoder's declared support is not runtime evidence. |
| Frames and geometry | Every expected frame is reachable; per-frame metadata is retained. Assert physical landmarks, spatial ordering, anisotropic spacing and oblique orientation; temporal frames are not treated as spatial slices. |
| Actual image | Axial/coronal/sagittal captures with known voxel/color landmarks, matching cursor readouts, orientation labels and aspect ratios; preserve RGB channels and admitted grayscale/VOI behavior. |
| Interaction and recovery | Series selection, slice/frame navigation, window/level, zoom/pan and linked cursor change the expected pixels/state. Failed replacement, cancellation, rapid study switching and close/reopen cannot display a stale study as current. |
| Host and resource bounds | Local file grants and invalid-reference denial, malformed/truncated data, unsupported syntax and bounded decode/task/buffer lifetime; real browser and native hosts are tested separately. |

Physical-coordinate oracles use DICOM PS3.3 2026c
[C.7.6.2](https://dicom.nema.org/medical/dicom/current/output/chtml/part03/sect_C.7.6.2.html),
including row/column spacing and patient-position/orientation mapping.
Grayscale oracles use
[C.11.2](https://dicom.nema.org/medical/dicom/current/output/chtml/part03/sect_C.11.2.html),
including distinct default LINEAR, LINEAR_EXACT and SIGMOID behavior where admitted.
The old renderer is a differential comparison, never the sole correctness oracle.

Required tests use small synthetic studies with known values and physical
landmarks; missing external datasets cannot turn a required test into success.
Source inspection found file-path dispatch, tied-series selection, frame-zero,
RGB display and grayscale coverage gaps, now owned by the RITK prerequisites.
The [RITK workflow manual](../../ritk/docs/manual/dicom-workflow.md) records
required synthetic file/byte pixel and coordinate checks, explicit acquisition
selection, DICOMDIR membership, failed replacement and session restoration,
plus real Windows egui/eframe and Métis-host captures with invalid-study
rejection. The merged [RITK PR 267](https://github.com/ryancinsight/ritk/pull/267)
keeps DICOM loading, decoding, geometry and viewer state in RITK and passes a
validated `PresentationFrame` to the format-neutral Métis native host.
RITK `8152f483` additionally verifies physical image proportions across layouts,
rotations and zoom, with explicit rejection of collapsed screen rectangles;
710 debug and 710 release viewer tests pass and the native capture is regenerated.
That is original-viewer baseline evidence. Remaining patient-coordinate fusion,
transformed measurements, media-directory semantics, resource bounds, frames,
color and grayscale gaps keep their RITK acceptance items; none are established
by a screenshot. The first Métis-host capture comes from actual RITK execution
and uses the same synthetic study, but it covers one frame handoff rather than
full three-view parity. Browser host input and native host input retain separate
verification requirements.

Metis does not implement a DICOM parser or volume model. Its browser file-drop
tests stop at the bounded named-byte handoff; RITK owns the subsequent scan,
decode, geometry, and medical display contracts. The first Métis native host
consumes the validated RITK frame without moving those semantics across the
repository boundary. The RITK
[DICOM workflow](../../ritk/docs/manual/dicom-workflow.md) is the authoritative
visual demonstration: it runs the real byte and filesystem loaders, asserts
exact pixels and physical landmarks, and compares all three slice captures to
reviewed images. Full migration captures must continue to consume that RITK
result through the presentation seam and must not duplicate the DICOM workflow.

The current Windows host has also been exercised with the saved MRI-DIR T2
series: 94 real DICOM files (49,807,236 bytes) decode in RITK and produce a
1280 × 800 axial/coronal/sagittal Métis framebuffer. The reviewed image and
machine-readable source/executable/image digests are in the
[RITK MRI provenance record](../../ritk/docs/manual/images/dicom-metis-real-mri.json)
and [manual capture](../../ritk/docs/manual/dicom-workflow.md#capture-the-saved-mri-study-through-métis).
This is public porcine-phantom data, not private patient data; the capture is
content-only and excludes operating-system chrome. It demonstrates the native
RITK-to-Métis frame path and does not close browser-driver, GPU, accessibility,
IME or cross-platform host requirements.

RITK's browser viewport increment now covers the same interaction boundary
for the real MRI study. PR [#535](https://github.com/ryancinsight/ritk/pull/535)
adds bounded zoom/pan state and inverse pointer mapping; PR
[#536](https://github.com/ryancinsight/ritk/pull/536) corrects image-edge
sampling. The focused locked replay reports 473/473 tests and the actual
94-file, 49,807,236-byte MRI study remains byte-identical at 1280 × 800. The
reviewed [browser controls capture](../../ritk/docs/manual/images/dicom-metis-real-browser-mri-edge-controls.png)
contains non-black axial, coronal and sagittal anatomy with the slice controls.
This closes the viewport-state consumer slice; it does not close WebKit
selected-file authorization, WebGPU adapter availability, physical file-manager
input, native IME/accessibility or matched GPUI/Tauri evidence.

The same public 409-file CT also has a complete visible-window capture for the
explicit `orthogonal-with-mip` layout. The 1296 × 839 image includes the
Windows frame and four real panels (axial, coronal, sagittal, and axial MIP).
Two independent launches produced the same digest; the [RITK provenance
record](../../ritk/docs/manual/images/dicom-metis-real-ct-mip-window.json)
binds the input file count and bytes, source revisions, executable digest,
panel counts, dimensions, and orderly close. This strengthens the native
window and framebuffer evidence while leaving physical browser input,
cross-engine drivers, GPU presentation, accessibility, IME, and other host
requirements as separate checks.

![Complete native Métis window for the saved public CT with axial MIP](../../ritk/docs/manual/images/dicom-metis-real-ct-mip-window.png)

The saved MRI-DIR T2 browser workflow is also recorded as a real-data visual
check. The packaged RITK WASM viewer mounted Métis in the Codex in-app Chromium
host, accepted 94 DICOM files (49,807,236 bytes), and reported non-black axial
(512 × 512; 190,836 pixels), coronal (512 × 94; 41,863 pixels), and sagittal
(512 × 94; 38,843 pixels) canvases. The three PNGs and their source revisions,
SHA-256 digests and bounded-drop record are in the
[RITK browser MRI provenance record](../../ritk/docs/manual/images/dicom-metis-real-browser-mri.json)
and [manual section](../../ritk/docs/manual/dicom-workflow.md#inspect-the-saved-mri-study-in-the-browser).
This is actual DICOM pixel output, not a generated image. It is a single
Chromium host using a bounded programmatic `DataTransfer`. The hosted chooser
matrix now repeats the same 94-file study on Chromium 152 and Firefox 155 with
the exact three-canvas pixel, file-hash, bounded-rejection, cine-rate and
teardown oracles; the [Chromium gallery](../../ritk/docs/manual/images/dicom-metis-real-browser-mri-cross-engine-chromium.png)
and [Firefox gallery](../../ritk/docs/manual/images/dicom-metis-real-browser-mri-cross-engine-firefox.png)
and [per-engine provenance](../../ritk/docs/manual/images/dicom-metis-real-browser-mri-cross-engine.json)
bind those runs. Safari 26.6.2 accepted the selection but rejected the first
bounded read, so its WebKit/SafariDriver authorization remains open. Physical
browser drag-and-drop and WebGPU remain separate; the current complete-window
cine capture is recorded by RITK run
[35487777698](https://github.com/ryancinsight/ritk/actions/runs/35487777698)
and its [current DICOM manual](https://github.com/ryancinsight/ritk/blob/main/docs/manual/dicom-workflow.md).
The same hosted RITK workflow also selected a display-only maximum-intensity
projection from the 94-file study. Run
[35500085568](https://github.com/ryancinsight/ritk/actions/runs/35500085568)
records a 512 × 512 projection with 110,028 non-black pixels and no projection
input listeners; the [reviewed projection capture](https://github.com/ryancinsight/ritk/blob/main/docs/manual/images/dicom-metis-real-browser-mri-projection.png)
is actual decoded output, while RITK owns the reduction and Métis remains the
format-neutral canvas host.
The mounted Metis host markup remains format-neutral: it exposes **Choose
files** without an `accept` filter. The RITK gallery consumer applies the
DICOM label and `.dcm,application/dicom` filter after mounting, so that hint
does not enter the Metis host contract.
RITK's current single-cycle Chromium raster job also exercises the
format-neutral host with a trusted window/level action. Hosted run
[35269645902](https://github.com/ryancinsight/ritk/actions/runs/35269645902)
accepted the saved 94-file MRI-DIR study (49,807,236 bytes), selected `Brain
T1` (centre `500`, width `800`), rejected six malformed preset indices, and
advanced all three frame generations from `142` to `143` with changed RGBA
digests. The trace records seven trusted select events and releases five
diagnostic listeners plus active input sources. The [machine-readable
provenance](../../ritk/docs/manual/images/dicom-metis-real-browser-mri-window-level.json),
[viewport capture](../../ritk/docs/manual/images/dicom-metis-real-browser-mri-window-level.png)
and [control capture](../../ritk/docs/manual/images/dicom-metis-real-browser-mri-window-level-controls.png)
are the visual evidence. The Chromium-window job passed; the same run's
WebKit file-read authorization and Chromium WebGPU adapter probes remain
separate host-capability residuals.
RITK PR #284 additionally records a local browser smoke of the packaged
`start_web_canvas` path: three synthetic Part 10 files were dispatched through
a browser `DataTransfer`, the host reported three accepted 654-byte files and
1,962 bytes read, and the RITK canvas returned a visible 4 × 2 RGBA frame. The
reviewed snapshot and exact evidence limits are in the
[RITK DICOM workflow](../../ritk/docs/manual/dicom-workflow.md#inspect-the-browser-canvas-visual-smoke).
The event is untrusted and this does not close trusted physical browser input,
cross-engine drivers, GPU presentation or full-window capture. RITK's merged
browser adapter now covers bounded pointer and wheel routing, including
orthogonal-axis dispatch and pointer-cancel cleanup; that code path remains
format-neutral in Métis and does not move DICOM authority into the GUI repo.

The same RITK viewer also exercises the pathless Windows folder-picker route.
The selected 94-file MRI-DIR T2 directory is decoded into the three planes
shown in the [reviewed picker capture](../../ritk/docs/manual/images/dicom-metis-picker-mri-window.jpg);
the [MRI provenance](../../ritk/docs/manual/images/dicom-metis-real-mri.json)
binds the executable, source revisions, input study and framebuffer. Cancel and
unreadable-study paths preserve the prior frame or return a typed error. Metis
returns only the bounded selected path and framebuffer; RITK retains all DICOM
scanning, decoding, geometry and clinical-display decisions.

The same real MRI browser run records the generated `wasm-bindgen`
`WebAssembly.Memory.buffer.byteLength` at three lifecycle points: 1,769,472
bytes at initialization, 1,835,008 bytes after mounting the canvases, and
404,160,512 bytes after RITK decoded the 94-file public study. The repeated
capacity observations are in the [RITK memory provenance record](../../ritk/docs/manual/images/dicom-metis-real-browser-mri-memory.json).
Those reload observations establish a committed linear-memory baseline only.
The same provenance now records the 2026-09-16 same-instance lifecycle run:
four cycles each for Chromium chooser, Firefox chooser and Chromium CDP drop,
all with 31 host / 21 consumer mounted guards, zero stopped guards and
404,357,120-byte capacity from the first decode onward. Every cycle passes the
file/pixel oracle and an independent RITK cine-trace validation. The bounded
growth gate compares exact per-phase capacity after two warmup cycles and
checks diagnostic-reference cleanup. Chromium heap samples are recorded
without forced GC; Firefox reports unavailable. Allocator-used bytes, heap
leak freedom, native-process, compositor, GPU and matched-framework comparisons
remain unmeasured; four cycles do not establish long-duration behavior.

Revision 2026-09-11 (format-neutral host comments): commit `8ea5935` changes
only ownership comments in the host boundary. The visual fixture provenance was
regenerated for that source revision; capture hashes, semantic records and all
visual assertions remain unchanged. The exact full gate passes at that
revision.

The format-neutral handoff follow-up removes the remaining browser-side DICOM
candidate and Part 10 marker decisions. Metis now reports bounded file metadata
and byte progress only; a RITK adapter receives the named bytes before any
format-specific scan or decode decision.

<a id="V10"></a>
### V10 — Developer and package lifecycle

`python scripts/verify.py` builds the distribution CLI and runs
`scripts/distribution.py` against its release executable. The workflow verifies
portable payload hashes, MSI inventory and two input-sensitive process sessions.
The application-entry acceptance additionally requires exactly one executable in
the demonstration payload while preserving distinct backend/frontend PIDs.
`python scripts/verify.py --install` additionally installs the generated per-user
MSI into a private directory, checks registration/shortcut and installed bytes,
runs both input cases and uninstalls while retaining a user-created sentinel.
The workflow retains one guarded `output/distribution/latest` directory and a
machine-readable report. The distribution demo harness's build command has a
300-second bound; the `metis package` Cargo child uses a separate 900-second
cold-workspace bound, exercised by the RITK consumer workflow. Application and
installer commands have a 60-second bound; the complete demo workflow has a
720-second bound. Native database tests use the ordinary nextest 30/60-second
budgets.
These checks cover the Windows x64 MSI increment, not the remaining lifecycle
requirements below. Native system calls are covered by host tests, not Miri.

The developer lifecycle increment adds a real `metis init` scaffold, a bounded
`dev --once` run and a Windows `dev --watch` loop. The focused locked nextest
run passes 25/25 tests, including manifest-preserving scaffold creation,
source/resource fingerprint changes, generated completion parity and linked
input rejection (the latter records Windows error 1314 when the host does not
grant symbolic-link creation). An end-to-end run creates the scaffold, compiles
the generated Cargo workspace with `--locked` and prints
`Métis application scaffold: ready`. An event-driven Windows host smoke starts
the generated entry, edits its source twice and observes two marker writes and
two reload messages; logs are kept outside the watched tree, so build output
cannot create a reload loop. A separate malformed-source run exits with status 1 and
reports Cargo's unclosed-delimiter diagnostic without launching an old binary.
These command-level checks do not claim a GUI viewport or DICOM behavior.
DICOM parsing, decoding and viewer state remain owned by RITK.


Create/build/run using the CLI, deliberately introduce a compile error, fix it
and exercise reload. Install locally built packages in isolated supported hosts;
verify launch, assets, update, interrupted/corrupt/signature-invalid update
rejection, recovery and uninstall without deleting user data. Capture real
installer/application/recovery screens with generated CLI help. Local package
tests do not authorize registry/app-store publication or production deployment.

<a id="V11"></a>
### V11 — Mobile interaction and permissions

On each supported Android/iOS target, rotate, change keyboard, edit with touch,
suspend/resume and revoke an application permission during an operation. Assert
state preservation or typed cancellation and actual permission enforcement;
capture portrait/landscape/keyboard/denial states. Record device/emulator and OS.
Desktop visual success never closes this scenario.
The pinned inventory identifies required Android/iOS capability pairs. An
explicit unsupported outcome documents a platform restriction only when that
pair is outside the admitted contract; it cannot close an unimplemented required
capability provided by the comparison target.

<a id="V12"></a>
### V12 — Resource, latency and fault evidence

Use the [synthetic frame diagnostics](#synthetic-frame-diagnostics) for
per-cause software work counts. Measure live resources separately.

Compare semantically and visually equivalent fixtures using pinned application
and framework revisions, equal assets/windows/traces and controlled host load.
Separate browser-engine-dependent costs from framework/application allocations.
Record total process-tree idle/active/peak memory, WASM committed/used memory,
retained handles/listeners, repeated lifecycle growth, startup, input-to-frame
and frame-time distributions. Record bundle and build-cache sizes separately.
Store baselines, machine/OS/engine/driver, sampling protocol and uncertainty.
Plot only measured values; report no universal framework ranking.

The committed `scripts/resource.py` runner is the first live-process instrument:
it samples the launched command and visible descendants at a fixed interval,
records startup observation and lifecycle duration, and reports initial, final,
peak and growth for working-set, private-byte and handle counters. It hashes
the command arguments and discards child output so private study paths do not
enter a report. `--repeat` adds the per-run mean, sample spread and an
explicitly approximate 95% half-width while retaining each bounded sample
series. A single lifecycle report is evidence for that fixture only; matched
Tauri, GPUI and egui runs with the same asset, host and trace are required
before a comparative claim.

The same runner accepts `--capture <path>` for an application-produced image
or other inspectable artifact. It requires that regular file after every run,
records only its byte count and SHA-256, and reports whether repeated digests
match. Missing, redirected, or multiply linked capture files fail the run, so a
successful process exit cannot stand in for a real visual artifact. The
capture digest is an integrity binding for the resource sample; it does not
interpret pixels or claim clinical correctness, which remain RITK-owned
oracles.

The companion `scripts/resource_compare.py` command validates two passed
schema-1 provenance records before calculating deltas. Callers must name the
dotted semantic fields to match (dataset identity, workload counts, and any
producer-owned output contract); a missing or differing field fails before
resource metrics are read. Every selected metric requires at least two samples,
and the result reports right-minus-left means, combined approximate 95%
half-widths, and SHA-256 digests of the source records. It never copies source
paths or labels, normalizes panel names, or selects a framework winner. The
current eframe and Métis records share the public series and lifecycle phase;
 the complete eframe shell and Métis MIP rows retain different surface
 contracts, while the shell-free orthogonal eframe record satisfies the
 explicit MRI semantic match keys. Its process boundary remains different,
 so the comparison reports measurements without selecting a framework winner.

The distribution workflow also records `artifact_sizes` in its `workflow.json`:
the portable payload file count and byte total are split into the single
application executable and declared resources, and an installer byte total is
recorded when an MSI is built. These values are verified against the staged
files and are package-size evidence only; they do not measure process memory,
runtime allocations or framework performance.

The current three-run public MRI-DIR T2 resource baseline uses this option with
RITK source build `b432ae69db2a0578d8f1eb176ae6fdb9233231a`, delivered by RITK
PR #518 merge `694904718d7ec922883ab2a6b572e9aa29edab99`; Metis revision
`165c4ec923e76ea7bc32b6b4fb99b4338166b3` and Moirai revision
`2a54e010532f76c88027fec8a468620c92fe66b3`. The standalone Cargo.lock digest
is `4f4b96958a0545203775e21b3bd1152a864bd6b77847d2b638213d6b420b1084`.
All runs exited 0, produced the same 1280 × 800 capture
(`259dd79103482756c4e688621bebafc841cc40f1df10ff2bbd7f9d04b7b4d401`,
411,589 non-black pixels), and recorded the process-tree means with explicit
95% half-widths in the [MRI resource provenance record](manual/images/dicom-metis-real-mri-resource.json).
The measured peak private-byte mean is 816,635,904 bytes (half-width
1,193,823), peak working-set mean is 390,056,619 bytes (half-width 22,024,617),
and mean lifecycle duration is 2,014 ms (half-width 25 ms). The mean startup
observation is 3 ms (half-width 1 ms), peak handle count is 414, and the
repeated capture digest is identical. This is a current real-application
fixture bound to the recorded source revisions; it does not close the matched
Tauri, GPUI or egui fixture requirement or establish a universal memory ranking.

The current standalone replay supersedes the older resource fixture for the
saved-study visual claim. RITK PR [#594](https://github.com/ryancinsight/ritk/pull/594)
merged as `67d4ad4457823f928b02739ec120bc0329a1b7f0` records the exact replay
source `c842689b985beecb159bba17cc1b3a6a50e67c6a`, Metis
`776dbbf94593e42d0a5686b587ed27b72f885a73`, Moirai
`0e2e1bbb2d81e16dd9c694ba46a9e9710e034417` and standalone lock SHA-256
`602cba1b0a1a2b6ce8bdb61f42d9c3ef2844bdfd76e5120a29b5a6d8c46552ec`.
The real 94-file study reads 49,807,236 bytes, exits 0, rejects the invalid
study with exit 1, and reproduces the 1280×800 frame (`259dd79103482756c4e688621bebafc841cc40f1df10ff2bbd7f9d04b7b4d401`,
411,589 non-black pixels). The executable SHA-256 is
`14412a80c37a19a2f4a09cb08165831a2311d4476f24d1ee159b34406eaf9b30`; this is
real DICOM application output, not generated artwork or a framework ranking.

The shell-free eframe run now accepts `--viewport-size 1024x640` logical
points. On the controlled 125% Windows host, three bounded runs over the same
94-file study exit 0 with the same 1280×800 PNG digest
`2e47199cca0851f5ca2e3ce7b613cf70b096c3528bfc1eb705f64ced75485ba9` and
927,849 non-black pixels. The `orthogonal-surface` presentation contains only
axial, coronal and sagittal planes, reuses the spacing-aware RITK placement
path, and matches both the Métis semantic keys and physical host extent. Its
provenance record reports mean peak private bytes of 416,867,669 (95%
half-width 30,202,762) and mean lifecycle duration of 2,123 ms (95% half-width
203 ms), with the requested logical size and observed display scale recorded
alongside the image; the tracked manual figure is 640×400 while provenance
retains the raw 1280×800 source digest. The first cold launch accounts for the
wide uncertainty. The process boundary still differs from Métis; GPUI/Tauri
fixtures and ranking remain open.

The current geometry-aware standalone-lock replay (2026-09-20) is bound to
RITK PR #518 merge `694904718d7ec922883ab2a6b572e9aa29edab99`, with source
build `b432ae69db2a0578d8f1eb176ae6fdb9233231a9`, Metis
`165c4ec923e76ea7bc32b6b4fb99b4338166b3` and Moirai
`2a54e010532f76c88027fec8a468620c92fe66b3`. The standalone lock digest is
`4f4b96958a0545203775e21b3bd1152a864bd6b77847d2b638213d6b420b1084`, and the executable digest is
`b260611286c309a21a3132c0fbd20f855768f4cfe326e0cb99ab5820b1212b95` (54,011,904 bytes). RITK opened the saved 94-file MRI-DIR
study (49,807,236 bytes) and produced the 1280 × 800 three-plane frame with 411,589 non-black
pixels; the invalid-study probe exited 1. The capture digest is
`259dd79103482756c4e688621bebafc841cc40f1df10ff2bbd7f9d04b7b4d401`; the
[actual image](https://github.com/ryancinsight/ritk/blob/main/docs/manual/images/dicom-metis-real-mri.png?raw=true)
and [provenance record](https://github.com/ryancinsight/ritk/blob/main/docs/manual/images/dicom-metis-real-mri.json)
are RITK-owned. This verifies the current Métis host integration without
moving DICOM parsing or clinical presentation into Metis.

RITK's [same-instance browser provenance](https://github.com/ryancinsight/ritk/blob/main/docs/manual/images/dicom-metis-real-browser-mri-memory.json)
at commit `1e039f106cab839505be0d1739a80461c55bb9a3` supplies the bounded
repeated lifecycle observation. On 2026-09-16, Chromium chooser, Firefox
chooser and Chromium CDP-drop paths each completed four cycles after two
warmups without reloads under the 300-second bound. Each cycle passed the file,
pixel and cine traces and cleanup; mounted guards were `31 host / 21 consumer`,
stopped guards were `0 / 0`, and post-decode committed WASM capacity was
`404,357,120` bytes on every path. This evidences bounded repeated lifecycle
growth observation; long-duration leak behavior, allocator-used bytes,
process/compositor/GPU costs and matched GPUI/Tauri/egui fixtures remain
unmeasured.

On 2026-09-23, the Metis same-page Edge chooser path completed 16 cycles over
the same real study after two warmups. The exact linear-memory buffer grew from
1,835,008 bytes at first mount to 404,357,120 bytes at first transfer, then
remained unchanged through the remaining cycles and all five lifecycle phases
(14 post-warmup observations per phase). `performance.memory` heap samples and
their uncertainty are recorded in the [manual](manual/browser.md#repeat-the-saved-study-gallery-lifecycle)
and [provenance](manual/images/metis-browser-mri-growth.json); the metric does
not measure allocator-used bytes or prove leak absence.

The Metis runner passed all 16 file and raw-canvas-oracle cycles and independently
recorded zero stopped-listener and transfer-observer guards. RITK's exact repeated
screenshot-hash validator passed 9/16 traces; seven failed the screenshot check
after action, attribute and frame/slice progression. Its subsequent consumer
cleanup assertion was not reached for those seven. Pixelwise RGBA comparison
found 25 differing pairs among 96, with at most one intensity level changed. No
tolerance changed. The output asset hashes pin the files that were served, but
their build relation to the reported RITK source revision is not known; the
record keeps both values separate.

The merged Windows default-shell CT run provides a second current fixture. At
RITK revision `0ed6e245e2341e6a7888441f54e7e515fc12653b`, Metis revision
`edcd8cb4a228d1b158f01edd596463d24964c4ab` and Moirai revision
`8e57c70322a5c9ff4bdf4f987f555114a3fe8ccb`, three runs selected 409 public
MRI-DIR files, rendered the same 1280 × 800 three-plane capture, rejected the
invalid-study probe and repeated SHA-256
`8082cea87348126ce5a07cacb602bf71081747881481d2062bb1f2c7314113d3`.
Peak private bytes averaged 2,336,068,949 bytes (95% half-width 365,004),
peak working set averaged 1,323,666,091 bytes (95% half-width 172,541,816),
and lifecycle duration averaged 4,436 ms (95% half-width 14 ms). The
[RITK provenance record](https://github.com/ryancinsight/ritk/blob/main/docs/manual/images/dicom-metis-default-shell-ct.json)
binds these measurements to the real PNG and records that the input is public
phantom data, not private patient data. This remains fixture evidence; it does
not establish a framework ranking or clinical conformance.

The [application gallery's V12 fixture table](manual/applications.md#v12-fixture-comparison)
combines this MRI record with the complete and matched eframe records and the
native Métis MIP record, keeping their surface and process-boundary differences
and the unmatched GPUI/Tauri, WASM, allocation, latency and security
measurements explicit.

The browser presentation path now pins Moirai merge
`b94f3ed7a0faa436ebe993dbfec49726cef853fa`. Its validated canvas presenter
retains the current bitmap dimensions for same-size RGBA frames and performs
the bounded resize only when an extent changes; the same provider revision
contains the content-box mapping consumed by RITK and the explicit WebGPU
canvas provider consumed by the new opt-in Metis constructors. This is a
production lifecycle and capability surface; it does not replace the V12
used-memory, allocation, latency, compositor or real-GPU visual measurements,
which remain unclaimed.

The standalone `scripts/browser_input_latency.py` instrument now measures a
real trusted click on a caller-selected stable control through the next
`requestAnimationFrame` callback. It records every bounded sample, the
mean/population spread/minimum/maximum and the exact browser revision in a
schema-1 trace. Its focused contract tests cover trusted-event validation,
timestamp consistency, selector/sample/time bounds, listener cleanup and
closed-session output. The trace is a browser boundary measurement only;
compositor, GPU, operating-system, native-window and matched-framework
latencies remain separate evidence requirements.

The standalone `scripts/browser_startup_latency.py` instrument measures a real
browser navigation through Navigation Timing response and DOM milestones, a
caller-selected readiness element and the following `requestAnimationFrame`
across bounded reload samples. Each schema-1 trace retains the navigation
milestones, readiness and first-frame observations plus their mean, population
spread, minimum and maximum. Focused contract tests reject malformed or
non-monotonic timing, missing readiness, frame-before-readiness and budget
violations. This evidence describes the page boundary only; browser-process
launch, operating-system, compositor, GPU, native-window and matched-framework
latencies remain separate requirements.

<a id="native-idle-and-transition-vocabulary-evidence"></a>
## Native idle batches and the transition vocabulary — 2026-10-22

At Metis revision `fa666e9`, `cargo test` and
`cargo clippy --all-targets -- -D warnings` ran per crate in a detached
worktree built from `git archive HEAD`, because the inherited `Cargo.toml` in
the working tree bumps every `moirai-*` dependency to a published `0.10.0`
that does not carry `moirai-quic`.

METIS-PERF-IDLE-001: `an_idle_batch_projects_no_accessibility_tree` drives the
generic host loop with three `FocusGained` batches and one `CloseRequested`
through a recording surface. An application that reports one semantic change
is projected once and its tree pushed to the provider once, where the previous
host projected and pushed on every batch.
`an_idle_batch_projects_no_accessibility_tree_and_allocates_nothing` and
`a_press_that_hits_no_control_allocates_nothing` run the application side of
that loop under a counting global allocator scoped to the test thread: an
empty batch together with its accessibility take makes zero allocation
requests, and a press at `(-1, -1)` makes zero. The provider's own
`wait_events` still returns a `Vec<WindowEvent>` per batch, so a batch is not
allocation-free end to end; that buffer belongs to Moirai's window provider
and is outside this item.

METIS-ANIMATION-001 phase 1: eight sampler tests and three grammar tests cover
`metis_ui_lang::transition` — exact endpoints for every easing, a monotonic
bounded curve, the CSS curve shape, alpha interpolation, repeatability, the
2000 ms bound, and the admitted and refused `transition` grammars. The
declaration is metadata: a test compares an animated style against the same
style with the transition cleared. These tests pin the vocabulary and the
sampler, not a rendered transition, so they establish no frame-rate, latency
or memory advantage over Freya. Phase 2 is recorded below.

Totals at that revision: 162 metis-platform, 56 metis-app, 60 metis-frontend
and 146 metis-ui-lang unit tests, with their integration and doctest suites
green and strict Clippy clean on every crate touched.

### Transition overlay, owner index and tick seam — 2026-10-22

At Metis revision `568efa2` plus the working-tree overlay, the same detached
build was used: `git archive HEAD` into a scratch tree, the modified and
untracked files copied over it, and `cargo test` and
`cargo clippy -p metis-ui-lang -p metis-frontend -p metis-platform -p metis-app
--all-targets -- -D warnings` run there, because the inherited `Cargo.toml`
bumps every `moirai-*` dependency to a published `0.10.0` without
`moirai-quic`. Both are green: 154 metis-ui-lang, 68 metis-frontend, 164
metis-platform and 56 metis-app unit tests, 13 integration tests across
`decode_allocation`, `render_allocations` and the app's `process` suite, and 29
doctests, with zero Clippy findings.

Owner index (`metis-ui-lang`): eight tests in `layout_display_tests` cover
attribution. `every_command_of_an_animated_element_is_attributed` asserts
exactly four commands carry the badge, and that a label inside it paints but is
not addressable because it declares no transition.
`an_element_owns_the_commands_it_paints_and_no_others` asserts exclusivity,
`a_border_color_transition_addresses_the_border_command` the `DrawBorder` arm,
and `a_document_without_a_transition_carries_no_attribution` that a static
document carries none. `a_recolor_that_changes_no_pixel_reports_nothing` and
`recolor_changes_only_the_element_it_names` pin the extent, and
`a_copy_shares_its_payloads_and_keeps_its_owners` that the side index survives
`copy_with_room`.

Overlay (`metis-frontend`): eight tests in `presentation/transition_tests`.
`a_transition_samples_from_the_shown_color_to_the_painted_one` and
`a_sample_between_the_endpoints_moves_without_reaching_either` pin the sampling
window; `an_interruption_starts_from_the_sampled_value` pins retargeting;
`a_run_follows_its_element_when_a_relayout_renumbers_it` renumbers every element
and asserts the run still addresses the badge, which is why runs are keyed on
the authored identifier rather than the index.
`reduced_motion_paints_the_target_in_one_frame` and
`a_host_without_a_clock_paints_the_target` pin the two fallbacks.
`a_transition_damages_only_its_element` compares the reported damage against a
probe `recolor` extent for equality and asserts it is smaller than the surface,
so a tick repaints its element and nothing else; the first version of this test
asserted the damage lay inside the element's box and failed, because damage uses
the glyph-accurate `TextStyle::extent`, which extends past the line box. The
test was wrong, not the product.

Memory: `a_tick_reuses_the_frame_buffer_it_samples` asserts the painted list's
command-storage pointer is unchanged across a tick, and
`a_tick_without_a_live_transition_requests_nothing` in `render_allocations`
measures zero heap requests through a counting global allocator. The owner index
was first written as a parallel `owners: Vec<u32>` per layout and per frame,
which broke the landed invariant
`an_unchanged_render_requests_only_the_display_list_storage` with
`requests: [2736, 228, 696]`. It was then made sparse, and the attribution
itself became two `Arc`s shared between a layout and the frames copied from it,
because a copy that cloned the tables would have reintroduced the same defect as
soon as a document declared a transition: `requests: [40, 40, 2736]` measured
exactly the two `Arc` blocks a `Default` construction allocates. The copy now
shares both pointers and allocates only the command storage, so both allocation
tests pass for the authored form, which declares a transition on its badge.

The [joint frame test](../crates/metis-frontend/tests/timed_frame.rs) starts the authored
150 ms ease-out after 37 ms. Thirteen observations per policy pair semantic revision,
step, time and focus with the exact software surface. The [integer reference](../crates/metis-frontend/tests/timed_frame/reference.rs)
brackets CSS interpolation at every whole millisecond and repaints the full form.
A 75 ms sample yields `#dec2b3` while the semantic badge already says SESSION CLOSED.
Reduced motion and a palette change settle the run. Synthetic observations use a closed
memory transport and leave IPC deadlines and browser CSS interpolation independent.

Clock and policy (`metis-platform`, `metis-app`):
`a_moving_application_shortens_the_host_wait_to_its_tick` records every timeout
the host asks its provider for and asserts it is the application's 16 ms tick
rather than the 200 ms wait, and
`an_idle_or_slower_application_keeps_the_whole_host_wait` asserts a `None` tick
and a tick longer than the wait both leave the wait unchanged, so the seam can
only shorten a wait. `NativeApplication::next_tick` defaults to `None`, so no
existing application changed behaviour.

The figure is a recorded transition, not a description of one:
`capture_transition` steps the clock through the declared 150 ms and writes the
frame painted at 75 ms as `output/form-transition.png`, which the visual gate
compares pixel for pixel against `docs/manual/images/form-transition.png`
(`ASSETS` in `scripts/visual.py`). Its oracle is executable rather than a golden
alone: the first step is the ready `#9ae6b4`, the last the closed `#feb2b2`,
every interior step is a sample inside the endpoints and equal to neither, and
no channel reverses or overshoots — so a run that jumped, stalled or overshot
cannot be recorded. The samples are written to
`output/form-transition-steps.json`: `0 → #9ae6b4` (no repaint, the shown frame
already holds it), `50 → #cbcdb3`, `75 → #dec2b3`, `100 → #eebab2`,
`150 → #feb2b2`. At this revision the gate reports `status: passed` for ten
captures, three probes and both assets.

Not established: no cross-host pixel comparison is an oracle — only the
endpoints and the declared curve are shared with the DOM host, whose example
stylesheet supplies its own CSS transitions and `prefers-reduced-motion` policy.
No frame-rate, latency or memory advantage over Freya is claimed; the only
measured numbers here are that a tick with no live run requests zero memory and
that an unchanged render of the animated form still requests one allocation.

The build gate was red between `387f65f` and `bbe0938`: that commit split
`presentation.rs` into submodules but left the module boundaries unresolved, and
`cargo check -p metis-frontend` reported seven errors (three unresolved
re-exports at the presentation root, `crate::Inputs`, `crate::FormResponse`, a
private `NUMBER_GLYPHS`, a private `ClinicalCalcResponsePayload` import) plus
seventeen warnings and five files without a trailing newline. `bbe0938` renames
each re-export to where the code went, drops the two dead preview constants and
eleven unused imports the split left behind, and formats the tree. At `bbe0938`:
`cargo check --workspace --all-targets` clean with no warnings,
`cargo fmt --all --check` clean, strict Clippy clean on the four crates, 154
metis-ui-lang, 68 metis-frontend, 164 metis-platform and 56 metis-app unit tests
with their integration suites green, and the visual gate passing all fifteen
comparisons. The capture figure and the transition samples are unchanged by the
repair, which is what the passing gate demonstrates.

## Virtual-list change path — 2026-10-23

`METIS-LIST-003` gates per-row updates on the changed-row cost exceeding a frame
budget. `crates/metis-ui-lang/benches/virtual_list.rs` measures the three
operations a host performs on a list, at the pinned 10^5-row model of four
repeating extents (18, 22, 24, 30 px), with criterion's 100 samples and its 95%
interval:

| operation | median | 95% interval |
| --- | --- | --- |
| `VirtualList::variable` (construction) | 113.21 µs | 111.20–115.29 µs |
| `set_extent` (one changed row) | 5.96 ns | 5.797–6.124 ns |
| `window` (one scroll query) | 101.39 ns | 98.06–104.66 ns |

Measured at `b55b4e8` on the release profile of the development host with
`cargo bench -p metis-ui-lang --bench virtual_list`. A changed row is already a
Fenwick update — `ExtentTree::set` walks O(log n) sums, and
`VirtualList::set_extent` delegates to it for a variable list — so the rebuild
this item anticipated does not exist. 5.96 ns is about 2.8 million times under a
16.67 ms frame, and even a complete reconstruction of the 10^5-row index is 0.7%
of one. Per-row updates were therefore not added, which is the item's own
acceptance condition.

On 2026-12-23 the same 100-sample harness measured build 258.99 µs
(242.11–281.71), update 6.31 ns (6.25–6.42) and query 102.78 ns (96.24–110.42)
on one unpinned Mac. These intervals cover the index alone. The [keyed list](manual/keyed-list.md)
counts source reads, builds and callbacks separately. The [allocation test](../crates/metis-frontend/tests/render_allocations.rs)
records zero Rust heap requests for ten retained rows with and without one earlier stride change.

## Relayout and reprojection of one edit — 2026-10-24

`METIS-MEM-RENDER-002` requires a render that changes one label to request memory
in proportion to what it changed. Three counting-allocator oracles measure it,
each on its own thread with a thread-local counter, at `389e997` plus the
increment recorded here:

| measurement | before | after |
| --- | --- | --- |
| one-character `set_inputs` edit (`metis-frontend`) | 358 | 44 |
| relayout of a 20-row / 200-row document (`metis-ui-lang`) | 114 / 1017 | 3 / 3 |
| reprojection of one edited label, 20-row / 80-row | 449 / 1715 | 19 / 21 |

The edit is `crates/metis-frontend/tests/render_allocations.rs::
an_edit_requests_memory_for_what_it_changed`, run with
`cargo test -p metis-frontend --test render_allocations`. It asserts the edit
requests at most a quarter of the whole-document rebuild it replaced, which the
same test measures at 321 requests on the authored form, so it cannot pass by
shrinking both. The "before" column is `5ea77d7` for the edit (measured with the
same harness before the change; the board recorded 350 at `c9b99c1` and the
transition owner index accounts for the eight) and the fresh-projection and
fresh-layout cost now, which is what the previous cache did on every revision.

`crates/metis-ui-lang/tests/edit_allocation.rs` carries the structural pair,
`cargo test -p metis-ui-lang --test edit_allocation`. A relayout and a
reprojection after one edit request no more on a ten-times larger document
(+0 and +2 respectively), while `SemanticTree::from_document` scales with it
(449 → 1715 for 20 → 80 rows), which is what separates reuse from a smaller
constant factor. The 200-row relayout is the larger document there; the
projection cases use 80 rows because the root's aggregated name reaches the
4,096-byte semantic text bound at about 100 rows and the projection then fails
for every document of that size, refreshed or fresh.

The `frame` bench's keystroke cases were measured in both directions to keep the
wall-clock claim out of the change's favour. At `389e997` (before) and at the
delivered revision (after), in one target directory, with
`cargo bench -p metis-frontend --bench frame -- --save-baseline <name> keystroke`
and the other revision run against that saved baseline:

| case | before | after |
| --- | --- | --- |
| `keystroke_800x600_scale_1` | 51.20 µs (51.11–51.30) | 38.27 µs (38.17–38.37) |
| `keystroke_1600x1200_scale_2` | 60.50 µs and 72.60 µs | 52.72 µs and 47.55 µs |

The 800×600 case is stable in both directions: the old code measured +33% slower
against the new baseline, the new code −25% faster against the old one. The
1600×1200 case is not: its two runs of the same old code differ by 20%, so the
durable result there is only that the new code is not slower. Both runs share one
host with no CPU pinning, so the paired direction matters and the absolute
microseconds do not.

Reuse is guarded, and the guards are tested rather than assumed:
`crates/metis-ui-lang/src/semantics/refresh/tests.rs` edits a document, refreshes
the projection built before the edit, and asserts equality with
`SemanticTree::from_document` afterwards — the fresh projection is the oracle, so
any divergence fails the test. Nine cases cover a renamed label and its
ancestors, a name resolved through `aria-labelledby`, inherited `aria-hidden`, an
edit that changes nothing, an unknown id, and the duplicate-identity, unresolved
reference, role and shape errors an edit can introduce.

Limits: the refresh still walks the document and re-joins the ancestors' content,
so its time stays linear in the document even though its memory does not; these
oracles count requests, not bytes retained; and the DOM is mutable through its
public fields, so the shape guard is what keeps a programmatic structural edit
from being served a stale projection.

Input traces and workload sizes are fixed before comparison, chosen to exercise
the relevant working-set regimes under the committed budget. Profile production
paths before optimizing; preserve the instrument across comparisons. Inject
allocation exhaustion, disconnect and backend crash and assert bounded error
recovery. Permission-denial probes compare security under a matched threat model;
memory numbers and screenshots do not establish security superiority.

Nextest stores its bounded reports in `output/nextest/ci/junit.xml`; Cargo compilation continues to use Atlas's shared target directory. The native test timeout and retry policies remain in `.config/nextest.toml`.

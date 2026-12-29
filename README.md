# Metis

Metis is a Rust application framework in development in the public
[Atlas stack](https://github.com/ryancinsight/atlas). Its goal is a near drop-in
replacement for Tauri, supporting desktop applications, WebAssembly (WASM), and
rendering on the web with HTML5/CSS. Application logic defaults to Rust, compiled
to WASM where it runs in the browser. A desktop system WebView remains in scope
to preserve existing web frontends; minimizing JavaScript dependencies does not
mean banning web technology. Its name refers to Metis, associated with counsel
and practical wisdom.

Stronger security and lower memory use are design goals, not demonstrated
advantages over Tauri. The [target contract](docs/adr/0002-web-application-contract.md)
defines compatibility, trust boundaries, and the measurements required for those
claims. Migrating an existing JavaScript frontend does not automatically remove
its JavaScript, and Tauri API/plugin compatibility remains a mapped work item.

The current implementation provides binary IPC, session capabilities, backend
calculation and audit ownership, a software rasterizer, a headless form workflow,
a runnable HTML5/CSS browser workbench, and a [starter application](crates/metis-starter/README.md)
with create-tauri-app's page and a Rust/WASM greeting behind a two-line loader. The [component lifecycle](docs/adr/0065-keyed-component-ownership.md)
keeps state and focus with a stable key. An edit cancels publication of an
earlier result even while the browser finishes its exchange.
The browser workbench keeps state and
events in Rust/WASM while Moirai owns browser handles; its external assets use a
strict same-origin CSP and its service bridge validates Origin before the
upgrade, then binds grants to origin, window and session. The loopback bridge
is implemented for the demonstrator. Authenticated sessions also expose a
bounded command catalog and a local backpressure-aware event hub through the
existing IPC seam. The same seam carries versioned unsolicited events over
synchronous pipes and asynchronous WebSocket sessions, with strict identifiers
and bounded retention; an accepted clinical calculation emits a typed
`clinical.result` event after its correlated response. They also expose a
versioned target descriptor naming the host platform and installed transport
surfaces; the native window role advertises a desktop window capability. On
Windows, the WebView2 provider denies every page permission request before
profile or operating-system prompting and reports the typed denial to the
application; broader OS sandbox enforcement remains a separate host contract.
The [browser manual](docs/manual/browser.md) also carries a dependency-free W3C
WebDriver runner for the Chromium, Firefox and WebKit conformance matrix; a
configured driver is required for runtime evidence.
Hosts can register bounded, typed plugin manifests with explicit capability
scopes; the versioned
IPC seam also invokes declared plugin commands through a bounded host router and
typed sync/async client methods. Registration and invocation do not grant
operating-system authority; handler erasure is confined to the backend's open
extension boundary. This renderer's bounded
markup subset is
not the intended limit of web support. Windows now exposes a bounded WebView2
consumer through `metis_platform::native::WebViewSurface`; the `metis-app`
demonstration composes that host through `--metis-webview`. The provider and
adapter installed-runtime navigation/bridge smoke passes, and the committed
visible native/WebView2 application captures are recorded in the [native capture
manifest](docs/manual/images/native-captures.json). Metis does not yet provide
Tauri feature parity, a system WebView host on all targets, an OS privilege
sandbox or regulatory certification. The backend has a bounded authenticated
`FileAuditStore`; its recovery contract is documented in [ADR 0038](docs/adr/0038-durable-audit-recovery.md).
Metis does not parse DICOM or define medical volume semantics. Presentation
hosts hand bounded file-drop bytes to RITK's public scanner and receive its
validated image and metadata result; the owning workflow and visual evidence
live in the [RITK manual](https://github.com/ryancinsight/ritk/blob/main/docs/manual/dicom-workflow.md).
The `METIS-DICOM-*` backlog entries record removal and boundary checks for that
ownership decision; they do not add DICOM implementation to Metis.
The RITK manual now leads with the reviewed real MRI-DIR CT window capture,
including axial, coronal, sagittal and axial-MIP panels through the Métis host;
it also documents the copyable local command for opening a saved clinical study.
Private studies remain local and are never copied into Metis. The same capture
is the first image in the [application gallery](docs/manual/applications.md#real-dicom-application-evidence):

![Actual saved CT study rendered through the Métis host](https://github.com/ryancinsight/ritk/blob/main/docs/manual/images/dicom-metis-installer-ct.png?raw=true)

The gallery links the revision-bound provenance and browser component-state
records so the image is reviewed together with file handoff, canvas, listener,
theme, pointer and teardown observations.
The infusion arithmetic is a synthetic engineering example; its configurable
limits are not treatment guidance.

Metis 0.3.0 moves browser shell, protocol and HTTP lifecycle behavior into Rust.
The workbench, HTTP page and starter modules contain nine initialization lines.
The Windows form and permission probe also run in Rust/WASM. The packaged
pages use Moirai's WebView2 message bridge and permission APIs. The generated
JavaScript loads the binary module from the app's local virtual host. [ADR 0056](docs/adr/0056-rust-browser-shell.md)
records the contracts and [the Tauri review](docs/manual/tauri.md) records
the required native pairs and their remaining acceptance.

## Build and run

Use the pinned Rust toolchain, cargo-nextest 0.9.143 and wasm-bindgen-cli 0.2.129.
Metis 0.4.1 requires Consus compression and raster 0.2, matching the provider's
workspace versions. The canonical Git locks record the consumed provider graph.
The Windows private bridge encodes audit identifiers as decimal JSON strings in
Rust, retaining every backend `u64` through WebView2's JavaScript object parsing.
The remaining Windows lifecycle work is tracked in the [Rust migration](docs/adr/0059-windows-rust-pages.md).
From this directory:

```text
cargo build --workspace --bins
cargo run -p metis-app -- 60 2 0.2
cargo run -p metis-app -- --help
cargo install cargo-nextest --version 0.9.143 --locked
cargo install wasm-bindgen-cli --version 0.2.129 --locked --root output/wasm-bindgen-cli
python scripts/verify.py
```

The arguments are weight in kg, concentration in mg/mL and dose in mcg/kg/min.
The gate verifies the committed Git dependency lock, including when invoked inside Atlas.
The `metis-app` executable launches another instance of itself for presentation,
receives its submitted values and returns the calculated result. One application
executable therefore serves two processes with separate session state. For these
demonstration inputs the rate is 0.36 mL/hour and drug rate is 0.72 mg/hour.
During a session, standard output carries IPC bytes on the private child pipes;
human-readable results go to standard error. `--help` writes usage to standard output.

The [synthetic frame diagnostics](docs/VERIFICATION.md#synthetic-frame-diagnostics)
report rebuilds, regional copies and the paint order at a requested pixel.
The [redraw comparison](docs/VERIFICATION.md#incremental-repaint-comparison)
checks retained pixels and presented bytes against a fresh layout after
each edit. Both run only in frontend unit tests.

## Compose native controls

Run the [settings panel](crates/metis-platform/examples/native_controls.rs)
on a graphical desktop. It combines a switch, checkbox, stepped slider
and reset button. Use Tab and Shift+Tab to move focus. Try locking the
level and restoring the defaults.

```sh
cargo run --locked -p metis-platform --no-default-features --features desktop --example native_controls
```

The [preferences form](crates/metis-platform/examples/native_form.rs)
adds an editable workspace name, a region dropdown, radio buttons and
two persistent tab pages. Narrow the window to stack the fields. Change
a setting, switch tabs and return to check its value. Both examples run
on macOS, Windows and Linux without a browser or WebView2.

```sh
cargo run --locked -p metis-platform --no-default-features --features desktop --example native_form
```

The [controls API](crates/metis-platform/README.md#native-controls)
uses the same Rust application in a live window and the offscreen driver.

Use a [keyed list](docs/manual/keyed-list.md) to scroll variable-height rows
in a software framebuffer or browser while retaining selection and subscriptions
for the visible keys. The [localized control gallery](docs/VERIFICATION.md#localized-control-gallery)
shows how to switch languages and contrast while retaining focus, command
identity and a localized validation message in both hosts. Use the
[control catalog](scripts/design/README.md) to change shared colors and spacing
and [measure the result](docs/VERIFICATION.md#semantic-control-tokens) in
native frames and browser captures.

## Automate a native application

Launch the supervised form in a real macOS, Windows or Linux window. The
second command drives a visible window, checks the result and closes it.
Both use the software framebuffer and run without WebDriver.

```sh
cargo run --locked -p metis-app -- --metis-native-window 60 2 0.2
cargo run --locked -p metis-app -- --metis-native-window-drive '[{"op":"click","id":"btn-calc"},{"op":"expect_name","id":"output-rate","name":"Rate: 0.360 mL/hr (0.72 mg/hr)"}]' 60 2 0.2
```

For a native-only executable, build the app package on its own. This
excludes the Windows WebView2 bindings and the bundled HTML and WASM page.
The form uses Métis layout, controls and software rendering on the host
desktop. It needs no installed browser, browser driver or web runtime.

```sh
cargo run --locked -p metis-app --no-default-features -- --metis-native-window 60 2 0.2
```

On Windows, the default build also offers the [embedded WebView2 form](crates/metis-app/README.md#run-the-windows-webview).
That command requires the WebView2 Runtime. The native window does not.

Use `--metis-native-drive` with the same plan for an offscreen run. See
[the command reference](crates/metis-app/README.md#drive-the-native-form).
For your own Métis application, enable the `metis-platform` feature
`desktop` and use [`NativeSession::open`](crates/metis-platform/src/native/application.rs)
on the main thread. [`NativeDriver::new`](crates/metis-platform/src/native/driver/offscreen.rs)
provides an offscreen RGBA frame. Each driver owns its application and
accepts the same native events. Neither attaches to other processes.

For web apps, keep the [browser workbench](docs/manual/browser.md) and its
[WebDriver runner](scripts/browser_runtime.py). A native run has no DOM or
browser permission state. A browser failure remains visible in its own run.

## Build executables and installers

The `metis` CLI builds declared Cargo binaries and bundles explicitly named
resources from one [application manifest](metis.json). The demonstration ships
one `metis-app` executable; optional sidecars remain explicit manifest targets.
The `metis` build tool is not part of the application payload. `metis build`
stages a host-native portable application on Windows, macOS or Linux. On
Windows x64, `metis package` adds a per-user MSI. The CLI supplies the
[default Métis icon](docs/manual/distribution.md#desktop-icons) for Windows
executables and windows, macOS bundles and Linux desktop launchers. The
[Windows identity guide](docs/manual/windows-identity.md) covers the executable
and title-bar icon, Installed Apps and optional Authenticode signing.
See the [distribution manual](docs/manual/distribution.md) for the complete
workflow, host prerequisites and current limits. The bundled example is a
console application; the native and WebView2 desktop hosts are explicit
`metis-app` modes and are documented separately from the console package.
Crates.io release validation and publication use the Atlas OIDC workflow in
`.github/workflows/rust-release.yml`. The `metis-python` crate builds the
`metis-ui` distribution for `import metis`; `.github/workflows/python-release.yml`
uses the same tokenless OIDC model for PyPI. Both registries require their
trusted publishers to be registered by the release authority; the empty
`crates-io` and `pypi` GitHub environments are present and contain no secrets.
The Python binding workflow and the runnable clinical example are documented in
the [Python binding manual](docs/manual/python.md).

## Apple frontend applications

Metis 0.4.1 requires moirai-webview 0.2.0. Packaged WASM loads with a Fetch
success status and the native form binds its Rust handler. Rust-owned native
menus supply Quit (⌘Q), Close Window (⌘W), Minimize (⌘M), Zoom and full screen
(⌃⌘F). Native macOS Greet returns exact normal, Unicode and empty-name results.
The starter's logo links open host-declared exact HTTPS destinations in the
system browser through Rust, preserving the app and its greeting. Optional
`external_links` authority lives in the signed bundle (ADR 0057).

The starter's Rust/WASM frontend runs in a browser or packages with Moirai's
native macOS/iPhone/iPad WebKit host. In Atlas, `python3 scripts/atlas-metis.py
apple run --target macos` builds and opens the starter; `serve` selects the
browser path. The [Apple manual](docs/manual/apple.md) records simulator
commands, device-signing requirements and the current verification boundary.

## Atlas ownership

Moirai owns worker scheduling, process lifecycle and browser DOM/event handles.
Metis consumes its executor, transport and WASM PAL APIs; missing shared
capabilities are implemented upstream in Moirai. Iris supplies the
`RenderBackend` contract; Metis implements its bounded software renderer against
that contract. The `metis-frontend` library
dependency closure excludes `metis-backend`; the application entry composes both
libraries. A shared executable image does not remove backend code from the child
or establish broader OS permission restrictions. See [application entry design](docs/adr/0006-application-entry.md).
Software-rendered hosts validate the bounded `SemanticTree` from the same
markup before painting. Windows native hosts now project that tree into
Moirai's bounded AccessKit bridge before showing the HWND and dispatch typed
focus/activation actions back to the application; the implementation does not
claim spoken output or screen-reader acceptance without an installed-device
journey.

Runtime crates keep direct third-party dependencies at bounded contract
surfaces: `metis-cli` and `metis-app` use Serde and `serde_json` for manifests
and IPC, `metis-ui-lang` uses `png`, `flate2` and `jpeg-encoder` for bounded
image assets and `num-bigint` and `num-integer` for
[exact nearest-neighbor affine placement](crates/metis-ui-lang/src/image/transform/inverse.rs),
`metis-web` uses `unicode-segmentation` for browser text policy,
`metis-platform` uses winit and softbuffer for macOS and Linux desktop windows,
and `metis-python` uses PyO3. Atlas providers
have transitive dependencies; the gate records the actual graph instead of
describing it as dependency-free. The Atlas development overlay resolves first-party code to local
trees. The Metis launcher omits dependency patches and retains the canonical Git
lock through metadata and compilation. Standalone builds use the corresponding pushed provider revisions recorded
in Cargo.lock. Metis consumes Moirai through git-plus-version requirements;
the current standalone lock records [Moirai #823](https://github.com/ryancinsight/Moirai/pull/823)
at `d5b22e7e8187b3d5473b80ac497ff6d94df8f668`, which adds Windows caption and
task-switcher artwork. It includes exact host-authorized HTTPS popup links, Rust-owned AppKit menus, bounded Fetch and bodyless response
semantics, the Apple Fetch-status correction and Darwin process cleanup. It includes the Windows
AccessKit accessibility provider, the UI Automation value-action mapping,
WebView2 0.39.1 bindings, POSIX process-group tree containment,
`<select>` values through `WebElement::set_value`, keyboard shortcuts on
native accessibility nodes, restorable native window placement,
system-wide hotkeys, tray icons, notifications, popup menus,
single-instance coordination, launch-at-login entries, native menu bars
and same-origin browser history. The current
revision retains the historical WebView2 capture provider graph and adds
explicit WebGPU provider recreation. The locked
provider history includes the merged process, browser/API, bounded WebSocket service,
cancellable-task surfaces, semantic control seams, pointer metadata, wheel
metadata, bounded browser file access through a direct first-read plus object-URL continuation stream and
the thread-affine Windows WebView2 provider, stable browser canvas extents and
synchronous WebView2 permission-denial events.
The browser host also exposes explicit asynchronous WebGPU canvas constructors
through the same borrowed frame and bounded input contract. A missing adapter
or device is reported as an unsupported/setup error; the host does not silently
switch a requested GPU surface to raster presentation. Real GPU browser output
and measurements remain consumer evidence owned by RITK.
The default `metis-platform/webview2` feature forwards to Moirai. The
COM bindings build only on Windows. [Native-only applications](crates/metis-platform/README.md#choose-a-native-host)
can omit this feature. The
browser CSP admits only the
`blob:` source required for those local response streams; network endpoints stay
explicit. The provider and Metis adapter pass the installed WebView2
navigation/bridge smoke on runtime `152.0.4191.66`. The committed [native
capture manifest](docs/manual/images/native-captures.json) records the visible
Windows native and WebView2 initial/submit journeys plus a 1024×768
permission-denial capture from runtime `153.0.4234.32` using `CapturePreview`;
the artifact is 6,561 bytes with SHA-256
`a9df158ff6a167ed3c708e9621a44446cae93b3c0d87e646c818601606a33b8f`. The
[installed Orca runs](docs/manual/browser/installed-readers.md) cover
keyboard traversal, session tabs, validation and focus return in the Linux
browser workbench. The [accessibility item](backlog.md#METIS-A11Y-001)
tracks native readers and host preferences. The [desktop item](backlog.md#METIS-DESKTOP-001)
tracks physical display-scale transitions, installed IME, broader OS-enforced
restrictions and non-Windows hosts.

## Design and evidence

- [User manual and application snapshots](docs/manual/README.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Interface contract](docs/INTERFACE.md)
- [Risk controls](docs/RISK_CONTROLS.md)
- [Verification](docs/VERIFICATION.md)
- [Current work](backlog.md)
- [egui, GPUI, Iced, Tauri, Svelte/SvelteKit and Axum gap analysis](docs/adr/0003-framework-conformance.md)

Licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

## Native remote QUIC

Metis 0.5.0 includes QUIC remote sessions in native `metis-ipc` and
`metis-backend` builds, including `--no-default-features`; no QUIC feature flag
is needed. Moirai 0.12.0 and `moirai-quic` 0.12.0 own TLS 1.3, bounded
UDP multiplexing, timers, readiness and cancellation. Each reliable stream owns
an independent authorized session and uses the existing frame decoder,
capability/replay checks, backend computation and audited events. The
[QUIC manual](docs/manual/quic.md) includes a runnable mutual TLS example and the
trust, fresh-key, frame-domain and graceful-teardown contracts. Browser HTTP/3
requires a separate application mapping.

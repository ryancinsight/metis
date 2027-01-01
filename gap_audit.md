# Open capability and evidence risks

## Rune comparison [patch]

[#712](https://github.com/ryancinsight/metis/issues/712) reproduced an unidentified numeric error on `90af9b56`. Chromium spoke only the rejection code, while Firefox announced “0” and “Unavailable”. The whole-page live region exposed unrelated preview changes. Updating a form description and a live region with the same message also caused double announcements. When the dialog sat outside the header, Orca sometimes lost the live region’s parent on dismissal in Chromium. Putting feedback inside the form reproduced the same failure. On [the first PR build](https://github.com/ryancinsight/metis/actions/runs/52441315663), Chromium replayed idle status text after returning focus. Keep the dialog and feedback under the same header. Restore background announcements after a rendered frame and check both exits before testing validation. [Orca runs](docs/manual/browser/installed-readers.md) now verify a single field-specific correction in both browsers. Orca reports tab position on request and says “selected” for radio buttons. Native tab speech and Windows and macOS readers remain open.
[minor] [#713](https://github.com/ryancinsight/metis/issues/713) reproduces a 2.5944:1 light focus edge, active Copy shortcut after handshake failure and stale focus after event failure on `580b6eaa` in both profiles. The [measurements](docs/VERIFICATION.md#semantic-control-tokens) check the separator, disabling and opaque labels. [Firefox](https://github.com/ryancinsight/metis/actions/runs/52039569644/job/160915913301) reports an 8 px gap as 8 minus 2⁻¹⁶ px from rounded rectangles. Check the computed gap exactly and bound coordinate rounding separately. Playwright WebKit 27.2 exceeds the existing header count on base and candidate. Only Chromium and Firefox verify enabled Submit.
The [audit](docs/adr/0003-framework-conformance/rune.md) reproduces three failures on `875e913a` in both profiles. [#694](https://github.com/ryancinsight/metis/issues/694) protects preedit and deletes whole graphemes. [#696](https://github.com/ryancinsight/metis/issues/696) clips content and bounds overscan. [#695](https://github.com/ryancinsight/metis/issues/695) maps 5,497 extra scalars per weight. The native field for 東京 and 大阪 now differs at 275 pixels in both profiles. Unmapped characters can still share a box.
[#714](https://github.com/ryancinsight/metis/issues/714) found that aleph and the missing glyph painted identical frames on `29077d20`. The [shared gallery](docs/VERIFICATION.md#localized-control-gallery) uses 27 additional Hebrew glyphs per weight. Its software ordering covers unpointed Hebrew lines only. Mixed scripts and installed reader output remain open.
[#716](https://github.com/ryancinsight/metis/issues/716) [software checks](docs/VERIFICATION.md#synthetic-frame-diagnostics) distinguish idle ticks from unchanged renders and count both layouts on a resize round trip. [#715](https://github.com/ryancinsight/metis/issues/715) replaces a reference that replayed the painted list and missed a changed document at (0,0). The [fresh redraw comparison](docs/VERIFICATION.md#incremental-repaint-comparison) covers removal and stacking. GPU parity remains open. [#709](https://github.com/ryancinsight/metis/issues/709) compares 52 [timed frames](crates/metis-frontend/tests/timed_frame.rs) to a clock-free target with independently calculated ink. The semantic badge reaches SESSION CLOSED while the displayed color still moves. Only the software host has this joint pixel oracle. [#697](https://github.com/ryancinsight/metis/issues/697) tracks host projection, shaping, composition and installed input qualification.

## Component ownership [minor]

[ADR 0065](docs/adr/0065-keyed-component-ownership.md) defines [#703](https://github.com/ryancinsight/metis/issues/703) for the two host projections. In [#718](https://github.com/ryancinsight/metis/issues/718) at `dead845b`, editing 72.5 to 80 kg left 0.543750 mL/hr from the old capture beside 80 kg. The [real browser probe](scripts/browser_component_exchange.py) requires no stale result, event or explorer row, then 0.600000 mL/hr on resubmission and an empty remount. The synthetic test also blocks [partial captures](https://github.com/ryancinsight/metis/issues/719) and preserves the client on [local rejection](https://github.com/ryancinsight/metis/issues/720). [Keyed lists](docs/manual/keyed-list.md) use an explicit viewport under ADR 0013 ([#708](https://github.com/ryancinsight/metis/issues/708)). Both host probes compare row keys and positions against linear prefixes. [#745](https://github.com/ryancinsight/metis/issues/745) fixes the nested damage clip that let a child paint pixel (2,0) outside its parent on the 5 × 4 surface.

## Windows UI Automation and package checks [patch]

The [WebView2 job](https://github.com/ryancinsight/metis/actions/runs/50126061629) exceeded 20 seconds on three attempts at `a113d355`. The same tree passed on the PR. The old logs cannot isolate the delay.
[#701](https://github.com/ryancinsight/metis/issues/701) batches properties within one observation, refreshes after actions and records [phase timings](docs/VERIFICATION.md#windows-ui-automation-observations--2026-12-17). The outer limit remains 20 seconds.
The [0.5.1 maintenance releases](https://github.com/ryancinsight/metis/issues/700) restore standalone builds. CI published Moirai crypto 0.12.2, core 0.5.1 and platform 0.5.1 in order. See the [archive and consumer evidence](https://github.com/ryancinsight/metis/pull/756/files). Crates.io required a separate [trusted publisher entry](docs/manual/distribution.md#configure-trusted-publishers-without-keys) for each Métis package ([#755](https://github.com/ryancinsight/metis/issues/755)).
[Development archives](https://github.com/ryancinsight/metis/issues/748) still require the newer provider set. Packaging platform at [848b729](https://github.com/ryancinsight/metis/commit/848b729e329283f9badba1b532d1ca645faa5570) stops at Moirai async 0.14.0. [major] On 60d32217 a fresh resolution fails on Core 0.14. The trial upgrade breaks an existing QUIC caller with E0308. [ADR 0066](docs/adr/0066-moirai-public-type-identity.md) awaits a decision.
[The earlier comparison](https://github.com/ryancinsight/metis/actions/runs/51340579849/job/158610665531) stopped during Git resolution despite a successful job status. [#750](https://github.com/ryancinsight/metis/issues/750) keeps each revision’s Cargo.lock for PR checks and verifies the published archive checksum and lock for named releases. Check fresh resolution separately.

## Windows gate tools [patch]

A [cold Windows QUIC run](https://github.com/ryancinsight/metis/actions/runs/49101786433/job/151041341883) failed extracting cargo-binstall without unzip.
Pin [install-action v2.91.1](https://github.com/taiki-e/install-action/blob/062d82859d20a0f57c83c675991076a8024f2d02/main.sh#L222-L228) for the two Windows jobs. It supports 7-Zip and has checksums for the existing tool versions.

## Affine image placement [patch]

Seven of eleven public regressions fail on `c8692b93`, including a rank-one matrix of 0.1 values.
Compensated products still clip (1/30, 0) at the centre (1/6, 3/10).
The [integer scan](crates/metis-ui-lang/src/image/transform/inverse.rs) passes 228 UI tests and 22 doctests including [both counter widths](crates/metis-ui-lang/tests/presentation/affine.rs).
The 0.5.1 registry and browser checks remain separate.

## Default desktop icons [patch]

CLI 0.6.1 builds on `9f0cd8dc`. The starter already had artwork but native
Windows manifests without `icon` bypassed resource linking. Both macOS
bundle paths and the Linux launcher could omit icon metadata. Three
package regressions failed on that base. The CLI now carries its own mark.

- The Windows resource test checks the default and a distinct override,
  plus missing and malformed declared files. The 8,676-byte default stream
  and a 1,172-byte application-owned group 101 match LLVM RC byte for byte.
  LLD links both into resource-only x64 images with eight and three records.
- For the same unchanged scaffold manifest without an icon, `metis package`
  on `9f0cd8dc` omits `CFBundleIconFile`. CLI 0.6.1 sets it to
  `application.icns` and the bundle bytes equal the starter mark.
- A fresh macOS scaffold with the ICO and field removed passes `dev`,
  `build` and `package`. The bundled executable runs. Its ICNS and every
  inventory length and digest match disk contents. A distinct ICNS replaces
  the mark and a malformed override prevents inventory completion.
- On macOS, `cargo nextest run --locked -p metis-cli --test-threads 2`
  passes 97 tests in both debug and release. Python discovery under
  `scripts/tests` passes 494 tests. The Linux archive tests install into
  an isolated prefix and exercise spaces, a conflicting directory and the
  ID `applications`.
  The Windows and Linux CLI targets pass cross-target Clippy on macOS.
- [Verification on main](https://github.com/ryancinsight/metis/actions/runs/49070949435)
  at `a21d6287` passes 1,019 Windows tests in each of debug and release
  with three skipped per profile. The default resources match all seven
  image sizes in dev, build and package. The MSI stream matches the
  8,391-byte ICO. The custom ICO and project-owned group 101 retain their
  two sizes. MSI install, shortcut, uninstall and Linux Gio activation
  and removal pass.
- On 2026-12-13, visual inspection of the [packaged application](https://github.com/ryancinsight/metis/actions/runs/49074918474)
  on Windows build 26100 at 96 DPI confirms the mark in File Explorer,
  the taskbar, both [title bars](docs/manual/windows-identity.md#inspect-the-windows-icons)
  and both Alt+Tab previews. The inspected EXE matches the distribution
  inventory with SHA-256
  `2690c95e21d4b10ece554c1ba5e50e444950a9f131c57c8c5283f1bb66ef67bc`.
  This package declares its icon in the manifest.
- A [separate build](https://github.com/ryancinsight/metis/actions/runs/49074772078)
  from the same application sources omits the `icon` field and declares no
  project resources. Its EXE contains all seven sizes. The Métis mark
  appears in both title bars and both Alt+Tab previews. Both builds
  return distinct small and large icon handles for each window.
  Visual inspection covers the standard light Windows frame at 96 DPI.
- The [full verification run](https://github.com/ryancinsight/metis/actions/runs/49075483501/job/150958413272)
  exposed a compile error from the Linux icon change. The archive reader
  began using `manifest::FILE_LIMIT` but its standalone build imported
  only the byte limit and path validator. Both builds now use the same
  payload module. On `nightly-2026-08-01`, `cargo check --locked
  --manifest-path fuzz/Cargo.toml --all-targets` reproduced E0425 before
  the fix and passes afterward. For USTAR archives generated with Python
  `tarfile`, `archive_file_count` returns 4,095 and 4,096 for the two
  accepted counts and rejects 4,097 entries. The CLI preflight test
  checks 4,096 and 4,097 total entries for each icon source. The
  generated PNG needs one extra slot. All 98 CLI tests pass on macOS.

## Windows application identity [minor]

At `896d7904` the CLI copied an ICO and wrote a shortcut but never linked
an executable icon. The public scaffold regression received a missing icon
value. The signing regression received the old positional argument error.
With PAL `d5b22e7e` the CLI supplies both resources and rejects invalid
certificate selectors before opening the manifest.

- The CLI test suite at `07446edc` runs 94 cases on macOS. A two-thread rerun passes
  without the process leak indication seen once in the Apple link test.
  The generated project runs through init, dev, build and package. Both
  staged executables match their recorded size, SHA-256 and input echo.
- LLVM RC and the Rust writer agree on every byte of the 8,676-byte
  resource stream. LLD and llvm-readobj recover seven images and a
  104-byte group directory in a resource-only x64 PE. Reordering entries
  changes the linked data. Truncating the last image fails validation.
- Review reproduced acceptance of corrupted IDAT data with a valid chunk
  CRC. CI at `07446edc` rejected a direct decoder dependency and a test
  that only asserted failure. The CLI now uses the existing ADR 0029 image
  boundary. The test requires the Malformed classification for both the
  damaged header and a missing Adler trailer with valid chunk checksums.
  The Start Menu shortcut inherits the verified EXE icon. All 15 distribution
  tests pass, including rejection of the obsolete shortcut override. Branded
  Windows dev launches the executable directly and requires its runtime
  DLLs on the search path. Custom Cargo runner support remains open.
- At `07446edc` Windows MSVC Clippy passes for the CLI and its tests, platform
  library and upstream PAL targets. Broader app and platform test builds
  require Windows C headers for ring and alloca. The later
  [desktop checks](#default-desktop-icons-patch) cover the unsigned MSI
  and visible windows. Qualification with an authorized signing identity
  remains open.
- Python discovery with `packaging` installed passes 487 of 488 tests.
  The follow-wait input test reaches the Windows-only capture guard on
  macOS. It also fails at `896d7904` with that same error.
- Both locks resolve the paired [PAL commit](https://github.com/ryancinsight/Moirai/pull/823)
  from GitHub. A fresh external consumer requesting
  exact PAL 0.12.2 finds only 0.12.1 and earlier in the crates.io index.
  Registry builds need the PAL release. Public trust, timestamps and
  SmartScreen remain independent.

## Device damage [patch]

On `341af3f8`, moving a one-pixel fill from the minimum signed coordinate to the origin leaves a white pixel where a full repaint produces black. A line across the signed range loses its visible row. Recolor omits the origin, and expanding text padding can overflow before the renderer clips it.

[The tests](crates/metis-ui-lang/src/layout/damage_limits.rs) compare clipped and fresh framebuffers in both directions. A region must contain both operands. Preserve a span of exactly `i32::MAX`, request full repaint for larger unions and check inclusive line spans before narrowing. For recolor, the full nonnegative device rectangle covers every allocatable framebuffer. Saturating rectangle union retains its public contract.

[Issue 634](https://github.com/ryancinsight/metis/issues/634) also tracks logical units. Use the checked display scale multiplier for fonts. An accepted size needs at most 1,024,000 thousandths of a pixel. The layout tests check the last admitted step, the first rejection and multiplication overflow. Public angle and pixel-space types remain open.

## Diagonal gradient placement [patch]

On `a21d6287`, the pixel centered at (3.5, 3.5) on an 8×8 square at
45° falls below the midpoint. The black-to-white ramp gives 127 instead
of 128 and the coincident midpoint stops give black instead of white.

The [raster tests](crates/metis-platform/src/rasterizer/gradient/projection_tests.rs)
compare all four diagonals, negative and multiple turns, clipped rectangles,
a full-range signed extent and the representable neighbors of a hard edge.
Center the coordinates before projection. Test a hard edge at the center
of a 3×3 box for every integer angle in a turn and the two angles adjacent
to −90°. Use one final division for every direction. The axes also retain
exact half-pixel distances, including the 195.5 channel tie at 23/30. The [span tests](crates/metis-platform/src/rasterizer/gradient/span_tests.rs)
compare the optimized runs with the scalar result. General stop interpolation
still operates on binary64 fractions. [Issue 634](https://github.com/ryancinsight/metis/issues/634)
retains the public angle and pixel-unit contracts.

## Transition timing [patch]

At `896d7904` the [public sampler](crates/metis-ui-lang/src/transition.rs)
returns 25 for black to white after 10 of 100 ms. The exact channel is
25.5. At half duration, red 0 to 182 with alpha 109 to 255 returns 127
instead of 128. Store a bounded nanosecond count and round the integer
ratios once for linear timing and the symmetric ease-in-out midpoint.
The [tests](crates/metis-ui-lang/tests/presentation.rs) check each output
byte against its half-open rounding interval, including 393,216 alpha and
time combinations. The other cubic samples retain the existing seconds
quotient and bounded bisection. Four pivot cases guard their rounding.
[Issue 634](https://github.com/ryancinsight/metis/issues/634) remains open
for angles, timeout units and coordinate types.

## WebView display scale [patch]

The [WebView2 argument](crates/metis-app/src/frontend/webview/scale.rs)
previously rounded DPI / 96 to four decimal places. At 97 DPI its regression
returned 1.0104 while the native layout used 1.010. Both now call
`DisplayScale::from_dpi`. Since 1000 / 96 = 125 / 12, the twelve consecutive
inputs 96 through 107 cover every possible remainder. At 102 and 114 DPI
the half-thousandth ties round up to 1.063 and 1.188. A zero probe and
unity scale leave the browser arguments unchanged. Values above 412,316,860
DPI exceed the native representation and fail before browser creation.

The production argument test runs on macOS. Windows startup and the
installed WebView2 input check remain separate from conversion evidence.
[Issue #634](https://github.com/ryancinsight/metis/issues/634) also tracks
angle, duration and pixel-space typing.

## Clipboard write admission [major]

At `d4f6fd59` the advertised ceiling was 1 MiB. Both public regressions in
[the frame test](crates/metis-core/tests/clipboard.rs) failed. The
[approved contract](docs/adr/0064-clipboard-write-frame.md) reserves the
110 bytes of envelope and text metadata. The registered command fills the
frame at the limit and the first excess byte fails before dispatch.
Installed clipboard access remains a separate host check.

## Browser dispatch

[patch] On manual run [5b9e30d6](https://github.com/ryancinsight/metis/actions/runs/48999482002)
the [assets](https://github.com/ryancinsight/metis/actions/runs/48999482002/job/150712518928)
succeeded but the [engine matrix](https://github.com/ryancinsight/metis/actions/runs/48999482002/job/150714021527)
and text comparison skipped. Manual and scheduled builds omit path detection.
Both downstream jobs now check cancellation explicitly and require their own
prerequisite to succeed. The two regression cases fail on the old conditions
and pass with the fix. Keep the aggregate requirement for successful assets,
all three engines and the comparison. Only a complete hosted run qualifies
the browser path.

On [d3de2ce0](https://github.com/ryancinsight/metis/actions/runs/49000352910),
Chromium, Firefox and Safari each run the canvas, lifecycle and authenticated
fragment traces. The [text comparison](https://github.com/ryancinsight/metis/actions/runs/49000352910/job/150717104669)
passes five observations per engine. The three native jobs and the WebView2
job pass on the same revision. An external Cargo application pinned to that
commit passes the offscreen toggle and AppKit checks. It builds without
embedded browser dependencies on the Mac and passes strict Clippy on all
three target triples. These results precede the merge of the clipboard change.

## Native integration review

[patch] Combining the [desktop candidate](https://github.com/ryancinsight/metis/actions/runs/49017192123)
with main at `e7d48da3` compiled the new Windows display-scale helper in
a binary with no embedded runtime. On `ef25752a` strict Clippy reported
unused `webview_scale::argument`. Use the same feature and test condition
as the WebView protocol. Both configurations pass the Windows target check.
The [desktop jobs](.github/workflows/native-transport.yml) now lint the
native-only build on every OS before driving it.

```sh
cargo clippy --locked -p metis-app --target x86_64-pc-windows-msvc --no-default-features --features desktop-tests --all-targets -- -D warnings
cargo clippy --locked -p metis-app --target x86_64-pc-windows-msvc --all-targets -- -D warnings
```

[major] Compare the locked Rustdoc APIs for `metis-platform` on Windows
between `e7d48da3` and `4c6f3a50`. All features pass 196 checks. Disabling
defaults on both revisions reports `struct_missing` for `WebViewSurface`.
A separate consumer importing all eleven WebView exports and `NativeSurface`
compiles on the base, fails with E0432 on the native-only build and compiles
again with defaults or with `--no-default-features --features webview2`.
The explicit migration passes 196 API checks against the original Windows
configuration. Keep this [breaking change](CHANGELOG.md) in 0.6.0 and
review it before publication. The migration does not make the original
feature selection compatible.

The [main and scheduled publisher](.github/workflows/rust-release.yml)
[selects](https://github.com/ryancinsight/atlas/blob/0e074f34e4ca63423c4e4ba86a39734269492555/.github/actions/crates-pending/crates_pending.py#L95-L131)
missing versions of eligible packages. Comparing Cargo metadata against
the sparse index found 12 missing versions on the 0.6.0 branch and none
at main's versions. Integration with `d27ce70c` preserves the 0.5.0 library
versions, the unpublished 0.6.0 CLI, and Moirai PAL 0.12.2. The CLI enables
WebView2 for Windows development and uses the same UI language dependency
as main for validating application icons.
The 0.6.0 changes are available from Git until the separate release.

## Native forms

[minor] 0.6.0, 2026-12-13. [PR #687](https://github.com/ryancinsight/metis/pull/687) adds [form controls](crates/metis-platform/src/native/controls/design.md) missing at `a21d6287` (E0432 and E0599). Stable horizontal scrolling keeps a stationary caret at byte 83 instead of selecting 76..83. Drag release works without intermediate moves.

Review at `1b02cc7b` reproduced four failures. A minimized panel lost focus and IME cancellation events, leaving a dropdown ready to commit or blocking typing after restore. Empty composition hid selected text. With one byte free, a two-byte preview let Backspace delete committed text. At `836dafbe` suspension clears transient state and retains focus-loss handling. Invalid previews keep the IME active. All 27 driver tests pass, including exact cancellation pixels, within 211 desktop platform tests.

```sh
cargo nextest run --locked -p metis-platform --no-default-features --features desktop
cargo run --locked -p metis-platform --no-default-features --features desktop --example native_form -- --check-window
```

The [first run](https://github.com/ryancinsight/metis/actions/runs/49075894257) passed AppKit, Win32, X11, Wayland, WebView2 and three browser engines. The non-WASM Unicode dependency rule and [#685](https://github.com/ryancinsight/metis/pull/685) archive fix resolved both build failures in [combined verification](https://github.com/ryancinsight/metis/actions/runs/49076335791). A Git consumer checked layout at 31 widths and four DPI levels and matched all 1,474,560 form bytes. The original panel retained its RGBA SHA-256 `648fdba4c352d67439ee2048417ff2d0fa791b4581c1aa688874fbaaad25a182`. Live sessions dispatch window-local events. System IME, screen readers, unlocked desktop captures, shared DOM lifecycle and release authorization remain separate.

## Native controls

[minor] 0.6.0, 2026-12-12. On `d13a48e0`, importing
`metis_platform::native::controls` fails with E0432. The new
[panel](crates/metis-platform/src/native/controls/design.md) uses the
existing native application contract. Ten driver cases pass locally.
The first full redraw lost the hover state of a stationary pointer.
Recomputing its hit after layout restores the same bytes across a resize
round trip. With a full signed integer slider, a stationary click at
the first column also reset the first keyboard step to the minimum.
The repaired hit test distinguishes that column from dragging past it.

```sh
cargo nextest run --locked -p metis-platform --no-default-features --test native_controls
cargo run --locked -p metis-platform --no-default-features --features desktop --example native_controls -- --check-window
```

A fresh project using `metis-platform` from Git at `fb8763b8` failed
`cargo generate-lockfile` because the Hermes default branch supplied
0.11.0 against a 0.10 requirement. The workspace lock concealed the
mismatch. The manifest and both locks now select
[Hermes at a3e543ec](https://github.com/ryancinsight/hermes/commit/a3e543ec44bc30ce751427c7bb4852ca7e8cacf0).
Both runs pass 189 platform tests with desktop support, and the initial
448 × 400 RGBA frames agree in all 716,800 bytes. Before publication,
verify Hermes 0.11 availability in the registry as well as Git resolution.

The AppKit example exercises drag, left arrow, lock, disabled input,
switch, Tab and reset. The [desktop jobs](.github/workflows/native-transport.yml)
run the same example on Win32, AppKit, X11 and Wayland. Check each job on
the candidate revision before claiming host coverage. The portable
projection checks are separate from operating-system assistive client tests.
The 0.7 shared software and DOM lifecycle remains open.

## Desktop window sessions

[minor] 0.6.0, 2026-12-12. On base `217d6ed4` the interactive form
rejects macOS and the windowed plan fails at argument parsing. The
[implementation](crates/metis-platform/src/native/desktop/design.md) uses
the existing Win32 provider and target-specific AppKit, X11 and Wayland
surfaces. `NativeSession::open` creates a real window or reports an error.
The offscreen and browser commands remain independently selectable.

**Optional Windows WebView2 host.** On `7a0b8878`, the Windows graph for
`cargo tree --locked -p metis-app --no-default-features --target x86_64-pc-windows-msvc -e normal`
still selects `webview2-com` 0.39.1. The disabled-role regression fails
at the first invocation. With the feature split, only the default build
selects the bindings. Both pass strict Windows cross-target Clippy, and
all 61 native-only app tests pass locally with `desktop-tests`. The
[workflow](.github/workflows/native-transport.yml) checks the native-only
executable separately from the packaged form and browser runtime.

**Hosted feature comparison at `0b88f89d`.** The standalone native build
passes all 11 process cases per OS, including refusal of disabled page
roles. The window suites pass on [AppKit](https://github.com/ryancinsight/metis/actions/runs/48998814199/job/150710343034)
(2), [Win32](https://github.com/ryancinsight/metis/actions/runs/48998814199/job/150710343120)
(2), [X11 and Wayland](https://github.com/ryancinsight/metis/actions/runs/48998814199/job/150710343094)
(3 each). Win32 and X11 report the expected 900 × 700 frame, 0.36 mL/hr
and 0.72 mg/hr on both audit sequences. Weston presents at 1600 × 1200.
The [default WebView2 job](https://github.com/ryancinsight/metis/actions/runs/48998814199/job/150710342769)
changes the field from `demo` to `A11Y-V03` through UI Automation, invokes
the button, reads both rates and audit sequence 2, then exits successfully.
The separate transport and Apple lint jobs flagged missing backticks around
the runtime name in Rustdoc. The documentation fix passes local strict
Clippy. These results concern the named desktop jobs only.

A fresh external Cargo consumer pinned the Git revision above, disabled
default features and enabled `desktop`. A toggle control rejected a click
at its exclusive right edge, changed only pixels inside its damage region,
restored the full frame on its second click and accepted the same transition
in an AppKit session. A standalone app copy also ran a Unicode edit and
calculation with only its own directory on the executable search path.
No WebKit framework appeared in its direct dynamic dependencies.

**Hosted desktop runs at `eadf9218`.** [Windows](https://github.com/ryancinsight/metis/actions/runs/48997625836/job/150706509162)
passes both live window cases and the Win32 resize, Return, pointer, GDI
and shutdown journey. Frontend 2836 submitted at 900 × 700 with sequences
2 and 3. [macOS](https://github.com/ryancinsight/metis/actions/runs/48997625836/job/150706509164)
and [Linux](https://github.com/ryancinsight/metis/actions/runs/48997625836/job/150706509133)
also pass. The workflow identified a ShellCheck diagnostic for the Weston
startup command and three module manifests over the Atlas implementation
budget. The follow-up keeps the socket wait in the parent shell, moves the
desktop and offscreen implementations to their own files and leaves the
private Windows adapters in charge of their public exports.

**After merging main.** Candidate `7dcb9640` integrates `d4f6fd59`. The
commands below pass with 953 workspace tests, 57 doctests, both AppKit
window cases, strict workspace and cross-target Clippy, formatting,
lock verification and offline cargo-deny. The platform comparison against
`d4f6fd59` passes 196 SemVer checks and skips 57. An 80 kg AppKit plan
submits at 1600 × 1200 and verifies 0.480 mL/hr and 0.96 mg/hr.
Chromium 158 passes the rebuilt canvas and four-cycle lifecycle traces
at both 1× and 2×. The Mac session remains locked.

The rebuilt Linux ARM64 executable and integration binary pass all three
cases on each of Xvfb and Weston in a fresh offline guest. The X11
session at 900 × 700 passes the [ordered transcript check](scripts/native_input/submissions.py)
with two submissions from the same frontend. Four independent Weston
sessions each report 1600 × 1200 on first presentation and submission.
The follow-up changes only tests, scripts, workflow and documentation.
Its 492 Python tests pass, including rejection of stale owners, wrong
rates, duplicate submissions and premature shutdown. Actionlint 1.7.12
with ShellCheck 0.12.0 passes on the desktop workflow. The [Win32 journey](scripts/windows_native_input.py) runs on the hosted desktop above.

**Executed on Apple Silicon at `e6dfa3f3`.** Core Graphics listed the interactive
child's visible window. The desktop suite below runs the real supervised
form and validates a Unicode edit, activation, menu state, theme, painted
hit tests, keyboard activation and fresh submissions. One poll initially
left a pending focus loss that dismissed the first menu. After waiting
for the initial focus notification, twelve consecutive seven-action runs
presented 1600 × 1200 at 192 DPI and each verified three audit records.
The macOS session was locked. Window capture and separate OS keystroke
delivery could not be verified. The tests deliver application events.

```sh
cargo nextest run --locked -p metis-app --features desktop-tests --test window --test-threads=1
cargo nextest run --locked --workspace
cargo clippy --locked --workspace --all-targets --features metis-app/desktop-tests -- -D warnings
cargo test --locked --workspace --doc
cargo semver-checks -p metis-platform --baseline-rev 217d6ed4 --release-type minor
```

The display suite passes 2 tests. The workspace passes 948 tests, 57
doctests and strict Clippy. SemVer checks pass 196 with 57 skipped.
The locked metadata, build-link review and offline cargo-deny checks
pass. The 485 Python tests pass. The rebuilt browser bundle passes the
Chromium lifecycle and canvas probes at scale two on Chrome 158.

**Executed in Linux at `e6dfa3f3`.** An isolated ARM64 Alpine 3.23.8 guest with kernel
6.18.60 runs the same executable and test binary on Xvfb 21.1.23 and
Weston 14.0.2. Each passes three tests, including denial with both displays
absent. X11 server events resize the live window to 900 × 700, enter
`xyz`, submit with Return and a pointer click, then exit via Escape.
The Xvfb screen capture shows `demoxyz`, 0.360 mL/hr and audit sequence
3. Both submissions report 900 × 700 and the parent verifies three records.
At 2× Weston originally received the first action at 800 × 600. After
synchronizing with the first compositor callback, four independent launches
each present and submit at 1600 × 1200. The private guest has no network
or host mounts during verification. The XKB server warns about unmapped
multimedia keys and Weston reports missing drag cursor artwork. Those
paths remain untested. Both displays are virtual.

**Cross-target checks.** Strict all-target Clippy for `metis-platform` and
`metis-app` with `desktop-tests` passes on `x86_64-unknown-linux-gnu` (Zig
0.14.1 C compiler) and `x86_64-pc-windows-msvc` (Clang CL, LLVM librarian,
freestanding ring headers). These checks do not link or run an OS window.
The [display jobs](.github/workflows/native-transport.yml) exercise AppKit,
Win32, Xvfb and headless Weston. They include Linux display denial, X11
server input and a Win32 focus, resize, SendInput and GDI readback test.
The [initial main job](https://github.com/ryancinsight/metis/actions/runs/52048633840/job/160934126183) stopped in Wayland setup. The failed log command obscured the precise stage. Discover the sole managed X11 client before requesting focus and report each setup phase. The [release checks](https://github.com/ryancinsight/metis/actions/runs/52037586303) and [installed probes](scripts/native_input/design.md#installed-desktop-07) cover resize, ordered keyboard and pointer submissions and shutdown. AppKit's first Return and click at 1800 × 1400 produce records 2 and 3.
IME and physical monitor transitions remain separate from the [AsterSlice qualification](https://github.com/ryancinsight/metis/issues/629).
The macOS and Linux adapters retain local accessibility projections. System accessibility, WebView parity and sandbox qualification remain open.

Use the workspace for `desktop` until the [coordinated release](https://github.com/ryancinsight/metis/issues/748). Platform 0.5.1 lacks this feature and 0.6.0 remains unpublished.

## Native application automation

[minor] 0.6.0 candidate on `a003307c`. Four of the five new process tests
fail on that base at argument parsing. Invalid plans already fail there.
The [driver](crates/metis-platform/src/native/driver/design.md) shares the
native lifecycle. The [command](crates/metis-app/README.md#drive-the-native-form)
runs the form on its existing private pipes. A menu check reads the disclosure
state. Repeat submissions require a new audit sequence. Only explicit steps
run. A failed check ends the plan before the next dispatch.

On Apple Silicon, `cargo nextest run --locked --workspace` passes 944 tests
including ten driver and command tests. The pixel comparison unpacks every
ARGB word independently and checks a 600 × 800 resize from 800 × 600.
A separate coverage case changes every source pixel and presents two.
Boundary cases include 1,024 and 1,025 events, Unicode input, 4,096 and 4,097
plan bytes, and invalid operations before submission. Intermediate Nextest
runs flagged open output handles in the HTTP and invalid-plan tests. The
full run reports none. The cause remains unconfirmed.

`cargo test --locked --workspace --doc` passes 57 tests. Strict all-target
Clippy passes. `cargo semver-checks -p metis-platform --baseline-rev a003307c --release-type minor`
passes 196 checks with 57 skipped. With Python 3.13 and
`scripts/requirements-release.txt`, all 485 script tests pass. The native
capture script now validates portable arguments before requiring Windows.
Actual Windows input still needs an installed desktop.

Run `python3 scripts/browser.py build` and the separate Chromium
workbench and canvas commands in the [browser workflow](.github/workflows/ci.yml).
Chrome 158 exercises four disconnected remounts, accessibility, assets and
text geometry at scale two. Canvas verification covers the two 100 × 80
bitmaps and a 200 × 160 element screenshot. These results leave Firefox,
WebKit, installed native windows and [Safari file admission](https://github.com/ryancinsight/metis/issues/664)
open.

**Publication hold.** [Version selection](#native-integration-review) also
covers metis-starter and metis-webview-page despite their absence from
the named release list. Coordinate release approval before advancing the
workspace version. Refresh registry and consumer evidence after publication.

## Browser canvas and clipboard [patch]

[PR #660](https://github.com/ryancinsight/metis/pull/660) and main added independent jobs to the same browser step sequence. Run the canvas first, then the Chromium clipboard and workbench traces whenever their driver started successfully. Any failed trace still fails the browser job. The example uses registry Iris 0.2.2 as a development dependency. Local verification passed 85 web tests and 62 harness tests. The [hosted run](https://github.com/ryancinsight/metis/actions/runs/48935090140) produced equal initial, panned and reset values for Chromium, Firefox and Safari. The [separate local-file check](https://github.com/ryancinsight/metis/issues/664) remains open.

## Canvas notifications [minor]

[PR #661](https://github.com/ryancinsight/metis/pull/661) targets 0.6.0.
A listener releases the event queue before notifying its consumer. The Iris
example owns at most one pending Moirai frame and drops its task before
the surface. In Chrome 158 at device scales 1 and 2, a trusted five-step
drag moved the marker by 25 pixels. From a fresh scene, two synthetic wheel
events in one task advanced the tick and upload counters from (0, 1) to
(1, 2). A synthetic Home event restored the initial pixels at (2, 3).
Stopping in the same task as a further burst left both counters unchanged.
The cross-engine trace checks the manual and scheduled paths separately.

## Clipped raster paths

[minor] [Issue #647](https://github.com/ryancinsight/metis/issues/647)
targets 0.6.0. The existing renderer intersects continuous endpoints and
restarts Bresenham, losing midpoint decisions. In a 4 × 3 frame the path
from (−10, −4) to (6, 3) must visit (0, 0), (1, 1), (2, 1) and (3, 2).
[ADR 0028](docs/adr/0028-bounded-vector-stroke.md) derives the index
interval and the entry error. Label exclusion retains the source equation
while constraining its domain to the visible endpoints.

All four discriminating tests fail on f7709a1f. On the branch stacked
on 687e4b4c, `cargo nextest run --locked --workspace` passes 932 tests.
The differential suites cover all 50,625 ordered paths on a 15 × 15
surface against its central 5 × 5 crop, plus four glyph sizes on crossing
paths from a 12 × 12 endpoint domain. They check exact anchor counts,
pixel queries, direction and extreme signed coordinates. Both crates
pass 34 doctests in total. Formatting, strict workspace Clippy, WASM
compilation and all 12 visual comparisons pass. With a minor release
assumption, cargo-semver-checks against 687e4b4c passes 196 checks per
crate with 57 skipped each. This is source compatibility evidence only.
The same checks pass against 687e4b4c on integrated `02edc7a5` with [hosted verification](https://github.com/ryancinsight/metis/actions/runs/48904766103).

## Fractional disks

[minor] [#668](https://github.com/ryancinsight/metis/pull/668) targets 0.6.0.
For center (2.25, 2.75) and radius 1.25, independent horizontal chord
intersections at 16 midpoints per row give all 25 expected alpha bytes.
Their sum is 1,254. Translating the center to (−0.25, 0.75) leaves exactly
239 and 170 in the first column. The existing compositor clips and blends
each covered pixel once. These checks qualify the sampled raster only.
Browser interaction is qualified separately by the canvas trace.

## Presentation and packaging regressions

[patch] Base `f7709a1f`, targeting 0.5.1. Cases #630–632, #635–637 and
#646 cover the public parser, geometry, sampling, alpha and stroke path.
The ten captures move only four results text boxes each, down 10 px at
unit scale for the previously uncounted actions margin. #639–641 and #644
cover wheel direction, byte bounds, unique environment keys and manifest
rejection. #648, #652 and #653 cover desktop escaping, archive field splits
and command completion.
[patch] Under [#638](https://github.com/ryancinsight/metis/issues/638), an edit below a referenced group left both its external name and description stale on `6fed0075`. The shared projection refreshes both and inserts one separator across nested text. On `43db9062` a 6,000-byte group still overflowed. Role-based naming now skips that aggregate while a button or an explicit reference still rejects the same oversized alternative. The 36-element capture preserves the command status. Chrome corroborated 16 role and name checks. Installed assistive technology remains unverified.
#642, #643, #654 and #655 cover DOM write consistency, clipboard admission, reused explorer slots, the themed Copy result action and nonfatal native text rejection. For #655 the accessibility SetValue path propagated PayloadTooLarge beyond the event handler. An invalid replacement now preserves both identifier copies and the accessibility revision, and a 128-byte replacement in the same batch repaints. The native event tests run outside Windows by keeping the real form and limiting only the platform launcher to Windows. The dark menu correction changes 5,138 pixels inside the Copy result button.

[Chromium clipboard](https://github.com/ryancinsight/metis/actions/runs/48908701445/job/150418848948) passed on `4d515905`. Both [Safari attempts](https://github.com/ryancinsight/metis/actions/runs/48908701445/job/150423760985) reported a white pixel and InvalidStateError on independent and application canvases. As in [RITK #1116](https://github.com/ryancinsight/ritk/pull/1116), the embedding harness now requests frequent reads at the first context acquisition. Chrome locally matched all 8,000 control and 8,000 application pixels. Keep the full screenshot comparison and the separate local-file and scientific requirements of [#664](https://github.com/ryancinsight/metis/issues/664).

On Apple Silicon, `cargo nextest run --locked --workspace` passes 930 tests.
Strict workspace and WASM Clippy pass. The workspace, browser asset and
visual Python suites pass 41 tests. Running both presentation and image examples twice verifies all
12 PNGs with the repository visual comparator. Interactive zsh and Bash
complete `metis bu` to `build`. PowerShell 7.7.1 also completes the shell
and dev option prefixes. The [Linux test](scripts/linux_package.py) sends ten arguments through GLib and compares the exact installed argv. USTAR preflight accepts a 100-byte name across a nonfinal slash and rejects 101 bytes before compilation. The macOS package replay checks only the fixture, resource and direct execution. Ubuntu owns desktop activation and removal.

Chrome with the release WASM host and local Metis WebSocket service
reproduces stale error text and retained result IDs on the base renderer.
Replay a 1,048,577-byte input followed by valid text, submit two distinct
references, select row 1, collapse and reopen group 0, then open Session
details and trigger a render. The status recovers, reused slots expose
only their current IDs, and the event message returns after the fragment.
The fixture substitutes a free loopback port for occupied 8765 in its
temporary HTML. The committed policy is unchanged. Chrome also reports an
inline style restriction and ignores frame-ancestors in meta. Recheck
with the deployed headers. For [#643](https://github.com/ryancinsight/metis/issues/643), the pinned Moirai PAL checks the same UTF-8 limit before returning text. The [hosted Chromium replay](scripts/browser_clipboard.py) requires 1,048,576 bytes to survive and one additional byte to leave both the control and model intact. It checks the next keystroke and both copies. The Rust regression separately checks model rejection. Windows IME integration remains unverified.

At `a9f4f27a`, `cargo package --locked -p metis-platform -p metis-ui-lang` passed with the [published Moirai PAL 0.12.1](https://github.com/ryancinsight/Moirai/actions/runs/48916784489). Both Git graphs select `2bb509c3`. The public archive has the same source revision and SHA-256 `2e73a234a46a914da516ca0fa07744ae1f281b6a07853f01a0197c2722c98e1f`. The local registry supplied only the two Métis candidates in place of public archives. Fresh and locked consumers verified all 20 pixels of a six-pixel rectangle on a transparent surface, one layout command and malformed closing-tag rejection.

The same consumer against crates.io alone resolved PAL 0.12.1 but failed with E0433. The published metis-platform 0.5.0 lacks the Eunomia 0.12.2 derive feature for `Pod` and `Zeroable`. Both candidates still share version numbers with different public archives. Reconcile versions and rerun after publication.

The previous standalone fuzz graph used e3840319 and failed before
execution. All 14 targets compile under the pinned nightly with
`cargo +nightly-2026-08-01 check --locked --manifest-path fuzz/Cargo.toml --bins`.
Nightly reports a pre-existing atomic method deprecation in output_reader.
The Linux campaign remains a separate hosted check. Use isolated Cargo
target directories when verifying these worktrees. A shared directory
reused the earlier desktop argument encoder in a local rerun.

## Incremental release baseline

Reviewed the [14-package 0.5.0 workspace](Cargo.toml) at
[6e67f4c](https://github.com/ryancinsight/metis/commit/6e67f4c261a16be045ac667b277b8ea667a4c567).
The root integration package's [0.5.0 registry release](https://crates.io/crates/metis-ui/0.5.0)
is available. The installed desktop and Python channels require their own receipts.

The manifest history is tracked from 0.1.0 onwards in the checklist, with
source versions, reconstructed checkpoints and registry receipts recorded
separately. The next patch uses the [HTTP lifecycle tests](crates/metis-web/src/http/lifecycle_tests.rs)
and a real host session. See the [backlog milestone](backlog.md#metis-stable-qualification)
and the [release checklist](docs/backlog/v1-release-checklist.md) for the ordered
sprints and expected evidence.

The Atlas board check reports 22 existing schema findings, including `METIS-CURRENT-PROVIDERS-001`. Verify each item against its delivery evidence, archive completed work and rerun the board check before the freeze.

## Moirai RSA provider — 2026-11-22 [patch]

Removing the waiver exposed RUSTSEC-2023-0071 in RSA 0.9.10. The workspace and fuzz lockfiles now resolve one Moirai Crypto 0.12.1 and one RSA 0.10.0 each. Both graphs retain the Git source used by the webview. The workspace passes all four dependency checks and 121 core, host and backend tests, including capability scope and audit-chain integrity. RITK consumes this change through its Metis lock.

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
At that delivery point, the 213 authored Windows controller lines remained
unchanged; [PR 604](https://github.com/ryancinsight/metis/pull/604) later retired
them.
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
no JavaScript; the two shared initialization modules retain six authored lines.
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

## Authored JavaScript inventory — 2026-11-28

Three authored browser initialization modules remain: shared browser
`bootstrap.js` (50 bytes, three lines), canvas `canvas-input.js` (225 bytes,
seven lines) and starter `main.js` (54 bytes, three lines). Together they are
329 bytes and 13 newline-terminated lines. Rust selects the packaged workbench
or HTTP application from explicit page metadata; an unmarked import performs no
application work. The
stored 37,607-byte `frontend/webview/generated/page.js` is generated
wasm-bindgen interoperability plus generator-owned initialization, not authored
application logic. Test-only script snippets remain outside this inventory.

Both packaged Windows pages contain no inline script body or event handler and
load only generated `page.js`; `frontend/webview/assets.rs` embeds their HTML,
CSS, generated loader and WebAssembly module. Rust now owns the retired 213-line
controller behavior. [PR 604](https://github.com/ryancinsight/metis/pull/604)
records the installed outcomes it exercised; the
[page lifecycle item](backlog.md#METIS-WEBVIEW-RUST-001) retains the Windows
acceptance cases that evidence did not establish.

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

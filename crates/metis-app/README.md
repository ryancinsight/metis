# metis-app

One application executable composes the backend and presentation libraries.
The parent owns session keys, authorization and audit state; it relaunches its
own executable through Moirai with a presentation role and private pipes.
Both processes contain the same compiled code, but hold separate process state.

```powershell
cargo run --locked -p metis-app -- 60 2 0.2
```

The console demonstration prints a flow of 0.36 mL/hour and a drug rate of
0.72 mg/hour. `--help` prints invocation syntax. The internal
`--metis-frontend` argument selects a child role; it grants no authority.
Windows job containment bounds the managed session, not OS permissions.
The visible native host uses the same executable and private IPC on
macOS (`AppKit`), Windows (Win32) and Linux (Wayland or X11).
Its form implements Metis's reusable format-neutral `NativeApplication` host
contract. The platform loop owns the window, finite waits, presentation and
cleanup. The form handles text, IME and submit events.

```powershell
cargo run --locked -p metis-app -- --metis-native-window 60 2 0.2
```

Click a number or press Tab from Patient ID to edit weight, concentration
and dose in order. Typing replaces the selected number. Left and Right move
the caret. Up and Down or the adjacent buttons change a complete nonnegative
number by one unit, stopping at zero. On an empty field Up sets one
and Down sets zero. Up from a negative value returns to zero. Select **Theme** to choose System
preference, Light, Dark or High contrast. Escape cancels an open selector. Press Enter or click Submit calculation to send the complete
capture. A partial number clears the old result and identifies the field
to correct. See the [keyboard controls](../../docs/manual/native.md#run-the-visible-form).
The window handles resize, DPI, focus and close events. The interactive session has a
finite five-minute supervisor budget; it does not grant file, network or device
permissions.

Use a graphical login. On Windows the native window and window driver
inherit only `SystemRoot` for installed text services. The `WebView2` role
uses the existing runtime paths. Headless and offscreen processes start
with an empty environment.

On Linux, run in a session with `WAYLAND_DISPLAY`
and `XDG_RUNTIME_DIR` or with `DISPLAY` and X11 authorization. The child
receives those display settings and the X authority path. When X11 uses
the default location, the parent derives the path without passing `HOME`.
Install the matching desktop runtime libraries, including libxkbcommon.
A missing display fails the window request. Use the offscreen mode below
on a headless worker.

## Select the desktop runtime

Use `cargo build --locked -p metis-app --no-default-features` for the
native executable without `WebView2`. This package keeps its interactive
and driven native windows, offscreen rendering and browser service roles.
Only the embedded Windows page needs the default `webview2` feature.
Requests for that page in the native-only build fail before starting a
session. Use a separate package build because Cargo unifies features
requested by all packages selected in one invocation.

## Drive the native form

From the workspace root, supply a JSON array as one argument followed by the
usual three numeric inputs. Use synthetic values only. Command arguments can
appear in process listings and shell history.

```sh
cargo run --locked -p metis-app -- --metis-native-drive '[
  {"op":"focus","id":"label-patient"},
  {"op":"set_value","id":"label-patient","value":"demo-界"},
  {"op":"expect_value","id":"label-patient","value":"demo-界"},
  {"op":"set_value","id":"label-weight","value":"75"},
  {"op":"set_value","id":"label-conc","value":"2.5"},
  {"op":"set_value","id":"label-dose","value":"0.5"},
  {"op":"activate","id":"btn-calc"},
  {"op":"expect_name","id":"output-rate","name":"Rate: 0.900 mL/hr (2.25 mg/hr)"}
]' 60 2 0.2
```

Replace `--metis-native-drive` with `--metis-native-window-drive` to present
the same plan in a desktop window. The window closes when the plan ends.
The runner pumps native events between actions. Closing it early fails the
plan. A successful windowed run reports `native_window_presented=WIDTHxHEIGHT`
in device pixels. Actions go straight to the application, so they do not
move the system pointer or type into other programs.

Both modes use private IPC and leave the clipboard plugin unregistered.
Parent and child validate the entire plan before execution. The array must
be nonempty and fit in 4,096 UTF-8 bytes including JSON syntax. Unknown fields
are errors. Every step resolves its authored `id` in the current semantic tree.
Use `--metis-semantic-capture` to inspect the initial document.

| Operation | Additional field | Condition for success |
| --- | --- | --- |
| `focus` | None | The enabled, focusable control has focus. |
| `set_value` | `value` string | The editable control exposes the requested value after delivery. Patient ID accepts up to 128 UTF-8 bytes without control characters. Each number accepts up to 24 printable ASCII characters without spaces, enough for a binary64 round trip in scientific notation. |
| `activate` | None | A number steps, a theme is selected, a menu toggles, a local command reaches its expected state or submission returns a fresh audit sequence. Copy result is unavailable. |
| `click` | None | Click the painted center. An editor takes focus and a button must activate. |
| `press_enter` | None | The target already has focus. Enter submits from an editor or activates the focused button. |
| `expect_value` | `value` string | The accessible value matches exactly. |
| `expect_name` | `name` string | The accessible name matches exactly. |
| `expect_expanded` | `expanded` boolean | The disclosure reports the specified state. |

A hidden or missing target, rejected input or failed assertion ends the
command with a nonzero exit and a one-based step number. Earlier actions
remain applied. Check the exit status, even if a prior submission succeeded.
The successful example reports `native_steps=8` and two verified audit records
on stderr. Stdout stays reserved for IPC. The supervisor applies its normal
ten-second noninteractive session limit.

To verify a desktop, run the display suite serially from the workspace root.

```sh
cargo test --locked -p metis-app --features desktop-tests --test window -- --test-threads=1
```

## Run the Windows `WebView`

On Windows with the `WebView2` runtime installed, the same executable can host
the packaged HTML5/CSS form. The page-to-host bridge forwards bounded typed
JSON to the unprivileged presentation process, which submits through the same
supervised private IPC and returns the backend result to the page:

```powershell
cargo run --locked -p metis-app -- --metis-webview 60 2 0.2
```

At startup, the `WebView2` host rounds system DPI to the same thousandth of
a device pixel per CSS pixel as native layout. A probe that returns zero
or the standard 96 DPI leaves the browser scale unchanged.

The `WebView` host disables devtools and default context menus, denies new-window
navigation, restricts resources to its generated package directory and grants
no filesystem, network or process authority to page code. Moirai also denies
every `WebView2` permission request before profile or OS prompting and sends a
typed `permission_denied` message back to the page. The separate permission
probe requests geolocation, camera, microphone and notifications in sequence;
each result row distinguishes host denial from browser-level rejection or an
unavailable API. Close the window or press Escape to complete the bounded
session.

To inspect the rendered permission page without relying on desktop compositor
capture, pass an absolute PNG path to the capture role:

```powershell
cargo run --locked -p metis-app -- --metis-webview-permission-probe-capture C:\captures\metis-permission-probe.png 60 2 0.2
```

The `WebView2` host writes the page-owned `CapturePreview` PNG once, then keeps
the same bounded interactive session until the window closes or Escape is
pressed. The role does not grant the requested capabilities or move permission
policy into application code; the page is a visual probe for the host policy,
not an application permission broker.

The same executable can serve one authenticated browser session through the
bounded loopback WebSocket role:

```powershell
cargo run --locked -p metis-app -- --metis-browser-service http://127.0.0.1:8080 8765 66666666666666666666666666666666
```

The browser service accepts the optional `--response-delay-ms MILLISECONDS`
probe flag with a value from 1 through 30,000. It delays successful clinical
responses through Moirai's asynchronous timer so a browser host can verify
stop/remount cancellation against a real service boundary.

The service validates the browser `Origin` before the HTTP upgrade, binds the
configured session context and exits after the peer closes. This role is a
local conformance host; it does not provide TLS or operating-system permission
isolation. The complete browser workflow is in the [user manual](../../docs/manual/browser.md).

The same executable also exposes a bounded loopback HTTP fragment role. It
uses the first-party Moirai HTTP transport and the same origin, session and
capability policy; it serves at most 64 requests before orderly teardown:

```powershell
cargo run --locked -p metis-app -- --metis-http-service http://127.0.0.1:8080 8766 66666666666666666666666666666666
```

The HTTP role accepts the same bounded `--response-delay-ms MILLISECONDS`
probe (1 through 30,000). It delays each response with Moirai's asynchronous
timer so the HTTP page can verify abort, reset and stale-generation handling
against the real service boundary.

`POST /v1/session` accepts a `HandshakeRequestPayload`, and authenticated
`POST /v1/fragments` returns a bounded `FragmentPatchSet` for the registered
UI plugin. `GET /health` is a text-only readiness probe. Every route requires
the exact configured `Origin`, and the handshake principal must equal the
launcher-supplied session identity. Arbitrary HTML, scripts and DICOM data are
not part of this service boundary.

See the [user manual](../../docs/manual/distribution.md) for portable and
installer workflows and the [application decision](../../docs/adr/0006-application-entry.md)
for process boundaries and migration from the removed demonstration commands.

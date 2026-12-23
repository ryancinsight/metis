# Desktop presentation for native sessions (0.6.0)

Implements the surface contract of ADR 0024 for [Métis #629](https://github.com/ryancinsight/metis/issues/629).
A caller selects an interactive window, a driven window, an offscreen plane
or the existing web frontend. Failure to open a desktop ends that request.
The supervised child owns the window on its main thread. IPC, command policy
and rendering remain in the existing layers.

ADR 0015 rejects a second loop beside the Moirai Windows provider. Keep
Moirai on Windows. On macOS and Linux its locked PAL has no native window
provider. Use a single winit event loop there and softbuffer to submit the
existing packed pixels. This avoids per-OS unsafe bindings and a browser or
second UI toolkit. Keep those dependencies behind the desktop feature on
these two targets. Windows-only WebView2 and browser roles stay independent.
The portable semantic projection remains available for driving the form.
Moirai owns the shared AccessKit conversion. Windows keeps its UI Automation
provider. Attach the winit adapter only on macOS and Linux.

## Independent web runtime selection

Native layout, events and presentation do not depend on a browser engine.
The Windows adapter compiles its embedded host only with `webview2`.
Keep it in the platform and app defaults for existing Windows callers.
Workspace libraries disable platform defaults to avoid pulling the runtime
back into a native-only application through feature unification. The
Windows development CLI explicitly selects the embedded host. Build the
app separately with `--no-default-features` to exclude its WebView2 bindings
and web assets. Disabled roles fail before spawning a supervised child.
The browser server and web application keep independent entry points.

The matrix checks the normal dependency graph and runs the native-only
executable under each desktop provider. A separate job edits and submits
the default Windows application's packaged page through UI Automation.
The two runs use the same input values and verify the same computed rates.

## Invariants and checks

* Given the same application and admitted event slice, interactive and driven
  windows take the same transition. A terminal batch closes a live surface
  once or observes destruction. No later input reaches the application.
* On AppKit, winit queues an initial focus notification during window
  creation. Launch and redraw can each return from the pump before it is
  delivered. Drain through that notification or a terminal event before
  accepting the first action, bounded by the maximum native wait. Otherwise
  a late initial focus loss can close a menu opened by the first action.
* Wayland assigns the output after the first buffer commit. Request a
  redraw behind that commit's frame callback and pump until it arrives
  or the window closes. Queue geometry and scale changes in order. The
  application consumes them before any scripted input. Sending input
  immediately after the commit could hit a frame at the wrong scale.
* Given an initial logical extent and scale s, the compositor determines the
  physical extent. Forward actual physical coordinates and the closest integer
  DPI to 96s. A resize replaces the cached frame. A zero extent suspends
  presentation until the client has positive area again.
* The retained opaque RGB plane equals each ARGB pixel masked by 0x00ffffff.
  For unchanged dimensions, only the intersection of reported damage with
  the plane changes. Every swap buffer receives the full plane, including on
  exposure, since its previous contents need not be the preceding frame.
* A missing display, invalid size, excess input or failed swap is an error.
  Limit input by the shared event and IME budgets. Keep the desktop test
  separate from headless builds. Run the same real process test on AppKit,
  Win32, X11 and Wayland, plus negative and conversion tests and web gates.

## Installed accessibility and input

The desktop host needs an independent system observer. A window-local event
or a retained tree alone cannot demonstrate the AX or AT-SPI contract.
Install AccessKit on the hidden winit window and forward each window event
before processing it. Share the provider's existing conversion. No separate
render tree, polling loop or browser process participates.

The activation callback reads the latest immutable snapshot, even when
activation follows a change to the visible page. Only the application thread
mutates control state. A typed action wakes that thread through winit. Queue
at most the PAL action budget and coalesce wakes. Poison, overflow and a failed
wake are errors. With n pending requests and m window events, delivery
requires n ≤ MAX_ACCESSIBILITY_ACTIONS and n + m ≤ MAX_WINDOW_EVENTS.
Check both bounds before adding the first action. The empty-to-nonempty
transition owns the wake, and draining restores the empty state. Drop the
adapter before its borrowed native window.

Acceptance requires a client outside the application to locate a named field,
observe its committed value, activate a control and observe a changed tree.
An input method must visibly preedit without changing the committed value,
commit exactly once and support cancellation. Client API checks and actual
screen-reader speech are separate results.

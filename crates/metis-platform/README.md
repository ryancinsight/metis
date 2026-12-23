# metis-platform

Bounded software framebuffers, clipped and rounded rectangles, linear
gradients, box shadows, one-pixel lines, bounded polyline strokes and
antialiased TrueType text, an application-supplied event queue, and ANSI
terminal previews.
On Windows, the
`native` module adapts Moirai's thread-owned Win32 window provider to the
framebuffer without bringing unsafe operating-system code into this crate.
The virtual `PlatformSurface` remains application-supplied and does not create
an operating-system window or provide a GUI isolation boundary.

Enable the `desktop` feature for `AppKit` on macOS and Wayland or X11 on
Linux. The existing Win32 API is always available on Windows. Construct a
`native::WindowConfig` and call `native::run_native_application` for an
interactive loop or `native::NativeSession::open` for a driven window. The
latter presents the initial frame. Call `pump` to process readiness and
between actions, `dispatch` to deliver a batch and `application` to inspect
state. Stop on `NativeFlow::Exit`. A `CloseRequested` batch ends the session.

## Native controls

A `native::controls::Panel` implements `NativeApplication` for an ordered,
scrollable layout of controls. `Panel::new` supplies a single column. Every control has a stable, nonzero ID
other than `u64::MAX`. The panel reserves that ID for the accessibility root.
A callback runs once per button activation or user value change. It can
change other values or enablement before the next event. Such programmatic
changes do not trigger callbacks.

```rust
# #[cfg(not(target_arch = "wasm32"))]
# fn run() -> Result<(), Box<dyn std::error::Error>> {
use metis_platform::native::{NativeDriver, controls::{Control, Panel, Slider, Value}};

let panel = Panel::new(400, 320, "Preferences", [
    Control::switch(1, "Enable adjustments", true),
    Control::slider(2, "Level", Slider::new(0, 100, 5, 60)?),
], |controls, change| {
    if change.id == 1 {
        controls.set_enabled(2, change.value == Value::Checked(true))?;
    }
    Ok(())
})?;
let mut driver = NativeDriver::new(panel)?;
let row = driver.application().controls().bounds(1).expect("switch");
driver.click(row.x + row.width / 2, row.y + row.height / 2)?;
assert_eq!(driver.application().controls().is_enabled(2), Some(false));
# Ok(())
# }
# #[cfg(not(target_arch = "wasm32"))]
# run().expect("native controls");
```

Pass the same panel to `native::run_native_application` for a desktop
window. The `native_controls` example includes a checkbox and button.
Its `--check-window` mode drives a real window and exits. Its `--rgba`
mode writes the initial 448 × 400 frame to stdout, four bytes per pixel.

The slider accepts increasing integer endpoints, a positive step that
divides their difference and an initial value on that grid. Arrows move
one step and Home and End reach the extrema. Space toggles a checkbox or
switch. Space and Enter invoke a button. Tab traverses enabled controls,
Shift+Tab reverses the order and Escape cancels a press or exits. Labels
are single-line text clipped to the available space. The native tree retains
their full names. See the [input and repaint contract](src/native/controls/design.md).

### Forms and layouts

Use `Panel::with_layout` for responsive forms. `Layout::row` wraps cells,
`Layout::column` stacks them and `Layout::grid` sets a maximum column
count. Nested layouts accept controls via `.into()`. Clone a declaration
to create independent panels. Containers need at least one cell and
support 32 levels of nesting.

```rust
# #[cfg(not(target_arch = "wasm32"))]
# fn run() -> Result<(), Box<dyn std::error::Error>> {
use metis_platform::native::controls::{Control, Layout, Panel, Value};

let details = Layout::row([
    Control::text_input(2, "Name", "Ada"),
    Control::dropdown(3, "Theme", ["System", "Light", "Dark"], 0),
]);
let alerts = Control::radio_group(4, "Frequency", ["Daily", "Weekly"], 1);
let pages = Layout::tabs(1, "Preferences", [
    ("Details", details),
    ("Alerts", alerts.into()),
], 0);
let panel = Panel::with_layout(640, 360, "Settings", pages, |controls, change| {
    if change.id == 2 && change.value == Value::Text {
        let has_name = controls.text(2).is_some_and(|s| !s.trim().is_empty());
        controls.set_enabled(4, has_name)?;
    }
    Ok(())
})?;
assert_eq!(panel.controls().bounds(4), None);
assert_eq!(panel.controls().selected_label(4), Some("Weekly"));
# Ok(())
# }
# #[cfg(not(target_arch = "wasm32"))]
# run().expect("native form");
```

- `Control::text_input` edits a single UTF-8 line of up to 4,096 bytes.
  Click or drag, use arrows, Home and End with optional Shift, select all
  with Command+A or Ctrl+A and remove whole graphemes with Backspace or
  Delete. IME previews remain separate until commit. An invalid update
  keeps the last valid preview until commit or cancellation. `text_selection`
  returns a UTF-8 byte range. The embedded font determines glyph coverage.
- A choice list needs at least one nonblank label and a zero-based
  selection. Arrows wrap and Home and End go to the first and last
  choices. A dropdown previews changes until click, Enter or Space.
  Escape cancels a preview or composition. Leaving a dropdown discards
  the preview. Radio buttons and tabs commit on navigation.
- A zero-sized window cancels pending input and pauses painting. Committed
  values survive restoration. Focus loss still applies while suspended.
- `Layout::tabs` keeps every page's values but excludes inactive controls
  from layout, input and the accessibility tree. `Control::tabs` provides
  just the strip. `Value::Selection(index)` identifies a committed choice.
  `set_selected` and `set_text` also work on inactive pages.
- `option_bounds` locates visible choices and `option_id` returns stable
  accessibility IDs. All controls and options across all pages plus the
  root must fit the 4,096-node budget. Traversal uses one stop per group.

Run `native_form` interactively, pass `--check-window` for a live session
check, or `--rgba` for the initial 640 × 576 straight RGBA frame.

## Choose a native host

For an application that needs native components only, depend on
`metis-platform` with `default-features = false` and `features = ["desktop"]`.
The default `webview2` feature exposes the Windows embedded page API.
When upgrading from 0.5 with defaults disabled, add `"webview2"` to the
feature list if you import `native::WebViewSurface` or its related types.
Native windows always use the framebuffer directly.
Only a `WebView2` session needs the Microsoft runtime.

`AppKit` and Linux support one main-thread window session per process.
The requested initial size is logical. Use the physical client sizes in
`Resized`, and apply `DpiChanged` to layout. The [desktop adapter](src/native/desktop/design.md)
exports the current tree through macOS Accessibility or Linux AT-SPI.
Win32 uses Moirai's UI Automation provider. All three accept supported actions
on the window thread. Query the live OS interface to check system integration.
The offscreen driver exposes only the application tree. See the
[installed checks](../../scripts/native_input/design.md#installed-desktop-checks).
Tray, menu, placement and global shortcut APIs remain Windows-specific.

On native Rust targets, pass any `native::NativeApplication` to
`native::NativeDriver::new`. Use `dispatch` for a window event batch,
`click` for a primary press and release, or `type_text` for Unicode text.
Inspect `application()`, `accessibility_tree()` and `frame()` between steps.
The [driver contract](src/native/driver/design.md) describes retained pixels,
terminal events and clock ownership. An offscreen run exercises the
application's own code, including any real I/O it performs.

```rust
use metis_platform::rasterizer::CornerRadius;

let mut pixels = metis_platform::Framebuffer::new(32, 16)?;
let square = metis_platform::Rect::new(0, 0, 8, 8);
metis_platform::fill_rect(&mut pixels, square, CornerRadius::SQUARE, metis_platform::palette::BLUE);
assert_eq!(pixels.get_pixel(2, 2), metis_platform::palette::BLUE);

// The same entry point rounds its corners when given a radius. The radius is
// clamped to half the shorter side, the corner arcs are antialiased by
// coverage, and the straight edges stay exact.
let card = metis_platform::Rect::new(12, 2, 18, 12);
metis_platform::fill_rect(
    &mut pixels,
    card,
    CornerRadius::clamped(5, card),
    metis_platform::Color::WHITE,
);
assert_eq!(pixels.get_pixel(21, 8), metis_platform::Color::WHITE);
// The extreme corner falls outside the arc.
assert_eq!(pixels.get_pixel(12, 2), metis_platform::Color::TRANSPARENT);
# Ok::<(), metis_core::error::MetisError>(())
```

Line segments use the same clipped framebuffer and source-over contract. The
off-screen endpoints are clipped before traversal, so the work is bounded by
the visible surface rather than by the distance outside it.

Polyline strokes add a validated pixel width, endpoint cap and vertex join while
keeping one painter-order and source-over contract. Each visible pixel is
classified once, so overlapping translucent segments do not compound opacity.
The command retains at most 4,096 vertices and scans only the framebuffer
intersection of the path and its bounded miter envelope.

```rust
let mut pixels = metis_platform::Framebuffer::new(32, 16)?;
let width = metis_platform::StrokeWidth::new(3)?;
metis_platform::draw_polyline(
    &mut pixels,
    &[(4, 4), (12, 4), (12, 12)],
    width,
    metis_platform::LineCap::Round,
    metis_platform::LineJoin::Bevel,
    metis_platform::palette::BLUE,
);
assert_eq!(pixels.get_pixel(4, 4), metis_platform::palette::BLUE);
# Ok::<(), metis_core::error::MetisError>(())
```

```rust
let mut pixels = metis_platform::Framebuffer::new(8, 8)?;
metis_platform::draw_line(
    &mut pixels,
    (-4, -4),
    (12, 12),
    metis_platform::palette::RED,
);
assert_eq!(pixels.get_pixel(4, 4), metis_platform::palette::RED);
# Ok::<(), metis_core::error::MetisError>(())
```

Framebuffer allocation is limited to 16,777,216 pixels (64 MiB); the virtual
surface queue holds at most 1,024 events. Pixel storage uses straight alpha;
source-over composition includes destination opacity. Text uses the embedded
Atkinson Hyperlegible Regular and Bold faces ([OFL 1.1](fonts/OFL.txt)).
The matching [M PLUS 1p weight](fonts/mplus/README.md) covers 5,497 more
code points, including the characters in 東京 and 大阪. Unmapped characters
still draw the missing-glyph box. Glyphs advance by the chosen face's
`hmtx` widths without shaping or kerning. Simple Atkinson outlines use
signed area. Composites and M PLUS use nonzero winding with exact horizontal
coverage at 64 midpoint rows per pixel. Rasterized coverage is memoized per rendering thread, keyed on
face, glyph, scale and the exact device pen and baseline, so a repaint that
redraws a glyph where it was reproduces it bit for bit without rasterizing
again; two generations of at most 2 MiB each bound the memo.

`DisplayScale` is the validated native device-pixel ratio used by the layout
and rasterizer seams. It stores thousandths so 120 DPI and 144 DPI map to
`1.250x` and `1.500x` without floating-point coordinate drift. Use
`draw_text_scaled` for a direct text command; `metis-ui-lang::LayoutViewport`
uses the same scale for geometry, text and hit testing. A host reports its
current value through a `WindowEvent::DpiChanged` adapter.

The Windows adapter is a native pixel, event and `WebView2` boundary, not a
general application permission broker. Use
`metis_platform::native::NativeSurface` with a validated
`metis_platform::native::WindowConfig` for a real framebuffer HWND, or use
`WebViewSurface` with a validated `WebViewConfig` for a local file or mapped HTTPS
entry. Both surfaces keep their callbacks and operating-system handles on the
creating thread; `WebView` navigation and messages remain bounded and
allowlisted. The `WebView2` provider denies every `PermissionRequested` callback
synchronously and reports the typed `WebViewEvent::PermissionDenied` with its
`WebViewPermission`; it never grants a page capability implicitly. Multiple
`NativeSurface` values can coexist on their creating thread; call `reopen` only
after `close` to reuse a surface's validated configuration. Native process and
file policy, application editing policy and accessibility remain host-level
workflows. Native applications that receive a host-authorized
`VerifiedHostCapability<{CapabilityScope::READ_FILE.0}>` can use
`ScopedFileProvider` for bounded reads below one trusted directory. Each read
uses Moirai's handle-anchored opener, rejects traversal and links, and is
limited to `MAX_SCOPED_FILE_BYTES`; the browser file provider remains the
format-neutral alternative. This provider does not parse DICOM or grant a
frontend unrestricted filesystem access.

Native sidecars use `ScopedProcessProvider` with a host-selected executable,
an argument-value allowlist, an explicit direct-child or process-tree policy
and a `RUN_PROCESS` capability witness. The provider starts the child with an
empty environment and direct operating-system arguments; shell strings and
browser-selected executable paths are not accepted. Moirai bounds the
process lifecycle and owns the optional stderr pipe. Metis drains stderr and
returns only its byte count, while stdout is capped at
`MAX_SCOPED_PROCESS_OUTPUT_BYTES`. A deadline requests finite termination and
reports cleanup failure instead of treating an unconfirmed exit as success.

Native network sidecars use `ScopedHttpProvider` with a host-owned HTTP(S) origin
allowlist and a NETWORK capability witness. Requests validate URL, method,
headers and body before reaching Moirai; hop-by-hop headers are rejected,
redirects are disabled, and response bytes remain bounded. Debug
representations redact URL, header values and payload bytes. The provider is
native-only and does not parse DICOM or expose a browser-controlled network
object.

`ScopedOpener` hands a URL to the user's default handler, as Tauri's opener
plugin does, behind an `OPEN_EXTERNAL` capability witness. The host fixes the
launcher (`OpenLauncher::platform_default()` finds `xdg-open`, `open` or the
Windows URL protocol handler at its standard path, never on `PATH`) and an
http(s) origin allowlist. The URL must be printable RFC 3986 ASCII with
complete percent escapes and no credentials, and reaches the launcher as one
argument. The launcher sees only a short list of desktop-session variables.
It is detached rather than contained, because the browser it starts must
outlive the request.

`WindowStateFile` saves a `WindowState` to one host-chosen absolute path and
loads it on the next launch; a missing file means no saved state. A save
writes a fresh sibling file and renames it over the old one, so an
interrupted save leaves the previous state intact. On Windows,
`native::placement_from_state` feeds `WindowConfig::with_placement`, which
restores the rectangle and maximized state before the window first appears,
and `NativeSurface::placement` or `WebViewSurface::placement` reads the
state to save when the window reports `CloseRequested`.

`native::GlobalShortcuts` registers `metis_core::input::Accelerator` values
as system-wide hotkeys on a native surface, like Tauri's global-shortcut
plugin: they fire while other applications have focus. A chord needs a
modifier, holding it reports one press, and a chord another application owns
is refused with the native error. The surface queues presses apart from
window events; `take_commands` turns them into the bound commands after each
event wait. Closing the surface releases every registration.

`native::TrayHost` shows a notification-area icon and notifications, like
Tauri's tray and notification plugins. The application draws a 16 or 32 pixel
icon into a `Framebuffer` with the Metis rasterizer and converts it with
`native::tray_image`. Notifications are shell balloons, which Windows 10 and
later present as toasts. Clicks, keyboard selection, notification clicks and
context requests arrive as `TrayEvent` values from `take_tray_events`; a
context request carries the screen position at which `show_popup_menu` opens
a native menu and returns the chosen item's index. Closing the surface
removes the icon.

`native::MenuBarHost` attaches a native menu bar of titled `PopupMenu`s, the
menus `muda` gives Tauri and Dioxus, and reports each chosen item as a
`MenuCommand` of menu and item indexes. `native::menu_label` right-aligns an
item's shortcut from the same `Accelerator` the application's `ShortcutMap`
binds, so the menu shows the key that actually runs the command.

`claim_or_forward` keeps one running instance per application, like Tauri's
single-instance plugin. The first launch becomes the `PrimaryInstance`; a later
launch forwards its arguments (at most `MAX_FORWARDED_ARGUMENTS`, UTF-8 without
NUL) and should exit. The primary polls `try_receive` from its event loop and
can pass each list to `metis_core::deep_link::DeepLink::from_arguments`. Moirai
holds the claim: an advisory lock and a socket in an owner-only directory on
Unix, or a session-scoped, local-only named pipe on Windows, released by the
operating system when the primary exits.

`Autostart` registers a per-user login item, like Tauri's autostart plugin:
an XDG autostart desktop entry on freedesktop systems, a launch agent in
`~/Library/LaunchAgents` on macOS, or a value in the user's `Run` key on
Windows. The program path must be absolute and the command is quoted by
`metis_core::command_line` for the parser that reads it. `is_enabled` reports
whether that exact command is registered, so a stale entry from another build
reads as disabled. Entry files are replaced with the same write-and-rename
save that `WindowStateFile` uses.

Applications that use the native pixel surface can share the bounded host loop
through `metis_platform::native::NativeApplication` and
`run_native_application`. The application owns its state and frame, applies
each complete `WindowEvent` batch and reports whether to repaint; the host owns
only finite waiting, initial presentation and terminal-window cleanup. The
contract is format-neutral: RITK keeps DICOM decoding and medical display
semantics in its own repository and can supply validated viewer frames to this
seam without adding a parser or a GUI dependency to Metis.

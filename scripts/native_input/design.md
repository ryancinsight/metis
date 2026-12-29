# Native input verification boundary

Status: Accepted

Date: 2026-10-13

Change class: [patch]

## Contract and ownership

The command `python_native_input_capture.py` retains its arguments and manifest
schema. The entry script calls the canonical CLI. The CLI owns parsing, the
workflow owns process/capture sequencing, frames owns readiness observations,
and Windows leaf modules own ABI records, keyboard delivery, geometry, focus,
pointer visibility/delivery and queue flushing. No leaf imports the CLI or
workflow. Every previous internal importer moves to its owning leaf; the old
entry module exposes no compatibility helpers.

The evidence domain computes manifest values from observed workflow inputs;
it owns the original Win32 labels, encoded lengths/hash and IME boundary
statement. The workflow supplies observations and retains process sequencing.

Windows has an LLP64 data model: LONG and DWORD stay 32 bits, WORD stays 16 bits,
and ULONG_PTR has the process pointer width. Host C `long` is not the Windows
LONG contract on macOS. ABI records use exact signed/unsigned ctypes widths,
natural member alignment and the real INPUT union arms; no manually sized
padding substitutes for HARDWAREINPUT. POINT and RECT share that same leaf
with capture/display consumers. Win32 BOOL signatures use signed 32-bit values;
SendMessageTimeoutW returns signed pointer-sized LRESULT.

For a field of size `s` and alignment `a`, its offset is the preceding occupied
extent rounded up to a multiple of `a`. The aggregate alignment is its largest
member alignment, and its final size rounds the occupied extent to that
alignment. This yields INPUT size 40 on Win64 and 28 on Win32, MOUSEINPUT size
32/24 and KEYBDINPUT size 24/16. POINT is 8 bytes, RECT is 16 bytes and
HARDWAREINPUT is 8 bytes on both widths. These ABI definitions do not claim
installed 32-bit application execution; the current native capture target is
Windows x64.

The absolute move record uses MOVE (0x0001), VIRTUALDESK (0x4000) and ABSOLUTE
(0x8000), whose bitwise union is 0xC001. Press/release records carry no movement.
Unicode input retains UTF-16 unit order; control-enter releases its modifier
even if enter delivery fails. Capture requires actual foreground activation
and rejects a pointer/screen claim when another window owns its sampled point.
Settle budgets, input bounds, manifest values and capture sequencing remain
unchanged through the module split.

## Numerical demo comparison

The Windows comparison opts into visible 800 by 600 client captures on
the dedicated runner. Check the foreground owner before each WebView2 Tab
so the renderer can keep child focus. Reject obscured or unchanged frames.
UI Automation reads back the new weight, concentration and dose, then
invokes Submit. The native rate belongs to a text child of the unnamed
results card. AccessKit reads a static label's name from its value. The
native projection supplies the displayed text there when the semantic node
has no explicit value. Editors keep their own values. WebView2 reports
its result through the page status bar.
The [comparison](../native_capture/windows/verify_numbers.ps1) checks
the rates against 75 × 0.5 × 60 / 1000 = 2.25 and 2.25 / 2.5 = 0.9.
The ordinary capture command continues to use PrintWindow by default.

## Verification and failures

Tests compare record sizes, all field offsets, alignment, signed coordinate
boundaries and serialized bytes with the Windows declarations. The flag test
uses the literal documented value rather than deriving its oracle from the
implementation constant. Existing Unicode, parser, focus-selection, geometry,
click/wheel and settle assertions remain active. The full script suite must
pass without platform skips added to hide ABI drift. Native Windows input
delivery remains a separate installed-host verification; portable ctypes tests
cannot establish it.

Compiler symbol tables verify that imported module owners and called helpers
remain global through extraction; assigning those same names locally would
cause Python to read uninitialized local bindings before the native operation.
Evidence tests cover every combination of text, shortcut and click plus
observed scroll values. They invoke real formatting and encoding operations;
they do not substitute native delivery or claim installed Windows execution.

## Native capture domain completion

`python_native_capture.py` is also an executable entrypoint only. Its canonical
`native_capture` package owns the bounded frame/window model, PNG decoding and
PNG/BMP encoding, Windows bitmap/process ABI, window lifecycle and observation,
GDI pixel acquisition, native Python presentation, process capture workflow and
CLI. Windows and image leaves depend on the model; workflows depend on those
leaves; only the CLI composes workflows. Capture consumers import each owning
domain directly. Shared RECT remains in the Windows input ABI leaf, with no
dependency on input workflows or compatibility re-export.

The extracted CLI must launch `scripts/python_native_capture.py` for its
isolated wheel child. Using the CLI leaf's own path would change module lookup
and break the hidden `--site` role. Its derived entrypoint names the original
script; all command arguments, dimensions, budgets, decorators, runtime calls,
process cleanup and image/manifest bytes retain the previous contracts.
The process-window convenience forwarder is removed; presentation calls the
canonical discovery operation with its singleton process set.
Verification compares the parser AST and moved definitions after name
normalization, exercises existing codec/CLI tests and runs the full script
suite. Each implementation leaf stays below 500 lines; the executable entry
contains no exported legacy helper surface.

Sources: [Windows data types](https://learn.microsoft.com/en-us/windows/win32/winprog/windows-data-types),
[INPUT](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-input),
[MOUSEINPUT](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-mouseinput),
[KEYBDINPUT](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-keybdinput),
[HARDWAREINPUT](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-hardwareinput),
[POINT](https://learn.microsoft.com/en-us/windows/win32/api/windef/ns-windef-point),
[RECT](https://learn.microsoft.com/en-us/windows/win32/api/windef/ns-windef-rect),
[aggregate alignment](https://learn.microsoft.com/en-us/cpp/build/x64-software-conventions),
[message signature](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendmessagetimeoutw).

## Installed desktop checks

Build the browser-free examples with the pinned workspace toolchain.

```sh
cargo build --locked -p metis-platform --no-default-features --features desktop --example native_form --example native_ime
swift scripts/native_input/macos.swift "$PWD/target/debug/examples/native_form"
cargo build --locked -p metis-app --no-default-features
swift scripts/native_input/macos.swift --demo "$PWD/target/debug/metis-app"
swift scripts/native_input/macos_ime.swift "$PWD/target/debug/examples/native_ime"
swift scripts/native_input/voiceover.swift "$PWD/target/debug/examples/native_form" --ax-only
```

Run the Swift probes only with existing AX and event access, a U.S. layout
and an available desktop. The client locates its own child by PID, edits
the visible field, changes a radio and dropdown, resets and changes pages.
Option-E starts marked text and E commits U+00E9. The test supplies no
composition events. It requires changed preview pixels, the original value
until commit, one callback and the exact UTF-8 insertion point. A full
cancellation journey must restore the previous committed frame and caret.
The current Mac run covers dead-key preedit and commit only. It leaves
VoiceOver and enabled input sources unchanged.

A manual dispatch of [Metis verification](../../.github/workflows/ci.yml)
runs the [desktop matrix](../../.github/workflows/native-transport.yml).
Use private display sessions for X11 and Wayland. Check the live AT-SPI
frame and editable role, radio state after activation, and both page
transitions. The XIM test sends A, Return, A, Escape through IBus and
checks U+3042. Run screen readers on disposable desktops only. The reader
client checks fresh speech output for each focused control and uses Space
to disable delivery options. Tab must then reach Restore defaults. Only
known fixture labels and counts leave the reader's private diagnostics.
Queued speech does not establish speaker output or user acceptance.

On Windows both forms receive the same UI Automation edit and calculation
inputs. Check the committed identifier and the two rates independently of
display precision. Direct Win32 Unicode delivery tests CJK, a combining
sequence, a joined emoji and mixed Hebrew and Latin. The inventory selects
the installed Japanese or Simplified Chinese IME when available. A
`unicode_only` record leaves installed composition unverified. The standalone
IME command defaults to Japanese and fails when that journey cannot run.

### Historical baseline before the PAL 0.14 update

The [desktop matrix](https://github.com/ryancinsight/metis/actions/runs/49102271842)
runs the implementation at `c268da1b` with [Moirai PAL](https://github.com/ryancinsight/Moirai/commit/aa96063424b290725d18c72be31843052162bcce).
The OS input and reader checks use these separate witnesses.

- [Hosted AppKit](https://github.com/ryancinsight/metis/actions/runs/49102271842/job/151042896583)
  runs the control and window tests. On the unlocked Mac the external AX
  probe at `a8e2e0a3` edits `Québec 東京`, selects the radio and Europe,
  resets the form and changes pages. The U.S. dead-key probe observes a
  visible preview and `Testeré` with the caret at byte 8. The application,
  provider and Swift probes are unchanged at `c268da1b`. A locked screen
  prevented a repeat. VoiceOver and a Japanese input source remain untested.
- [Windows](https://github.com/ryancinsight/metis/actions/runs/49102271842/job/151042896573)
  records exact values and changed pixels for all four direct Unicode
  fixtures. The runner reports only en-US. Leave CJK preedit, commit and
  cancellation open on Windows.
- [Linux](https://github.com/ryancinsight/metis/actions/runs/49102271842/job/151042896605)
  passes AT-SPI on X11 and Wayland. X11 with IBus KKC shows Japanese
  preedit, one commit, another preedit and cancellation. The Wayland
  input-method path needs a separate compositor-driven test.
- NVDA on Windows and Orca on X11 each queue Workspace, Notifications,
  Enable notifications and Restore defaults. The OS confirms focus at
  each step. Space disables the Delivery group before the final Tab.
  The reader probe correlates events with speech from the preceding key
  and uses a private, line-buffered terminal for Orca diagnostics.
- The Windows native and [WebView2](https://github.com/ryancinsight/metis/actions/runs/49102271842/job/151042896633)
  fixtures use 800 × 600 clients at 96 DPI. UI Automation changes `demo`
  to `A11Y-V03` and submits. Both report 0.72 mg/hour (60 × 0.2 × 60 ÷ 1,000)
  and 0.36 mL/hour (0.72 ÷ 2). Native exposes 20 named or identified
  nodes before the edit. WebView2 exposes 29, including editable numeric
  fields and a theme selector. A node count measures neither speed nor
  accessibility quality.

## Theme selector and AX actions

On `420c7524` the driver could select a theme while an external AX press
left the selector closed. The projection now advertises both expansion
and the default action. The AX demo test edits all three fields, increments
weight and selects all four themes before checking the static rate label.
The WebView2 and native UI Automation tests both verify 75 kg, 2.5 mg/mL
and 0.5 mcg/kg/min, hence 2.25 mg/hr and 0.900 mL/hr.

## Current hosted qualification

The [matrix](../../.github/workflows/native-transport.yml) exercises the
[shared provider](https://github.com/ryancinsight/Moirai/commit/f46518de8689df7a9c60c6c9567d132d288c5020)
on disposable runners. Use AppKit AX to drive the preferences example
and the active keyboard source for the IME test. A runner may select the
Japanese source only on its own temporary desktop. An inventory or
permission failure fails the requested probe. The default local checks
never select another keyboard or start a reader.
The disposable Mac registers the Romaji input method and selects Japanese.
The key window confirms its own input source before the first key. Verify
the active source and foreground window before each key.
The [VoiceOver probe](voiceover.swift) compares the AX focused label with
a freshly copied [last phrase](https://support.apple.com/guide/voiceover/repeat-copy-or-save-the-last-spoken-phrase-vo2725/mac).
[The reader can lag behind AX focus](https://github.com/ryancinsight/metis/actions/runs/51403848083/job/158829993993).
Wait for the reader and the matching phrase without repeating the key.
Prefer “Workspace name” to “Workspace” and “Enable notifications” to
“Notifications” when identifying a phrase. The [next run](https://github.com/ryancinsight/metis/actions/runs/51406093818/job/158837804850)
confirmed all four automatic announcements. Only the expected labels enter the log. Local Swift probes never enable a
reader or change input sources.

Windows verifies the language of the target thread and queries its
[default IME window](https://learn.microsoft.com/en-us/windows/win32/api/imm/nf-imm-immgetdefaultimewnd)
before physical typing. Use the target layout to generate physical key
scan codes. Prefer a loaded IME over a plain keyboard with the
same language ID. Establish focus once. Injecting Alt between preview and
commit can interrupt the active composition. Check foreground ownership
before each delivery and reject the first inconsistent phase. The manifest
records the exact committed string and compares preedit and cancellation
frames with the preceding capture.

The native IME example requires changed preview pixels with unchanged text,
one exact commit with the UTF-8 caret at the end, then cancellation back
to that frame. X11 runs IBus KKC. A nested Sway seat drives Fcitx Pinyin
and a separate Orca traversal. Clear DISPLAY for the Wayland client and
verify its PID and shell through Sway. Require new reader speech after each
key and confirm focus with AT-SPI or UI Automation. Never publish raw speech
logs. Queued speech does not establish audible output.

### Probe observations

[Run 51409926097](https://github.com/ryancinsight/metis/actions/runs/51409926097)
tested Métis `699ccb1e` with Moirai `f46518de`. See the later
[native launch comparison](#windows-native-process-environment) for the Windows fix.

| Desktop | Input method | Reader and focus |
| --- | --- | --- |
| [macOS](https://github.com/ryancinsight/metis/actions/runs/51409926097/job/158851149214) | U.S. dead-key é and Japanese あ. The Japanese test observes both previews, one commit and cancellation. | VoiceOver automatically announces all four control labels. AppKit AX confirms focus and checkbox state. |
| [X11 and Wayland](https://github.com/ryancinsight/metis/actions/runs/51409926097/job/158851149184) | IBus KKC あ on X11 and Fcitx Pinyin 你 on Wayland both pass preview, commit and cancellation. | Orca queues all four labels on each display. AT-SPI confirms focus and activation. |
| [Windows Server 2025](https://github.com/ryancinsight/metis/actions/runs/51409926097/job/158851149365) | Four Unicode edits pass. The reference returned Latin keys and the Métis probe timed out with WinError 1460. The job restored the compatibility preference. | NVDA queues all four labels. UI Automation confirms focus and activation. |
| [Windows 11 Arm](https://github.com/ryancinsight/metis/actions/runs/51409926097/job/158851149212) | The app built and Basic Typing installed. A foreign CoreWindow covered the title bar. The driver rejected the click before sending text. | Reader checks run on Server 2025. |

The [native](https://github.com/ryancinsight/metis/actions/runs/51409926097/job/158851149365) and [WebView2](https://github.com/ryancinsight/metis/actions/runs/51409926097/job/158851148880)
artifacts both record the three numerical edits and the two expected
rates above. The [Mac AX test](macos.swift) also steps weight and selects
each of the four themes. Reader verification uses the separate preferences
form and checks Workspace, Notifications, Enable notifications and Restore
defaults in sequence.

The [Windows build](https://github.com/ryancinsight/metis/actions/runs/51409926097/job/158851149175)
passed all 30 verification stages including distribution. The separate
[Ubuntu build](https://github.com/ryancinsight/metis/actions/runs/51409926097/job/158851150146)
matched the macOS WebView2 bytes. Chromium, Firefox and WebKit passed
[cross-engine geometry](https://github.com/ryancinsight/metis/actions/runs/51409926097/job/158858670833).
The [aggregate gate](https://github.com/ryancinsight/metis/actions/runs/51409926097/job/158868928777)
remains red on native desktop input. A packaged executable or a green
reader check cannot certify installed Japanese composition.

#### AppKit and Linux readiness

At [4e0dbdb4](https://github.com/ryancinsight/metis/actions/runs/51285892483/job/158424652381)
keyboard navigation worked while AX reported no focused control. Reconcile
focus with the AppKit key window after dispatch. The independent AX-only
traversal failed before this correction and passed six launches afterward.
On disposable Macs, suppress the [training splash](https://github.com/guidepup/setup/blob/1f6a23344970f2d929bd651afda1d2913c9ca703/src/commands/setup/macOS/disableSplashScreenSystemDefaults.ts)
and restore its preference on exit. Wait for the reader agent after the
enabled notification. Keep automatic announcements distinct from requested
[keyboard focus descriptions](https://support.apple.com/guide/voiceover/cpvokys03/mac).

[Source selection](https://github.com/ryancinsight/metis/actions/runs/51299047469/job/158469117272)
could succeed while the first letter committed as Latin. Before launching
the fixture, require a separate active NSTextView to show marked Hiragana.
Check the actual view's NSTextInputContext before typing. The first key
must produce a preview. Delete cancels one marked syllable. Escape can
dismiss a candidate list while leaving the syllable marked. AppKit and
Foundation are [macOS-only development dependencies](../tests/test_verify.py).

On [Wayland](https://github.com/ryancinsight/metis/actions/runs/51296862459/job/158461697082)
the controller can start before engine discovery completes. Confirm
Pinyin selection on the focused seat. Send each physical key once. Reap
Fcitx before removing its [profile](https://github.com/ryancinsight/metis/actions/runs/51299047469/job/158469116829)
and stop Orca before closing its terminal.

#### Windows input qualification

The [first client run](https://github.com/ryancinsight/metis/actions/runs/51402435907/job/158825034108)
installed Basic Typing but lost foreground before direct input. Use the
shared bounded queue attachment before input. Check both the foreground
window and the recipient of keyboard focus against the form handle.
After composition starts, fail if the window loses foreground. Reacquiring
focus with Alt can change the composition being measured.

On [Windows 11 Arm](https://github.com/ryancinsight/metis/actions/runs/51406093818/job/158837804208)
the thread owned focus but the desktop denied foreground. This distinction
also appears in the [runner investigation](https://github.com/actions/runner-images/issues/14049).
Only on a disposable desktop, before typing, try one title bar click when
the form has thread focus alone. Require a visible target and an exact
[HTCAPTION](https://learn.microsoft.com/en-us/windows/win32/inputdev/wm-nchittest)
hit in physical screen coordinates. Reject obscured windows, out-of-range
coordinates and non-caption hits. Check both owners again before delivery.
Never interact with another window to clear an obstruction.

On the standalone application thread, use the [bounded owner-thread pump](https://github.com/ryancinsight/Moirai/blob/f46518de8689df7a9c60c6c9567d132d288c5020/docs/adr/0049-win32-window-provider.md)
so hidden input windows receive messages. Caller-stepped sessions keep the
HWND filter for outer-loop ownership. The [two-window test](https://github.com/ryancinsight/Moirai/actions/runs/51302783123/job/158481788576)
confirms dispatch, event isolation and preservation of the quit code.

On disposable Server 2025 build 26100, [typing.ps1](windows/typing.ps1)
reads two UDF extents from Microsoft's [Features on Demand media](https://learn.microsoft.com/en-us/windows-server/get-started/server-core-app-compatibility-feature-on-demand#install-the-app-compatibility-feature-on-demand)
for [Windows Server 2025](https://go.microsoft.com/fwlink/?linkid=2273506).
Each block is 2048 bytes. The Japanese server language pack starts at block
2462394 and occupies 57264757 bytes. Basic Typing starts at block 354757
and occupies 60590466 bytes. Require the pinned SHA-256 and exact length
before installing each CAB. Métis redistributes neither package.
[Windows 11 Arm](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)
requests [Basic Typing](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/features-on-demand-language-fod)
directly. The earlier full language installation timed out before typing.

Both server packages installed without requesting a restart. The input
service ran and its monitor shared the form's session. The registered
[Japanese processor](https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfinputprocessorprofilemgr-activateprofile)
activated, ImmIsIME returned true, and both edits reported an open context
with conversion mode 25. Both still committed `konnichiha`. The native
edit changed from 4 to 14 UTF-8 bytes before Return at the first preview.
The [system text box](windows/reference.ps1) provides an independent
comparison and cannot qualify the application.

Microsoft's [offline setup procedure](https://learn.microsoft.com/en-us/troubleshoot/windows-client/shell-experience/troubleshoot-ime-common-issues#how-to-install-a-language-pack-that-includes-basic-typing-in-a-non-internet-environment)
includes a new sign-in. Signing out terminates the hosted job.
Repeat the [standalone capture](../../docs/manual/native.md#exercise-the-installed-windows-ime)
on an already configured, signed-in Japanese desktop. Require unchanged
committed text during both previews, exactly `demoこんにちは` after
Return, and the same value and pixels after Escape.

For the comparison run, request the [previous Microsoft Japanese IME](https://support.microsoft.com/en-us/windows/hardware/input-devices/revert-to-a-previous-version-of-an-input-method-editor-ime)
on the disposable Server desktop. The [current-user preference](https://registry.tomoroh.net/archives/11547)
is set before profile activation, then restored even on failure. Windows
11 uses the default input method. Keep the native assertion identical for
both engines. A mode preference, process or successful API call alone
cannot establish composition.

On the [Server comparison](https://github.com/ryancinsight/metis/actions/runs/51402435907/job/158825034276),
the reference loaded imjptip.dll, imjpapi.dll and imjppred.dll. Both
controls still accepted ten Latin letters. The job restored the profile
preference. Keep this observation separate from the Windows 11 foreground
failure and from validation on a signed-in desktop.

#### Replay of package 699ccb1e on hosted Windows

The [qualification workflow](../../.github/workflows/windows-ime.yml) restores
the unpacked [verification kit](windows/package/README.txt) from the original
[Actions distribution](https://github.com/ryancinsight/metis/actions/runs/51409926097)
and the exact source files in its receipt. Require all 34 file digests to
match before running the packaged entry point. A different build or expired
artifact cannot stand in for this package. The workflow has read access
to repository content and Actions artifacts and runs on this verification
branch only on changes to the Windows probe or workflow.

Test Server 2022, Server 2025 and Windows 11 Arm separately. The x64
application remains the same. Resolve the [Server 2022 media](https://go.microsoft.com/fwlink/?linkid=2195333)
as UDF, with 2048-byte blocks. The two original, signed cabinets begin at
blocks 2161259 and 251751. Cross-check the full UDF file lengths and hashes
against direct range reads before using the pins in typing.ps1.

The runner must already have an interactive user session. Installing
typing resources in that session does not prove the state after a fresh
sign-in. Use separate processes and restore the language list and input
override between them. Test both orders on Server 2025. Both controls
must pass. A reference failure makes the form trace diagnostic only. Do not record the surrounding desktop or take action on other windows.

On the [first replay](https://github.com/ryancinsight/metis/actions/runs/52426369445)
both Server images returned an empty string in the system edit and
`demokonnichiha` in the application at the first preview. Both passed
all four direct Unicode cases. The client could not confirm edit focus
and timed out during profile inventory. To distinguish an idle message
pump from IME handling, observe message counts in the system edit under
a continuous WinForms loop. Request U.S. input before starting the kit
and check the actual initial and active layouts in its trace.

The [continuous loop on Server 2025](https://github.com/ryancinsight/metis/actions/runs/52427774969/job/162179438714)
observed 11 processed keys, 11 preview messages, one result and five
characters. They did not equal こんにちは. The application started with
Japanese active despite the parent process requesting English.

Capture version 2 retains the original distribution and its file digests.
It separates [the two n keys for ん from the initial n of に](https://github.com/microsoft/vscode/issues/110443).
The [comparison](https://github.com/ryancinsight/metis/actions/runs/52429052155/job/162183677311)
confirmed the shorter input commits こんいちは. The second control
received Latin letters with no IME messages. A synchronous mode query
also [timed out on Server 2022](https://github.com/ryancinsight/metis/actions/runs/52429052155/job/162183676900)
during composition. Keep the live reference transaction free of such
queries. Require ordinal equality with こんにちは. Select Japanese on the
focused native thread after English and avoid repeating mode commands
when Hiragana is active. Retain all version 1 assertions.

| [Capture v2](https://github.com/ryancinsight/metis/actions/runs/52430660681) on `4fcd0713` | System edit | Original executable |
| --- | --- | --- |
| [Server 2022](https://github.com/ryancinsight/metis/actions/runs/52430660681/job/162189013387) | こんにちは | Literal preview failure |
| [Server 2025, edit first](https://github.com/ryancinsight/metis/actions/runs/52430660681/job/162189013336) | こんにちは | Literal preview failure |
| [Server 2025, app first](https://github.com/ryancinsight/metis/actions/runs/52430660681/job/162189012973) | こんにちは | Literal preview failure |
| [Windows 11 Arm](https://github.com/ryancinsight/metis/actions/runs/52430660681/job/162189013255) | No foreground, zero keys delivered | Keyboard profile inventory timed out before launch |

Each Server edit processed all 12 keys including Return, with one start,
one result and one end. Each native preview changed the committed value
from `demo` (4 UTF-8 bytes) to `demokonnnichiha` (15 bytes). The open
context and conversion mode 25 could not establish composition. Commit
and cancellation were unreachable. All 12 direct Unicode cases passed
across these three jobs. Independent downloads verified each archive
digest, exact UI Automation values and all 24 direct input frame digests.

The source build artifact expires on 2026-12-30 UTC. The local v2 ZIP
has SHA-256 `8b3df298d8808b546dab836d2e24939745c4fe7aefc57bea3b19c699111f4b01`.
The original and v2 kits contain byte-identical application files.
The executable has SHA-256 `b3f1fc4d4ff933838e98b328d8a5cc71918cecf9489b444fa5684ea1f7f721a0`.

#### Windows activation comparison

[Browser-free base and candidate](https://github.com/ryancinsight/metis/actions/runs/52431779339)
both received literal input on Server 2025. A single-threaded COM apartment
on the native UI thread did not resolve the failure. Both reference edits passed.

The [activation trials](https://github.com/ryancinsight/metis/actions/runs/52434335366/job/162201480724)
used the original executable with the Japanese layout and a switch from English.

| Command | Open contexts | Marked previews |
| --- | --- | --- |
| IMC_SETOPENSTATUS | 2 of 2 | 0 of 2, literal keys |
| VK_KANJI | 2 of 2 | 0 of 2, literal keys |
| Ctrl + Caps Lock | 0 of 2 | No input sent |
| Alt + grave | 0 of 2 | No input sent |

The [diagnostic driver](https://github.com/ryancinsight/metis/blob/0db8e2721042b9f2011642b566194d6da5f6623c/scripts/native_input/windows/activation.py)
delivered text only to the focused form with an open input context.
The independent EDIT control again committed こんにちは. These tests did
not observe composition messages. The next comparison records their counts.

#### Windows native process environment

Compare the browser-free executable from `78080707` and the candidate on
the same disposable Windows desktop. Restore the profile between checks.
Require the independent EDIT control to commit こんにちは. The original
must reproduce the eleven committed Latin keys before Return. Accept
the candidate only after both previews, the exact single commit, identical
cancellation frame and value, and all four direct Unicode checks.

The [first comparison](https://github.com/ryancinsight/metis/actions/runs/52439053741)
recorded the correct commit and then the identical second preview after
Escape. The [Japanese IME prediction behavior](https://learn.microsoft.com/ja-jp/answers/questions/3285352/microsoft-ime-windows10)
allows one Escape to close predictions while keeping composition active.
In the reference EDIT compare start and end counts after the first Escape.
In the application require the *entire* second preview image and committed
value to be unchanged before sending a second Escape. Retain the first
observation, check keyboard ownership again and never send a third Escape.
Require the original committed frame and value at the end in both cases.
The browser-free kit and the repository command use this same driver.
The legacy v2 workflow checks out `78080707` for its scripts and receipt.

The [eight-profile experiment](https://github.com/ryancinsight/metis/actions/runs/52440997699/job/162223744114)
used one instrumented executable on Server 2025. Both an empty environment
and all eight runtime paths except `SystemRoot` produced eleven WM_CHARs
without a composition start. `SystemRoot` alone and all five tested
supersets produced two starts, one result and two ends, with zero WM_CHARs.
The system EDIT also needed two Escapes. Both controls committed こんにちは.

Use a dedicated native supervisor to exclude WebView2 profiles and temporary directories without breaking exhaustive matches on `ProcessEnvironment`. Share the watchdog. Reject a missing Windows root before launch. Test the contained child and paired UIA edits.

A final-only write loses the Japanese result when a later fixture fails. After validating the destination and revision, atomically replace the trace before each stage.
A hard stop leaves `in_progress`. A caught error records the stage, reason and completed observations before propagating. Only the complete set of four direct edits can finalize the requested journey. Unicode alone never qualifies an IME.
The [Windows 11 v10 trace](https://github.com/ryancinsight/metis/actions/runs/52584749776/job/162710611467) retains the Japanese journey and CJK edit when the next form reports no Patient ID. A visible descendant can precede the form or its accessibility tree. Select the owned `MoiraiWindow` before focus. Requery only an empty field set within the UIA deadline. Reject ambiguous edits or a fresh value other than `demo`. Leave generic and web discovery unrestricted by class. The [v11 packaged reader](https://github.com/ryancinsight/metis/actions/runs/52590293778/job/162729749686) reads a delayed Unicode WPF edit after 16 observations, rejects two matches and rejects an absent field after 43 observations. Counts vary with query latency.

The [v3 control](https://github.com/ryancinsight/metis/actions/runs/52441349333/job/162224940627) raced the end event. Wait for two alternating start/end pairs and one result.
Preserve input and exit failures, then reap the supervisor. [Server 2025](https://github.com/ryancinsight/metis/actions/runs/52586653953/job/162717160483) passes both first use and replay at `e09f72b8`. The independent EDIT took 87.1524 ms to close on the server and 62.5587 ms on Windows 11.

[Post the layout request to the focused window](https://learn.microsoft.com/en-us/windows/win32/winmsg/wm-inputlangchangerequest).
Count one posted request at the EDIT and reject synchronous delivery.
After checking the restored HKL, acknowledge a single exit marker on the EDIT thread. Measure through return from the form loop in monotonic ticks. Its own timer cannot enforce the deadline while Windows is closing the form. Require the exact text and the shared ten-second budget independently.
Confirm the full keyboard layout handle (HKL) before and after a response because profiles can share a language ID.
The [v7 trace](https://github.com/ryancinsight/metis/actions/runs/52470062109) locates the first-use timeout at a window probe.
Include readiness in each five-second mode or layout deadline.
Repeat only read-only probes. Bound each by the smaller of one second and the remaining whole milliseconds. Keep the ten-second exit limit.
[Basic Typing alone](https://github.com/ryancinsight/metis/actions/runs/52582649020), [ending profile setup before input](https://github.com/ryancinsight/metis/actions/runs/52582657655) and [leaving English as the default](https://github.com/ryancinsight/metis/actions/runs/52584563076) all failed on Server 2022. None tests Japanese installed before sign-in.
On 101/102-key keyboards use [Alt+Backquote](https://support.microsoft.com/en-us/windows/hardware/input-devices/microsoft-japanese-ime) only after confirming
an open IME. Check the committed value again after restoring English.

On [Windows 11 Arm64](https://github.com/ryancinsight/metis/actions/runs/52588114764/job/162722214830) the [hosted driver](https://github.com/ryancinsight/metis/tree/3537c601999d68d5ce85e726028706c8631a3036/scripts/native_input/windows)
uses native Arm64 Python and the same x64 kit. WWAHost covered all nine
sample points on Default. Leave it untouched. Activate the profile there
before creating a separate visible desktop in the same unlocked session.
Check station, session, desktop and focus before input. Restore Default
before restoring language preferences. Forward report bytes without transcoding.

On [Server 2022](https://github.com/ryancinsight/metis/actions/runs/52586653953/job/162717161225) both v11 runs match all five input states. First use closes the IME but fails five window probes. Replay leaves it open. Both time out exiting. On a [separate desktop](https://github.com/ryancinsight/metis/actions/runs/52588123309/job/162722242703) the EDIT commits exactly and restores English, then takes 180.032094 s to exit its form loop. The kit records all four direct edits but fails IME cleanup.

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
Only the expected labels enter the log. Local Swift probes never enable a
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

At `036b9871` the [Linux desktop job](https://github.com/ryancinsight/metis/actions/runs/51282712143/job/158414055697)
observed IBus KKC (U+3042) on X11 and Fcitx Pinyin (U+4F60) on Wayland.
Both showed the two previews, a single commit and cancellation.
On each display Orca queued all four labels and AT-SPI confirmed focus
and checkbox activation. A previous Orca process blocked the second
session. Terminate the reader before its terminal closes.
On a [cold launch](https://github.com/ryancinsight/metis/actions/runs/51296862459/job/158461697082)
the Fcitx controller appeared before input method discovery completed.
Confirm the requested Pinyin mode on the focused seat before typing.
Only the selection request is idempotent. Deliver each physical key once.
After [all four phases](https://github.com/ryancinsight/metis/actions/runs/51299047469/job/158469116829)
complete, reap Fcitx before deleting its profile. A shutdown write can
otherwise recreate the directory during cleanup.
[AppKit](https://github.com/ryancinsight/metis/actions/runs/51273714343/job/158384430330)
passed external AX actions on both forms, dead-key input and Japanese
commit. Escape after the second Japanese preview did not confirm cancellation.
Delete must clear the marked syllable with zero further committed changes.
A [second run](https://github.com/ryancinsight/metis/actions/runs/51275743131/job/158391068512)
delivered a literal “a” when the source was selected before window activation.
After selecting the source in the active window, the [hosted Mac](https://github.com/ryancinsight/metis/actions/runs/51282712143/job/158414055970)
passed both previews, U+3042 commit and cancellation at `036b9871`.
VoiceOver exited during startup. On a disposable Mac only, suppress
the [training splash](https://github.com/guidepup/setup/blob/1f6a23344970f2d929bd651afda1d2913c9ca703/src/commands/setup/macOS/disableSplashScreenSystemDefaults.ts)
and restore its preference on exit. Distinguish the short-lived
[starter](https://github.com/guidepup/setup/blob/1f6a23344970f2d929bd651afda1d2913c9ca703/src/commands/setup/macOS/ensureLocalPreferencesExist.ts)
from the reader. Only a newly copied phrase with corresponding AX focus
qualifies. Process launch and workspace notifications cannot pass it.
The log distinguishes an automatic announcement from a requested
[keyboard focus description](https://support.apple.com/guide/voiceover/cpvokys03/mac).

At `4e0dbdb4` the [reader started](https://github.com/ryancinsight/metis/actions/runs/51285892483/job/158424652381)
but AX focus on Workspace failed. Locally the same keyboard sequence
changed pages and toggled the switch while all AXFocused values remained
false. After each event pump reconcile the adapter with the AppKit key
window. Preserve every input event. The independent AX-only traversal
failed before this correction and passed six consecutive launches afterward.
The [hosted AX replay](https://github.com/ryancinsight/metis/actions/runs/51289631723/job/158437269689)
confirmed the same sequence and the Japanese input checks. VoiceOver
started but did not return the first label. Wait for the agent after the
enabled notification and preserve device-specific modifier flags.
At `0b5ae3a7` the [VoiceOver probe](https://github.com/ryancinsight/metis/actions/runs/51292062352/job/158445555205)
confirmed automatic announcements of Workspace, Notifications, Enable
notifications and Restore defaults. AX verified each focus transition
and both checkbox states. On that fresh runner, Japanese mode selection
preceded a literal “a”. A [process name check](https://github.com/ryancinsight/metis/actions/runs/51294172100/job/158452654594)
could not establish readiness. On a [repeat](https://github.com/ryancinsight/metis/actions/runs/51296862459/job/158461697164)
Text Input Services in the automation process reported Japanese but
the window received Latin text. Check the view's own NSTextInputContext
in the native example. Only the hosted process may select the Japanese
source. Local checks merely read the current selection. The AppKit and
Foundation bindings are development dependencies of metis-platform on
macOS only. Test the [provider boundary](../tests/test_verify.py) against
normal, build, foreign-registry and non-macOS dependencies.

The [Windows probe](https://github.com/ryancinsight/metis/actions/runs/51273714343/job/158384430255)
confirmed NVDA traversal, direct Unicode input and the edited numerical
result. Registering the Japanese profile did not prove composition. UI
Automation lost the form during the test. A [repeat](https://github.com/ryancinsight/metis/actions/runs/51279779410/job/158404356226)
observed an open IME but the first preview changed the field value.
The host lacked Japanese Basic Typing. [Online servicing](https://github.com/ryancinsight/metis/actions/runs/51282712143/job/158414055919)
timed out before the test. The [local component store](https://github.com/ryancinsight/metis/actions/runs/51285892483/job/158424652250)
lacked the files and the preview committed the literal Latin keys. NVDA
passed before changing profiles, including checkbox state after Space.

For a disposable Server 2025 host on build 26100, use Microsoft's
[Features on Demand media](https://learn.microsoft.com/en-us/windows-server/get-started/server-core-app-compatibility-feature-on-demand#install-the-app-compatibility-feature-on-demand)
linked as [Windows Server 2025](https://go.microsoft.com/fwlink/?linkid=2273506).
The UDF entry under `LanguagesAndOptionalFeatures` for the Basic Japanese
package has data extent 354757, block size 2048 and length 60590466.
Read exactly that range, verify its length and SHA-256, then install via
DISM. The CAB manifest identifies the amd64 Japanese typing package
10.0.26100.1. Reject a changed payload, another OS build or unsuccessful
installation. No language files are redistributed by Métis. The [first
installation](https://github.com/ryancinsight/metis/actions/runs/51289631723/job/158437269668)
exhausted the input test deadline. The [background installer](https://github.com/ryancinsight/metis/actions/runs/51294172100/job/158452655107)
could not open its log even with a dedicated location. Use the DISM
PowerShell module synchronously with the local capability source.
Require the Installed state before registering the test input profile.
The [first installed run](https://github.com/ryancinsight/metis/actions/runs/51296862459/job/158461697087)
observed literal text despite a native conversion mode. Activate the
[registered input processor](https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfinputprocessorprofilemgr-activateprofile)
on the disposable desktop. Compare a failed edit against the system's
own text box without substituting that result for the Métis form.
Give the child edit keyboard focus while the parent pumps messages. The
[initial diagnostic](https://github.com/ryancinsight/metis/actions/runs/51299047469/job/158469116813)
targeted the frame. Run the comparison before launching the application.

The [Mac view](https://github.com/ryancinsight/metis/actions/runs/51299047469/job/158469117272)
reported Japanese while committing Latin text. Require a native NSTextView
to show marked Hiragana on a disposable runner before testing the form.
No keys in the application under test are retried.
On a [fresh Mac](https://github.com/ryancinsight/metis/actions/runs/51301028162/job/158475863109)
the cooperating application had exited. A local U.S. dead key reproduced
the inactive reference. Activate the hosted reference explicitly.

At [bcec4342](https://github.com/ryancinsight/metis/actions/runs/51301028162/job/158475863247)
the Windows system edit returned no text and the native edit received
literal letters. Use the [bounded thread pump](https://github.com/ryancinsight/Moirai/blob/f46518de8689df7a9c60c6c9567d132d288c5020/docs/adr/0049-win32-window-provider.md)
in the standalone application. An HWND filter can starve text service
windows. Keep the filter on caller-stepped sessions so their outer loop
continues to own all other messages. Verify separately with the live IME.
Run the installed composition before direct Unicode fixtures switch to
English. Observe the system edit's conversion mode before Return.

On `b4c79570` the [AppKit reference](https://github.com/ryancinsight/metis/actions/runs/51303039183/job/158482673913)
showed marked Hiragana after the first request. Both previews, commit,
cancellation and the four automatic VoiceOver announcements passed.
[Linux](https://github.com/ryancinsight/metis/actions/runs/51303039183/job/158482674110)
passed both engines and both Orca traversals. The [Windows PAL test](https://github.com/ryancinsight/Moirai/actions/runs/51302783123/job/158481788576)
confirmed helper dispatch, event isolation and preservation of the quit code.
On [Windows](https://github.com/ryancinsight/metis/actions/runs/51303039183/job/158482673763)
both the system edit and Métis received the same ten Latin letters
despite an open context with conversion mode 25. The profile and typing
package alone did not establish composition.

Follow Microsoft's [offline language setup](https://learn.microsoft.com/en-us/troubleshoot/windows-client/shell-experience/troubleshoot-ime-common-issues#how-to-install-a-language-pack-that-includes-basic-typing-in-a-non-internet-environment)
for the language pack and Basic Typing. The Server Japanese language CAB
starts at block 2462394 and occupies 57264757 bytes on the same medium.
Check the text input service and the monitor for the current desktop.
The disposable job cannot sign out and back in during execution. Only an
observed composition in the live application can qualify that session.

On [Server 2025](https://github.com/ryancinsight/metis/actions/runs/51305000717/job/158489342952)
both packages installed without requesting a restart. The monitor was
in session 2 with the application. The system text box and Métis both
received ten literal Latin letters in Hiragana mode. Do not credit
preedit, commit or cancellation on the basis of the reported mode.
Run the same comparison on [Windows 11 Arm](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)
with the client's [language installer](https://learn.microsoft.com/en-us/powershell/module/languagepackmanagement/install-language).
Keep both results visible. A client installation failure still permits
observing the current desktop, while leaving the failed step in the job.

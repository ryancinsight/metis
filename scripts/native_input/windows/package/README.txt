Métis | Windows Japanese input verification
===========================================

Use a dedicated, signed-in Windows x64 desktop with Python 3.13,
the U.S. keyboard and the Microsoft Japanese IME already configured.
The application is a CI test build. This kit does not install software,
start a screen reader or configure Windows languages. It uses the native
window role in a browser-free build without the WebView2 feature.

Extract the archive to a writable directory. From that directory, run

    python -I -B -S verify.py

This checks file digests and loads the capture modules without launching
the app. The receipt gives the application revision, upstream CI run
and capture version. Version 11 targets the native MoiraiWindow form.
It waits up to five seconds for one Patient ID edit, reports the probe
count and rejects ambiguous fields. It records the first Escape separately.
After checking cancellation it closes Japanese input mode (Alt+Backquote
on a 101/102-key keyboard), posts the layout change to the focused
control and verifies that the target thread has the selected U.S. keyboard
layout handle. Each mode or layout transition must include a window
response within five seconds. No keys are repeated on a timeout. The
committed text must remain unchanged after switching back.
The checksums detect changes and do not constitute a publisher signature.

On the dedicated Windows desktop, confirm that typing konnnichiha in
Hiragana mode and pressing Return in an ordinary text box produces こんにちは.
Close the text box. The following command takes keyboard focus, changes
the active layout for input and uses the synthetic demo ID. Do not type,
move the mouse or switch applications during the capture.

    python -I -B -S verify.py --capture

Look in the new capture-* directory. A zero exit code and trace.json
showing both status and ime_journey.status as passed are required. Two
visible previews must leave the underlying committed text unchanged.
Return must yield demoこんにちは once. If the first Escape leaves the complete
preview frame and value intact, the driver sends one more Escape. The
final frame and text must match the commit exactly. The form must then
close within ten seconds. Direct Unicode, combining, emoji and mixed-direction
fixtures are separate checks. The trace records each stage before it starts.
An in_progress trace indicates an unfinished run. A failed direct edit
retains the IME result, completed edits, failing stage and reason. Missing
or blocked traces cannot qualify a desktop. Review the report locally before sharing it, since it can
contain local paths and the list of keyboard profiles. Nothing is uploaded.

Métis | Windows Japanese input verification
===========================================

Use a dedicated, signed-in Windows x64 desktop with Python 3.13,
the U.S. keyboard and the Microsoft Japanese IME already configured.
The application is a CI test build. This kit does not install software,
start a screen reader or configure Windows languages. It uses the native
window role. The package also contains the standard app's web role.

Extract the archive to a writable directory. From that directory, run

    python -I -B -S verify.py

This checks file digests and loads the capture modules without launching
the app. The receipt gives the application revision, upstream CI run
and capture version. Version 2 uses a separate n to start the syllable ni.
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
Return must yield demoこんにちは once. Escape must restore the committed
frame and text. Direct Unicode, combining, emoji and mixed-direction
fixtures are separate checks. A blocked result or missing trace is
inconclusive. Review the report locally before sharing it, since it can
contain local paths and the list of keyboard profiles. Nothing is uploaded.

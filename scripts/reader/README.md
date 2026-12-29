# Installed reader checks for [#712](https://github.com/ryancinsight/metis/issues/712)

Exercise the shipped WASM workbench, with its built-in synthetic data and no
backend. A visible keyboard journey must reach the form, select a tab, open
and dismiss the modal, report an invalid number and recover. A DOM inventory
cannot detect speech lost to another live region. The Linux check therefore
uses an installed Orca process and records the speech it queues for Speech
Dispatcher. No application instrumentation or prerecorded answers drive it.

The dialog already displays the connection status and host capabilities.
Expose those two live values as tab panels. Use a single selected tab stop
and automatic activation because the panels are local. Left and Right cycle,
Home and End pick the endpoints. Tab enters the selected panel. Escape and
Close restore the opener. Keep the modal and its keyboard behavior in the
Rust host. A browser chrome tab would test the browser's own controls.

Only a complete form capture can clear rejection. Name the first invalid
number in document order using fixed field labels. Never interpolate a form
value or a lower-layer diagnostic into the announcement. Avoid a live region
around the entire application, which can announce the patient preview and
displace the validation message.

Keep the modal inside the header with the live region. This gives the two
nodes a common parent that stays in the dialog's ancestor chain while the
browser makes the rest of the document inert. With separate parents, Orca
on Chromium intermittently reported a defunct parent and dropped the
subsequent error or recovery as belonging to an inactive tab. Test both
dismissal paths before clearing the field to preserve that regression.

Chromium can also expose unchanged background status text as a new
insertion on dismissal. In the original CI build, Orca followed the opener
with messages such as “Byte access: waiting for a selected file”. Leave the
primary validation region live. Silence the other background status roles
while inert and through the first rendering opportunity after close. Drop
the pending restoration on reopen or unmount. Restoring in the close event
itself still replayed stale text. The WebDriver control check verifies
suppression, focus return and restoration on both exits. The reader check
rejects any extra speech there except key echo and the reader's mode change.

## Run on Debian 13

Build at the revision being qualified with `python3 scripts/browser.py build`.
Copy only `output/browser` and `scripts/reader` in that layout to a disposable
Linux guest, or build there. Install the following as an administrator.
Run each check serially as a regular user with no other Orca session.

```sh
apt-get install --no-install-recommends orca speech-dispatcher speech-dispatcher-espeak-ng \
  pulseaudio dbus-x11 at-spi2-core libglib2.0-bin python3-pyatspi \
  xvfb xauth xdotool openbox firefox-esr chromium chromium-sandbox \
  fonts-dejavu-core fonts-liberation
sh scripts/reader/run.sh chromium > chromium.jsonl
sh scripts/reader/run.sh firefox-esr > firefox.jsonl
```

[run.sh](run.sh) creates a private X11 display, session bus, audio server and
profile. [capture.py](capture.py) serves only seven assets over loopback
and checks the active window ID, owner and title before sending keys.
A preliminary Tab synchronizes input. The reverse traversal must then
announce Start host. Separate Ctrl+A from Backspace and require the focused
Weight field's selection to span all four characters before deleting them.
Only speech dispatched after deletion counts for the validation check.
For each command group, read from the previous log end
and wait for the required utterances and a quiet interval. Each group has a
five-second deadline and a 4 MiB read limit. Keep the 100-second outer
deadline even for initialization or teardown failures.

[speech.py](speech.py) compares whole utterances in order, including roles,
negation and positions. Key echo, object events, generated strings before
dispatch and old messages cannot satisfy a control check. The output records
the host, asset hashes and matched synthetic speech. Require a successful
exit and all rows including the final count. Missing tools, unexpected
wording, lost focus, timeouts and reader exits fail the run. Keep raw logs
private. The wrapper removes the profile and debug log on exit.

[Recorded comparisons and limits](../../docs/manual/browser/installed-readers.md)
cover English Orca 48. Other versions and locales need their own reviewed
expectations. The portable parser and markup tests do not run a reader.

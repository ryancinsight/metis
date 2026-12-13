"""Observe the speech queue of a real reader on a disposable CI desktop.

The reader's private diagnostic file never leaves this runner. Only known
fixture labels on speech-output lines count. AX object names, event logs and
keyboard echo cannot satisfy this check.
"""

import os
import re
from pathlib import Path
import subprocess
import sys
import time


def speech_lines(data, windows):
    marker = "Speaking [" if windows else "SPEECH OUTPUT:"
    return [line for line in data.splitlines() if marker in line]


def queued_label(label, lines, windows):
    """Look inside speech payloads and distinguish the tab from its field."""
    marker = "Speaking [" if windows else "SPEECH OUTPUT:"
    pattern = r"(?<!\w)" + re.escape(label) + r"(?!\w)"
    if label == "Workspace":
        pattern += r"(?! name\b)"
    return any(re.search(pattern, line.partition(marker)[2]) for line in lines)


def windows_input(process):
    from native_capture.windows import processes
    from native_input.windows import focus, keyboard

    handle = processes.wait_for_process_window(process).handle
    if not focus.focus_window(handle)[1]:
        raise RuntimeError("Cannot focus the test window")

    def send(key):
        focus.require_foreground(handle)
        code = {"Tab": 9, "Right": 39, "space": 32}[key]
        keyboard.send_virtual_key(code, key_up=False, extended=key == "Right")
        keyboard.send_virtual_key(code, key_up=True, extended=key == "Right")

    return send


def x11_input(process):
    from linux_atspi import Atspi, expect

    Atspi.init()
    expect(process, "Workspace", Atspi.Role.PAGE_TAB)
    handle = subprocess.check_output([
        "xdotool", "search", "--sync", "--onlyvisible", "--all",
        "--pid", str(process.pid), "--name", "preferences",
    ], text=True, timeout=10).splitlines()[0]
    subprocess.run(["xdotool", "windowactivate", "--sync", handle], check=True, timeout=5)

    def send(key):
        current = subprocess.check_output(["xdotool", "getwindowfocus"], text=True, timeout=2)
        if current.strip() != handle:
            raise RuntimeError("Lost focus on the private display")
        subprocess.run(["xdotool", "key", key], check=True, timeout=3)

    return send


def verify(form, log, windows):
    with subprocess.Popen([form]) as process:
        try:
            send = (windows_input if windows else x11_input)(process)
            for key, expected in [
                ("Tab", "Workspace"), ("Right", "Notifications"),
                ("Tab", "Enable notifications"), ("space", None),
                ("Tab", "Restore defaults"),
            ]:
                # After toggling notifications off, Tab must skip disabled Delivery.
                offset = log.stat().st_size
                send(key)
                if expected is None:
                    continue
                deadline = time.monotonic() + 8
                while process.poll() is None and time.monotonic() < deadline:
                    with log.open("rb") as stream:
                        stream.seek(offset)
                        lines = speech_lines(stream.read().decode("utf-8", "replace"), windows)
                    if queued_label(expected, lines, windows):
                        print(f"Reader queued {expected!r} after {key}", flush=True)
                        break
                    time.sleep(0.05)
                else:
                    # Report only known fixture labels and event counts. Reader
                    # diagnostics can also contain unrelated desktop text.
                    observed = log.read_bytes()[offset:].decode("utf-8", "replace")
                    labels = ["Workspace", "Notifications", "Enable notifications", "Restore defaults"]
                    counts = {label: observed.count(label) for label in labels}
                    speech = speech_lines(observed, windows)
                    spoken = [label for label in labels if any(label in line for line in speech)]
                    words = " ".join(speech).casefold()
                    roles = [part for part in ("enable", "notifications", "check box", "checked",
                                                "tab", "button", "settings", "preferences", "selected")
                             if part in words]
                    print(f"Reader events {counts}, speech lines {len(speech)}, labels {spoken}, terms {roles}")
                    raise RuntimeError(f"No speech for {expected!r} after {key}")
        finally:
            if process.poll() is None:
                process.terminate()
            process.wait(timeout=5)


if __name__ == "__main__":
    if os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted":
        raise SystemExit("Use a disposable GitHub-hosted desktop")
    verify(sys.argv[1], Path(sys.argv[2]), sys.platform == "win32")

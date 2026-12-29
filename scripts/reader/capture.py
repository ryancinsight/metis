"""Drive only the workbench opened on the private display created by run.sh."""

from contextlib import ExitStack
from functools import partial
import hashlib
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import threading
import time

import pyatspi as at

from speech import FIRST, SECOND, compare, journey, utterances


def command(*args):
    return subprocess.check_output(args, text=True, timeout=5).strip()


def launch(stack, *args):
    child = subprocess.Popen(args, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                             stderr=subprocess.DEVNULL)

    def stop():
        if child.poll() is None:
            child.terminate()
            try:
                child.wait(timeout=3)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait(timeout=3)

    stack.callback(stop)
    return child


def host(stack, directory, browser):
    # Serve just the built workbench files. Neither the checkout nor Orca's
    # log, even in this disposable environment, belongs under the web root.
    web = directory / "site"
    (web / "assets").mkdir(parents=True)
    output = Path(__file__).resolve().parents[2] / "output/browser"
    for name in ("index.html", "styles.css", "bootstrap.js", "metis_web.js",
                 "metis_web_bg.wasm", "assets/metis-mark.svg", "assets/metis-mark.png"):
        shutil.copyfile(output / name, web / name)
    server = stack.enter_context(ThreadingHTTPServer(
        ("127.0.0.1", 0), partial(SimpleHTTPRequestHandler, directory=web)
    ))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    stack.callback(server.shutdown)
    url = f"http://127.0.0.1:{server.server_port}/"
    profile = directory / "profile"
    profile.mkdir()
    if browser == "chromium":
        args = ["--no-first-run", "--no-default-browser-check", "--disable-background-networking",
                "--force-renderer-accessibility", f"--user-data-dir={profile}"]
    else:
        (profile / "user.js").write_text(
            'user_pref("browser.shell.checkDefaultBrowser", false);\n'
            'user_pref("browser.startup.homepage_override.mstone", "ignore");\n'
            'user_pref("browser.aboutwelcome.enabled", false);\n'
            'user_pref("datareporting.policy.dataSubmissionPolicyBypassNotification", true);\n',
            encoding="utf-8",
        )
        args = ["--no-remote", "-profile", str(profile)]
    return launch(stack, browser, *args, url)


class Reader:
    """Scope each assertion to a new, bounded slice of the private Orca log."""

    def __init__(self, stack, directory):
        launch(stack, "openbox")
        command("pulseaudio", "--start", "--exit-idle-time=-1")
        stack.callback(command, "pulseaudio", "--kill")
        command("gdbus", "call", "--session", "--dest", "org.a11y.Bus", "--object-path",
                "/org/a11y/bus", "--method", "org.freedesktop.DBus.Properties.Set",
                "org.a11y.Status", "IsEnabled", "<true>")
        self.log = directory / "orca.log"
        self.log.touch()
        # Orca block-buffers regular files. A private terminal makes each
        # dispatch visible before the next command, without replacing Orca.
        self.reader = launch(stack, "script", "-qefc", "exec orca --debug --debug-file=/dev/tty",
                             str(self.log))
        self.wait(0, ("Screen reader on.",), startup=True)

    def wait(self, offset, expected, *, startup=False):
        deadline = time.monotonic() + (20 if startup else 5)
        last = []
        since = time.monotonic()
        with self.log.open("rb") as stream:
            while time.monotonic() < deadline:
                if self.reader.poll() is not None:
                    raise RuntimeError("Orca exited")
                stream.seek(offset)
                data = stream.read(4 * 1024 * 1024)
                if len(data) == 4 * 1024 * 1024:
                    raise RuntimeError("Reader observation exceeded its bound")
                lines = data.rpartition(b"\n")[0].decode("utf-8", errors="replace").splitlines()
                current = utterances(lines)
                if current != last:
                    last, since = current, time.monotonic()
                # Wait past the 100 ms Orca live-region queue and collect
                # competing output. A timeout never substitutes for speech.
                if all(text in current for text in expected) and time.monotonic() - since > 0.35:
                    return compare(current, expected) if not startup else None
                time.sleep(0.05)
        raise RuntimeError(f"Missing dispatched speech for {expected!r}")


def confirm_selection(label):
    """Orca says the tab name and position. Check the separate state bit, too."""
    found = []
    selected = []
    focused = []
    for node in at.findAllDescendants(at.Registry.getDesktop(0), lambda n: (
            n.getRole() == at.ROLE_PAGE_TAB and n.name in {"Connection", "Capabilities"})):
        found.append(node.name)
        state = node.getState()
        if state.contains(at.STATE_SELECTED):
            selected.append(node.name)
        if state.contains(at.STATE_FOCUSED):
            focused.append(node.name)
    if sorted(found) != ["Capabilities", "Connection"] or selected != [label] or focused != [label]:
        raise ValueError(f"Expected only {label} selected and focused, got {selected}, {focused}")


def confirm_weight_selection():
    """Do not send deletion while Orca is still processing Select All."""
    weights = at.findAllDescendants(at.Registry.getDesktop(0), lambda node: (
        node.getRole() == at.ROLE_SPIN_BUTTON and node.name == "Weight (kg)"
        and node.getState().contains(at.STATE_FOCUSED)))
    if len(weights) != 1:
        raise ValueError("Expected one focused Weight control")
    value = weights[0].queryText()
    if (value.getText(0, -1) != "72.5" or value.getNSelections() != 1
            or value.getSelection(0) != (0, 4)):
        raise ValueError("Select All did not cover the four synthetic weight characters")


def run(browser):
    directory = Path.home()
    if browser not in ("chromium", "firefox-esr") or directory != Path(os.environ["XDG_RUNTIME_DIR"]):
        raise RuntimeError("Use run.sh in a disposable Linux guest")
    with ExitStack() as stack:
        reader = Reader(stack, directory)
        offset = reader.log.stat().st_size
        process = host(stack, directory, browser)
        reader.wait(offset, ("Finished loading Metis browser workbench.",), startup=True)
        handle = command("xdotool", "getactivewindow")
        web = directory / "site"
        print(json.dumps({
            "os": platform.freedesktop_os_release()["PRETTY_NAME"],
            "kernel": platform.release(), "arch": platform.machine(), "display": "Xvfb 1440x1000",
            "host": command(browser, "--version"), "reader": command("orca", "--version"),
            "sha256": {path.relative_to(web).as_posix(): hashlib.sha256(path.read_bytes()).hexdigest()
                       for path in sorted(web.rglob("*")) if path.is_file()},
        }))

        def press(keys):
            if (process.poll() is not None or command("xdotool", "getactivewindow") != handle
                    or command("xdotool", "getwindowpid", handle) != str(process.pid)
                    or not command("xdotool", "getwindowname", handle).startswith("Metis browser workbench")):
                raise RuntimeError("Lost the workbench window")
            offset = reader.log.stat().st_size
            command("xdotool", "key", "--clearmodifiers", *keys.split())
            return offset

        # Orca may already be reading the first control on document load.
        # Synchronize the first Tab separately. Shift+Tab below must then
        # announce its full name and role in a fresh interval.
        reader.wait(press("Tab"), ("tab",), startup=True)
        for step, (keys, *expected) in enumerate(journey(browser), 1):
            try:
                if keys == "ctrl+a BackSpace":
                    reader.wait(press("ctrl+a"), ("left control",))
                    confirm_weight_selection()
                    spoken = reader.wait(press("BackSpace"), expected)
                else:
                    spoken = reader.wait(press(keys), expected)
            except (ValueError, RuntimeError) as error:
                raise RuntimeError(f"Step {step} ({keys}): {error}") from error
            row = dict(step=step, keys=keys, speech=spoken)
            if expected[0] in (FIRST, SECOND):
                label = expected[0].split()[0]
                confirm_selection(label)
                row.update(selected=label, focused=label)
            print(json.dumps(row))
    print(json.dumps({"passed": len(journey(browser))}))


if __name__ == "__main__":
    run(sys.argv[1])

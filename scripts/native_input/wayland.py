"""Deliver input to a private nested Sway seat and read its composited pixels."""

from __future__ import annotations

import json
import os
from pathlib import Path
import re
import signal
import socket
import struct
import subprocess
import sys
import time

import submissions


def command(*args: str) -> bytes:
    return subprocess.run(args, check=True, stdout=subprocess.PIPE, timeout=5).stdout


def observe(label, read):
    deadline = time.monotonic() + 10
    while time.monotonic() < deadline:
        result = read()
        if result is not None:
            return result
        time.sleep(0.1)
    raise TimeoutError(f"missing Wayland {label}")


def tree(node):
    yield node
    for child in node["nodes"] + node["floating_nodes"]:
        yield from tree(child)


def mapped_output(clients: bytes) -> str | None:
    """Read the window manager's client list even before it assigns focus."""
    ids = [int(value, 16) for value in re.findall(rb"0x[0-9a-fA-F]+", clients)]
    if not ids:
        return None
    if len(ids) != 1 or not ids[0]:
        raise RuntimeError(f"unexpected clients on the private display: {clients!r}")
    return str(ids[0])


def require_peer(compositor: int) -> None:
    # wlroots need not advertise _NET_WM_PID. The kernel identifies the
    # Sway IPC peer, and only its one output may be mapped in this Xvfb.
    credentials = struct.Struct("iII")  # Linux ucred: pid_t, uid_t, gid_t
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as peer:
        peer.settimeout(2)
        peer.connect(os.environ["SWAYSOCK"])
        owner, uid, _ = credentials.unpack(
            peer.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, credentials.size)
        )
    if (owner, uid) != (compositor, os.getuid()):
        raise RuntimeError("unexpected Sway IPC peer")


def mapped_client() -> str | None:
    return mapped_output(command("xprop", "-root", "_NET_CLIENT_LIST"))


def focused_client(handle: str) -> str | None:
    if mapped_client() != handle:
        raise RuntimeError("Sway output changed during activation")
    actual = command("xdotool", "getwindowfocus", "-f").decode().strip()
    return handle if actual == handle else None


def focus_compositor(compositor: int) -> str:
    require_peer(compositor)
    handle = observe("mapped Sway output", mapped_client)
    # Openbox may map the output without activating it. Request focus
    # once at startup. Later checks must detect any focus loss.
    command("xdotool", "windowfocus", handle)
    return observe("Sway output focus", lambda: focused_client(handle))


def resize(handle: str, width: int, height: int) -> str:
    """Resize the compositor, which must reconfigure its single tiled client."""
    command("xdotool", "windowsize", handle, str(width * 2), str(height * 2))

    def output():
        outputs = json.loads(command("swaymsg", "-r", "-t", "get_outputs"))
        if len(outputs) != 1:
            raise RuntimeError("expected one private output")
        screen = outputs[0]
        if screen["active"] and screen["scale"] == 2 and screen["rect"] == {
            "x": 0, "y": 0, "width": width, "height": height
        }:
            return screen["name"]
        return None

    return observe(f"{width}x{height} logical output at scale 2", output)


def pixels(output: str, width: int, height: int) -> bytes | None:
    """Reject a blank, stale or unscaled form even when its event log advanced."""
    image = command("grim", "-o", output, "-s", "2", "-t", "ppm", "-")
    header = f"P6\n{width * 2} {height * 2}\n255\n".encode("ascii")
    if not image.startswith(header) or len(image) != len(header) + 12 * width * height:
        raise ValueError("unexpected Wayland compositor frame format or extent")

    def offset(x, y):
        return len(header) + 3 * (y * 2 * width * 2 + x * 2)

    # Inside both flanks of the centered 360-point Submit button the blue
    # gradient has strictly increasing RGB channels. The patient's card,
    # 20 points outside both edges, is white. A stale 800-wide form cannot
    # satisfy both edge checks after the resize.
    for x in (width // 2 - 150, width // 2 + 150):
        pos = offset(x, 403)
        red, green, blue = image[pos:pos + 3]
        if not red < green < blue:
            return None
    for x in (width // 2 - 200, width // 2 + 200):
        pos = offset(x, 403)
        if image[pos:pos + 3] != b"\xff\xff\xff":
            return None
    # The audit record in the output card changes even though the rate is
    # unchanged. A pointer, focus ring or header transition cannot qualify it.
    return image[offset(0, 475):offset(0, min(height, 610))]


def exercise(executable: Path, compositor: int) -> None:
    if sys.platform != "linux" or os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted":
        raise RuntimeError("requires scripts/native_input/wayland.sh on a private hosted display")
    runtime = Path(os.environ["XDG_RUNTIME_DIR"])
    log = runtime / "session.log"
    handle = focus_compositor(compositor)
    screen = resize(handle, 800, 600)
    environment = os.environ.copy()
    for key in ("DISPLAY", "XAUTHORITY", "SWAYSOCK"):
        environment.pop(key, None)
    with log.open("xb") as stream:
        process = subprocess.Popen(
            [executable, "--metis-native-window", "60", "2", "0.2"],
            cwd=runtime / "work", env=environment, stdin=subprocess.DEVNULL,
            stderr=stream, start_new_session=True,
        )

    def marker(token: str):
        def check():
            if process.poll() is not None:
                raise RuntimeError("supervisor exited before " + token)
            report = log.read_text(encoding="utf-8")
            return report if token in report else None

        return observe(token, check)

    try:
        child = submissions.frontend(marker(" window=800x600\n"), process.pid)
        pid_dir = Path("/proc") / str(child)

        def surface(width, height):
            if (
                process.poll() is not None
                or not (pid_dir / "exe").samefile(executable)
                or f"PPid:\t{process.pid}" not in (pid_dir / "status").read_text().splitlines()
            ):
                raise RuntimeError("frontend no longer belongs to the installed supervisor")
            require_peer(compositor)
            if focused_client(handle) is None:
                raise RuntimeError("Sway output lost input focus")
            views = [n for n in tree(json.loads(command("swaymsg", "-r", "-t", "get_tree")))
                     if n.get("pid") is not None]
            if not views:
                return None
            if len(views) != 1 or views[0]["pid"] != child or views[0]["shell"] != "xdg_shell":
                raise RuntimeError("expected only the supervised native Wayland toplevel")
            view = views[0]
            if (
                view["focused"] and view["name"] == "Metis native form"
                and view["rect"] == {"x": 0, "y": 0, "width": width, "height": height}
            ):
                return view["id"]
            return None

        identity = observe("first native surface", lambda: surface(800, 600))

        def require_owner(width=900, height=700):
            if surface(width, height) != identity:
                raise RuntimeError("Wayland surface ownership, geometry or focus changed")

        def frame(phase, width=900, height=700, previous=None):
            last = None

            def read():
                nonlocal last
                require_owner(width, height)
                current = pixels(screen, width, height)
                repeated = last == current
                last = current
                return current if repeated and current != previous else None

            return observe(phase + " output pixels", read)

        frame("initial", 800, 600)
        if resize(handle, 900, 700) != screen:
            raise RuntimeError("compositor replaced its output")
        observe("reconfigured surface", lambda: surface(900, 700))
        initial = frame("resized")
        require_owner()
        command("xdotool", "key", "Return")
        marker(" audit_sequence=2 frame=")
        result = frame("keyboard", previous=initial)
        require_owner()
        # XTEST moves within the private compositor output in physical pixels.
        # Sway sends wl_pointer motion and button events to the Wayland client.
        command("xdotool", "mousemove", "--window", handle, "900", "806")
        require_owner()
        command("xdotool", "click", "1")
        marker(" audit_sequence=3 frame=")
        frame("pointer", previous=result)
        require_owner()
        # Sway's kill command requests xdg_toplevel.close. A killed process
        # cannot pass the supervised, audited shutdown below.
        replies = json.loads(command("swaymsg", "-r", f"[con_id={identity}] kill"))
        if len(replies) != 1 or not replies[0]["success"] or process.wait(timeout=10) != 0:
            raise RuntimeError("Wayland window close failed")
        if submissions.verify(log.read_text(encoding="utf-8"), (1800, 1400)) != child:
            raise RuntimeError("native frontend changed")
        print("Verified xdg_shell at 2x scale, resize, Return, click, four output frames and close")
    finally:
        if process.poll() is None:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait(timeout=5)
        sys.stderr.write(log.read_text(encoding="utf-8"))


if __name__ == "__main__":
    exercise(Path(sys.argv[1]).resolve(strict=True), int(sys.argv[2]))

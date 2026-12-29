"""Exercise the interactive Win32 form in an isolated desktop test session."""

from __future__ import annotations

import pathlib
import subprocess
import sys
import tempfile
import time

from native_capture import limits
from native_capture.windows import gdi, processes, window
from native_display import physical_coordinates
from native_input import frames, submissions
from native_input.windows import focus, keyboard, pointer, queue


def wait_for_submission(
    process: subprocess.Popen[bytes], log: pathlib.Path, sequence: int
) -> None:
    """Do not deliver the next input until the preceding transaction completes."""
    deadline = time.monotonic() + limits.PROCESS_EXIT_TIMEOUT_SECONDS
    while time.monotonic() < deadline:
        if process.poll() is not None:
            raise RuntimeError(f"process exited before audit record {sequence}")
        if f" audit_sequence={sequence} frame=" in log.read_text(encoding="utf-8"):
            return
        time.sleep(limits.EVENT_WAIT_MILLISECONDS / 1000)
    raise TimeoutError(f"missing submission {sequence}")


def exercise(process: subprocess.Popen[bytes], log: pathlib.Path) -> None:
    handle = processes.wait_for_process_window(process, required_class=focus.NATIVE_FORM_CLASS).handle
    child = submissions.frontend(log.read_text(encoding="utf-8"), process.pid)

    def require_owner() -> None:
        if (
            process.poll() is not None
            or child not in processes.process_tree(process.pid)
            or window.window_for_processes({child}, required_class=focus.NATIVE_FORM_CLASS).handle != handle
        ):
            raise RuntimeError("native window ownership changed")

    require_owner()
    try:
        _, active, target = focus.focus_window(handle)
        if not active or target != handle:
            raise RuntimeError("native form did not acquire keyboard focus")
        dpi = window.window_observation(handle).dpi

        # Positive logical coordinates use nearest physical pixel at 96 DPI.
        # At 900 x 700 Submit occupies [270, 630) x [381, 425).
        def physical(logical: int) -> int:
            return (logical * dpi + 48) // 96

        extent = (physical(900), physical(700))
        resized = window.resize_window(handle, *extent)
        if resized.dpi != dpi:
            raise RuntimeError("window changed display during resize")

        def frame(previous: bytes | None = None) -> bytes:
            candidate = None
            stable = 0
            for _ in range(frames.SETTLE_ROUNDS):
                queue.flush_window(handle)
                if window.window_observation(handle) != resized:
                    raise RuntimeError("Win32 geometry changed during capture")
                pixels = gdi.capture_window(resized.bounds)
                if pixels == previous or frames.blank_frame(
                    pixels, resized.bounds.width, resized.bounds.height
                ):
                    stable = 0
                else:
                    stable = stable + 1 if pixels == candidate else 1
                    if stable >= frames.STABLE_ROUNDS:
                        return pixels
                candidate = pixels
                time.sleep(frames.SETTLE_WAIT_SECONDS)
            raise TimeoutError("no fresh Win32 client pixels")

        initial = frame()
        require_owner()
        focus.require_foreground(handle)
        keyboard.send_shortcut("enter")
        wait_for_submission(process, log, 2)
        submitted = frame(initial)
        require_owner()
        focus.require_foreground(handle)
        with physical_coordinates():
            pointer.send_pointer_click(handle, physical(450), physical(403))
        wait_for_submission(process, log, 3)
        # The second result advances the painted audit sequence even
        # though its rate is unchanged. Reject the first result's pixels.
        frame(submitted)
    finally:
        if process.poll() is None:
            window.close_window(handle)
    if process.wait(timeout=limits.PROCESS_EXIT_TIMEOUT_SECONDS) != 0:
        raise RuntimeError(
            f"native application exited with status {process.returncode}"
        )
    if submissions.verify(log.read_text(encoding="utf-8"), extent) != child:
        raise RuntimeError("frontend changed during the session")


def main(executable: pathlib.Path) -> None:
    if sys.platform != "win32":
        raise RuntimeError("Win32 desktop required")
    with tempfile.TemporaryDirectory() as temporary:
        log = pathlib.Path(temporary) / "session.log"
        with log.open("wb") as stderr:
            process = subprocess.Popen(
                [
                    str(executable.resolve(strict=True)),
                    "--metis-native-window",
                    "60",
                    "2",
                    "0.2",
                ],
                stdin=subprocess.DEVNULL,
                stderr=stderr,
            )
        try:
            exercise(process, log)
        finally:
            if process.poll() is None:
                process.terminate()
                process.wait(timeout=limits.PROCESS_EXIT_TIMEOUT_SECONDS)
            sys.stderr.write(log.read_text(encoding="utf-8"))


if __name__ == "__main__":
    main(pathlib.Path(sys.argv[1]))

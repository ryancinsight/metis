"""Exercise the production Windows UI Automation surface of metis-app."""

from __future__ import annotations

import argparse
import base64
import hashlib
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import time
from typing import Any, BinaryIO

from native_capture import limits, model
from native_capture.images import files
from native_capture.windows import gdi, processes, window
from native_display import enumerate_monitors, move_window_to_monitor
from native_input import frames
from native_input.windows import focus, keyboard, pointer, queue


UIA_SCRIPT = pathlib.Path(__file__).resolve().parent / "native_capture" / "windows" / "observe.ps1"
MAX_VALUE_BYTES = 128
MAX_UIA_OUTPUT_BYTES = 256 * 1024
UIA_TIMEOUT_SECONDS = 15
# Each polling loop has an inner deadline. The parent also bounds startup,
# blocking calls, both loops together and trace serialization.
UIA_PROCESS_SECONDS = UIA_TIMEOUT_SECONDS + 5
UIA_PHASES = ("load", "discovery", "edit", "submit", "result", "complete")
UIA_POLL_MILLISECONDS = 25
WEBVIEW2_FOCUS_PRIMER_TABS = 2


def _parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description="Exercise a visible production Metis window through Windows UI Automation."
    )
    parser.add_argument("--command", type=pathlib.Path, required=True)
    parser.add_argument(
        "--argument",
        action="append",
        default=[],
        dest="command_arguments",
        help="one argument passed to --command; repeat for each argument",
    )
    parser.add_argument("--cwd", type=pathlib.Path)
    parser.add_argument(
        "--surface",
        choices=("native", "webview2"),
        default="native",
        help="production surface contract to exercise",
    )
    parser.add_argument(
        "--patient-value",
        default="UIA-PATIENT",
        help="bounded value delivered through ValuePattern.SetValue",
    )
    parser.add_argument("--edit-numbers", action="store_true",
                        help="exercise the three numerical demo controls before submission")
    parser.add_argument("--client-size", nargs=2, type=int, metavar=("WIDTH", "HEIGHT"),
                        help="set the test window client size and center it in the work area")
    parser.add_argument("--screen", action="store_true",
                        help="capture the visible window rectangle on an unobstructed desktop")
    parser.add_argument("--initial-output", type=pathlib.Path, required=True)
    parser.add_argument("--output", type=pathlib.Path, required=True)
    parser.add_argument("--manifest", type=pathlib.Path, required=True)
    return parser


def _validate_value(value: str) -> str:
    encoded = value.encode("utf-8")
    if not value:
        raise ValueError("--patient-value must not be empty")
    if len(encoded) > MAX_VALUE_BYTES:
        raise ValueError(f"--patient-value exceeds the {MAX_VALUE_BYTES}-byte bound")
    if any(ord(character) < 0x20 or ord(character) == 0x7F for character in value):
        raise ValueError("--patient-value contains a control character")
    return value


def _validate_paths(
    command: pathlib.Path,
    initial_output: pathlib.Path,
    output: pathlib.Path,
    manifest: pathlib.Path,
) -> pathlib.Path:
    executable = command.resolve(strict=True)
    if not executable.is_file():
        raise ValueError("--command must name a file")
    resolved = [initial_output.resolve(), output.resolve(), manifest.resolve()]
    if len(set(resolved)) != len(resolved):
        raise ValueError("capture outputs must be distinct")
    if initial_output.resolve() == output.resolve():
        raise ValueError("--initial-output must differ from --output")
    for label, path in (("--initial-output", initial_output), ("--output", output)):
        if path.suffix.lower() not in {".bmp", ".png"}:
            raise ValueError(f"{label} must end in .bmp or .png")
    if manifest.suffix.lower() != ".json":
        raise ValueError("--manifest must end in .json")
    return executable


def _probe_command(handle: int, surface: str, edit_numbers: bool = False) -> list[str]:
    if surface not in {"native", "webview2"}:
        raise ValueError(f"unsupported accessibility surface: {surface!r}")
    return [
        # Prefer the PowerShell runtime used by the Windows workflow.
        # Hosts without it keep the built-in Windows PowerShell client.
        shutil.which("pwsh.exe") or "powershell.exe",
        "-NoLogo",
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-File", str(UIA_SCRIPT),
        "-WindowHandle", str(handle),
        "-Surface", surface,
        "-PollSeconds", str(UIA_TIMEOUT_SECONDS),
        "-PollMilliseconds", str(UIA_POLL_MILLISECONDS),
        *(["-EditNumbers"] if edit_numbers else []),
    ]


def _probe_input(value: str) -> str:
    return base64.b64encode(_validate_value(value).encode("utf-8")).decode("ascii") + "\n"


def _prepare_surface(handle: int, surface: str) -> int:
    if surface == "native":
        return 0
    if surface != "webview2":
        raise ValueError(f"unsupported accessibility surface: {surface!r}")
    for _ in range(WEBVIEW2_FOCUS_PRIMER_TABS):
        # WebView2 delegates focus to its renderer. Preserve that child
        # and check the owning foreground window before each system key.
        focus.require_foreground(handle)
        keyboard.send_virtual_key(0x09, key_up=False)
        keyboard.send_virtual_key(0x09, key_up=True)
        queue.flush_window(handle)
    return WEBVIEW2_FOCUS_PRIMER_TABS


def _last_phase(stderr: bytes | str | None) -> str:
    """Report only probe-generated markers, even if the last line is partial."""
    text = stderr.decode("ascii", "replace") if isinstance(stderr, bytes) else stderr or ""
    # A process killed amid a numeric timestamp can leave an otherwise
    # valid prefix. Only a newline completes a marker.
    for line in reversed(text.split("\n")[:-1]):
        match = re.fullmatch(r"METIS-UIA ([a-z]+) ([0-9]{1,5})", line.removesuffix("\r"))
        if match and match[1] in UIA_PHASES:
            return f"{match[1]} at {match[2]} ms"
    return "unobserved"


def _timeout_message(error: subprocess.TimeoutExpired, progress: BinaryIO) -> str:
    # The timeout can interrupt pipe readers. A directly inherited file
    # retains flushed phase markers even if the process is terminated.
    progress.seek(0)
    phase = _last_phase(progress.read(MAX_UIA_OUTPUT_BYTES))
    engine = pathlib.Path(error.cmd[0]).name
    return (f"Windows UI Automation timed out after {error.timeout} s in {engine}. "
            f"Last phase was {phase}.")


def _run_uia(handle: int, value: str, surface: str = "native", edit_numbers: bool = False) -> dict[str, Any]:
    command = _probe_command(handle, surface, edit_numbers)
    payload = _probe_input(value)
    with tempfile.TemporaryFile() as progress:
        started = time.monotonic_ns()
        try:
            completed = subprocess.run(
                command,
                input=payload,
                stdout=subprocess.PIPE,
                stderr=progress,
                encoding="utf-8",
                check=False,
                timeout=UIA_PROCESS_SECONDS,
            )
        except subprocess.TimeoutExpired as error:
            raise RuntimeError(_timeout_message(error, progress)) from None
        elapsed = (time.monotonic_ns() - started) // 1_000_000
        if completed.returncode != 0:
            progress.seek(0)
            detail = progress.read(MAX_UIA_OUTPUT_BYTES).decode("utf-8", "replace").strip()
            raise RuntimeError(f"UI Automation probe exited with {completed.returncode}. {detail}")
    trace = _parse_trace(completed.stdout.strip())
    trace["process_elapsed_ms"] = elapsed
    trace["engine"] = pathlib.Path(command[0]).name
    return trace


def _parse_trace(stdout: str) -> dict[str, Any]:
    if not stdout or len(stdout.encode("utf-8")) > MAX_UIA_OUTPUT_BYTES:
        raise RuntimeError("Windows UI Automation probe returned an empty or oversized trace")
    try:
        result = json.loads(stdout)
    except json.JSONDecodeError as error:
        raise RuntimeError("Windows UI Automation probe returned malformed JSON") from error
    if not isinstance(result, dict) or result.get("schema") != 1:
        raise RuntimeError("Windows UI Automation probe returned an unsupported schema")
    starts = result.get("phase_starts_ms")
    if not isinstance(starts, dict) or set(starts) != set(UIA_PHASES):
        raise RuntimeError("Windows UI Automation phase timings are incomplete")
    previous = 0
    for phase in UIA_PHASES:
        stamp = starts[phase]
        if type(stamp) is not int or stamp < previous:
            raise RuntimeError(f"Invalid Windows UI Automation phase timing for {phase}")
        previous = stamp
    return result


def _frame(handle: int, screen: bool, previous: bytes | None = None) -> tuple[model.WindowObservation, bytes]:
    """Read native WM_PRINT or the explicitly requested composited desktop."""
    if not screen:
        observation = window.window_observation(handle)
        return observation, gdi.capture_window(observation.bounds)
    last = None
    for _ in range(frames.SETTLE_ROUNDS):
        focus.require_foreground(handle)
        pointer.guard_surface_visible(handle)
        observation = window.window_observation(handle)
        bounds = observation.bounds
        pixels = gdi.capture_screen_window(bounds)
        if pixels != previous and pixels == last and not frames.blank_frame(pixels, bounds.width, bounds.height):
            return observation, pixels
        last = pixels
        time.sleep(frames.SETTLE_WAIT_SECONDS)
    raise RuntimeError("Visible window did not present a stable, nonblank response")


def _capture(
    command: pathlib.Path,
    command_arguments: list[str],
    cwd: pathlib.Path | None,
    value: str,
    surface: str,
    initial_output: pathlib.Path,
    output: pathlib.Path,
    manifest: pathlib.Path,
    edit_numbers: bool = False,
    screen: bool = False,
    client_size: list[int] | None = None,
) -> dict[str, Any]:
    if sys.platform != "win32":
        raise RuntimeError("native accessibility capture requires Windows")
    executable = _validate_paths(command, initial_output, output, manifest)
    value = _validate_value(value)
    if cwd is not None:
        cwd = cwd.resolve(strict=True)
        if not cwd.is_dir():
            raise NotADirectoryError(cwd)
    process = subprocess.Popen(
        [str(executable), *command_arguments],
        cwd=cwd,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    bounds: model.WindowBounds | None = None
    try:
        bounds = processes.wait_for_process_window(process)
        if client_size is not None:
            resized = window.resize_window(bounds.handle, *client_size).bounds
            monitors = enumerate_monitors()
            monitor = next((m for m in monitors if m.work_width >= resized.width
                            and m.work_height >= resized.height), None)
            if monitor is None:
                raise RuntimeError("The requested window does not fit the desktop work area")
            move_window_to_monitor(bounds.handle, monitor, resized.width, resized.height)
            queue.flush_window(bounds.handle)
        initial_observation, initial_pixels = _frame(bounds.handle, screen)
        initial_digest = files.write_capture(
            initial_output, initial_observation.bounds, initial_pixels
        )
        focus_primer_tabs = _prepare_surface(bounds.handle, surface)
        trace = _run_uia(bounds.handle, value, surface, edit_numbers)
        after_observation, after_pixels = _frame(bounds.handle, screen, initial_pixels)
        if client_size is not None:
            for observation in (initial_observation, after_observation):
                if [observation.client_width, observation.client_height] != client_size:
                    raise RuntimeError("The observed client size changed during the comparison")
        after_digest = files.write_capture(output, after_observation.bounds, after_pixels)
        window.close_window(bounds.handle)
        return_code = process.wait(timeout=limits.PROCESS_EXIT_TIMEOUT_SECONDS)
        if return_code != 0:
            raise RuntimeError(f"native process exited with status {return_code}")
        result: dict[str, Any] = {
            "schema": 1,
            "process_returncode": return_code,
            "window": {
                "handle": bounds.handle,
                "initial": [initial_observation.bounds.width, initial_observation.bounds.height],
                "after": [after_observation.bounds.width, after_observation.bounds.height],
                "dpi": after_observation.dpi,
                "client": [after_observation.client_width, after_observation.client_height],
            },
            "value_sha256": hashlib.sha256(value.encode("utf-8")).hexdigest(),
            "surface": surface,
            "focus_primer_tabs": focus_primer_tabs,
            "initial": {"image": initial_output.as_posix(), "sha256": initial_digest},
            "after": {"image": output.as_posix(), "sha256": after_digest},
            "capture": "screen BitBlt" if screen else "PrintWindow WM_PRINT",
            "pixels_changed": initial_pixels != after_pixels,
            "uia": trace,
        }
        manifest.parent.mkdir(parents=True, exist_ok=True)
        manifest.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n", encoding="utf-8")
        return result
    finally:
        if bounds is not None and process.poll() is None:
            try:
                window.close_window(bounds.handle)
            except OSError:
                pass
        if process.poll() is None:
            process.terminate()
            process.wait(timeout=limits.PROCESS_EXIT_TIMEOUT_SECONDS)


def main() -> None:
    if sys.platform != "win32":
        raise SystemExit("python_native_accessibility.py requires a Windows desktop")
    arguments = _parser().parse_args()
    try:
        result = _capture(
            arguments.command,
            arguments.command_arguments,
            arguments.cwd,
            arguments.patient_value,
            arguments.surface,
            arguments.initial_output.resolve(),
            arguments.output.resolve(),
            arguments.manifest.resolve(),
            arguments.edit_numbers,
            arguments.screen,
            arguments.client_size,
        )
    except (OSError, RuntimeError, ValueError, subprocess.SubprocessError) as error:
        raise SystemExit(str(error)) from error
    print(json.dumps(result, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()

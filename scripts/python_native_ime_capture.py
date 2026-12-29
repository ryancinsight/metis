"""Capture an installed Windows IME journey through the production native host."""

from __future__ import annotations

import argparse
import json
import os
import pathlib
import re
import subprocess
import sys
from typing import Any

from native_capture import limits, model
from native_capture.windows import processes, window
from native_input.windows import abi, focus, keyboard, pointer
from native_input.windows.evidence import CaptureTrace, UNICODE_FIXTURES
from python_native_ime_host import (
    ENGLISH_KLID,
    IME_LAYOUTS,
    MAX_KEYS,
    VK_ESCAPE,
    VK_IME_ON,
    VK_KANJI,
    activate_layout,
    ascii_keys,
    capture_state,
    ime_state,
    installed_input_methods,
    read_patient_value,
    release_japanese_input,
    send_physical_keys,
    value_record,
    wait_for_ime,
)


# Keep the validation helpers discoverable to the focused script tests.
_ascii_keys = ascii_keys


def _require_native_focus(handle: int, foreground: bool, target: int) -> None:
    if not foreground or target != handle:
        raise RuntimeError(
            f"Missing native keyboard focus (foreground={foreground}, "
            f"expected={handle:#x}, target={target:#x})"
        )


def _initial_focus(handle: int) -> tuple[int, bool]:
    layout, foreground, target = focus.focus_window(handle)
    if (not foreground and target == handle
            and os.environ.get("RUNNER_ENVIRONMENT") == "github-hosted"
            and os.environ.get("GITHUB_ACTIONS") == "true"):
        pointer.activate_caption(handle)
        layout, foreground, target = focus.focus_window(handle)
    _require_native_focus(handle, foreground, target)
    return layout, foreground


def _parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description="Capture installed Windows IME input through production Metis."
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
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--layout", choices=tuple(IME_LAYOUTS), default="japanese")
    mode.add_argument("--unicode-only", dest="layout", action="store_const", const=None,
                      help="Exercise direct Unicode input only. Does not qualify an IME.")
    parser.add_argument("--output-dir", type=pathlib.Path, required=True)
    parser.add_argument("--manifest", type=pathlib.Path, required=True)
    parser.add_argument("--source-revision", required=True)
    return parser


def _validate_source_revision(revision: str) -> str:
    if re.fullmatch(r"[0-9a-f]{7,64}", revision) is None:
        raise ValueError("--source-revision must be a lowercase hexadecimal Git revision")
    return revision


def _validate_command(command: pathlib.Path, cwd: pathlib.Path | None) -> pathlib.Path:
    executable = command.resolve(strict=True)
    if not executable.is_file():
        raise ValueError("--command must name a file")
    if cwd is not None:
        resolved_cwd = cwd.resolve(strict=True)
        if not resolved_cwd.is_dir():
            raise NotADirectoryError(resolved_cwd)
    return executable


def _validate_outputs(
    output_dir: pathlib.Path, manifest: pathlib.Path
) -> tuple[pathlib.Path, pathlib.Path]:
    output_dir = output_dir.resolve()
    manifest = manifest.resolve()
    if manifest.suffix.lower() != ".json":
        raise ValueError("--manifest must end in .json")
    if manifest.parent != output_dir:
        raise ValueError("--manifest must be directly inside --output-dir")
    return output_dir, manifest


def _launch(
    executable: pathlib.Path,
    command_arguments: list[str],
    cwd: pathlib.Path | None,
) -> tuple[subprocess.Popen[bytes], model.WindowBounds]:
    process = subprocess.Popen(
        [str(executable), *command_arguments],
        cwd=cwd,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    try:
        return process, processes.wait_for_process_window(process, required_class=focus.NATIVE_FORM_CLASS)
    except BaseException:
        if process.poll() is None:
            process.terminate()
            process.wait(timeout=limits.PROCESS_EXIT_TIMEOUT_SECONDS)
        raise


def _close(process: subprocess.Popen[bytes], handle: int) -> None:
    if process.poll() is None:
        window.close_window(handle)
        _wait_for_exit(process)
    if process.returncode != 0:
        raise RuntimeError(f"native process exited with status {process.returncode}")


def _wait_for_exit(
    process: subprocess.Popen[bytes], timeout: float = limits.PROCESS_EXIT_TIMEOUT_SECONDS
) -> None:
    """Reap only our supervisor on timeout. Its job owns the presentation tree."""
    try:
        process.wait(timeout=timeout)
    except subprocess.TimeoutExpired:
        process.kill()
        process.wait(timeout=limits.PROCESS_EXIT_TIMEOUT_SECONDS)
        raise


def _cleanup(process: subprocess.Popen[bytes], handle: int) -> None:
    primary = sys.exception()
    if process.poll() is not None:
        return
    try:
        try:
            window.close_window(handle)
        except OSError:
            process.terminate()
        _wait_for_exit(process)
    except (OSError, subprocess.SubprocessError) as error:
        if primary is None:
            raise
        raise RuntimeError(f"{primary} / native cleanup: {error}") from error


def require_demo_baseline(value: dict[str, Any]) -> None:
    if value != value_record("demo"):
        raise RuntimeError("Unexpected Patient ID baseline in the fresh demo window")


def _preview_remains(
    layout: str, preview: dict[str, Any], after_escape: dict[str, Any]
) -> bool:
    """Japanese prediction can consume Escape without ending composition."""
    return (layout == "japanese" and after_escape["value"] == preview["value"]
            and after_escape["sha256"] == preview["sha256"])


def _capture_ime_journey(
    executable: pathlib.Path,
    command_arguments: list[str],
    cwd: pathlib.Path | None,
    layout_name: str,
    output_dir: pathlib.Path,
) -> dict[str, Any]:
    layout_spec = IME_LAYOUTS[layout_name]
    journey_dir = output_dir / "cjk"
    journey_dir.mkdir(parents=True, exist_ok=True)
    process, bounds = _launch(executable, command_arguments, cwd)
    try:
        layout, foreground_set = _initial_focus(bounds.handle)
        if layout_name == "japanese" and layout & 0xffff == 0x0411:
            # A session default can predate the window's text service.
            # Switch on the owning thread after the edit has focus.
            activate_layout(bounds.handle, ENGLISH_KLID)
        activated = activate_layout(bounds.handle, layout_spec["klid"])
        ime_before = ime_state(bounds.handle)

        def mode_key(code: int) -> None:
            # IME mode switches are virtual commands without physical keys.
            focus.require_foreground(bounds.handle, reactivate=False)
            keyboard.send_virtual_key(code, key_up=False)
            keyboard.send_virtual_key(code, key_up=True)

        ime_after_on = ime_before
        toggle = ()
        if not ime_before["open"] or layout_name != "japanese":
            mode_key(VK_IME_ON)
            ime_after_on = wait_for_ime(bounds.handle)
            toggle = ("VK_IME_ON",)
        if not ime_after_on["open"]:
            mode_key(VK_KANJI)
            ime_after_on = wait_for_ime(bounds.handle)
            toggle = ("VK_IME_ON", "VK_KANJI")
        if not ime_after_on["context"] or not ime_after_on["open"]:
            raise RuntimeError(
                f"layout {layout_name} did not expose an open installed IME "
                f"(before={ime_before}, after={ime_after_on})"
            )

        # IME_CMODE_NATIVE set without IME_CMODE_KATAKANA means Hiragana.
        if layout_name == "japanese" and (ime_after_on["conversion"] & 3) != 1:
            focus.require_foreground(bounds.handle)
            keyboard.send_virtual_key(abi.VK_CONTROL, key_up=False)
            try:
                send_physical_keys((0x14,), int(activated["active_hkl"], 16))  # VK_CAPITAL
            finally:
                keyboard.send_virtual_key(abi.VK_CONTROL, key_up=True)
            ime_after_on = wait_for_ime(bounds.handle)
            toggle += ("Ctrl+CapsLock",)
        before = capture_state(bounds.handle, "before", journey_dir)
        require_demo_baseline(before["value"])
        ready = ime_state(bounds.handle)
        expected = "demo" + layout_spec["expected_commit"]
        checks: dict[str, bool] = {}

        def deliver(keys: tuple[int, ...], phase: str) -> dict[str, Any]:
            # Do not inject Alt or attach queues between keys of a live
            # composition. The actual focused window owns the whole edit.
            focus.require_foreground(bounds.handle, reactivate=False)
            send_physical_keys(keys, int(activated["active_hkl"], 16))
            try:
                return capture_state(bounds.handle, phase, journey_dir)
            except (OSError, RuntimeError) as error:
                raise RuntimeError(
                    f"IME {phase} observation failed (process exit={process.poll()}, "
                    f"layout={activated}, mode={ime_after_on}): {error}"
                ) from error

        def confirm(**observations: bool) -> None:
            checks.update(observations)
            if not all(observations.values()):
                raise RuntimeError(
                    f"IME contract failed: {checks}, layout={activated}, initial={ime_before}, "
                    f"mode={ime_after_on}, ready={ready}, keys={toggle}, "
                    f"preview_bytes={preedit['value']['utf8_bytes']}, "
                    f"literal_keys={preedit['value']['text'] == before['value']['text'] + layout_spec['keys']}"
                )

        letters = ascii_keys(layout_spec["keys"])
        preedit = deliver(letters, "preedit")
        confirm(preedit_value_unchanged=preedit["value"] == before["value"],
                preedit_pixels_changed=preedit["sha256"] != before["sha256"])
        committed = deliver(tuple(layout_spec["commit_keys"]), "commit")
        confirm(commit_value_exact=committed["value"]["text"] == expected)
        cancel_preedit = deliver(letters, "cancel-preedit")
        confirm(cancel_preedit_pixels_changed=cancel_preedit["sha256"] != committed["sha256"],
                cancel_preedit_value_unchanged=cancel_preedit["value"] == committed["value"])
        # Do not send a second Escape after a completed cancellation, any
        # value change, or even a partial repaint. Preserve the first frame.
        first_escape = deliver((VK_ESCAPE,), "escape")
        pending = _preview_remains(layout_name, cancel_preedit, first_escape)
        canceled = deliver((VK_ESCAPE,), "cancel") if pending else first_escape
        confirm(cancel_pixels_restored=canceled["sha256"] == committed["sha256"],
                cancel_value_unchanged=canceled["value"] == committed["value"])
        evidence: dict[str, Any] = {
            "layout": activated,
            "focus_keyboard_layout": f"0x{layout:016x}",
            "foreground_window_set": foreground_set,
            "ime": {
                "before": ime_before,
                "after_on": ime_after_on,
                "at_delivery": ready,
                "toggle": toggle,
            },
            "keys": layout_spec["keys"],
            "expected_commit": value_record(layout_spec["expected_commit"]),
            "escape_count": 2 if pending else 1,
            "after_first_escape": first_escape,
            "states": {
                "before": before,
                "preedit": preedit,
                "commit": committed,
                "cancel_preedit": cancel_preedit,
                "cancel": canceled,
            },
            "checks": checks,
        }
        # All five observations precede cleanup. Return the target to the
        # U.S. layout used for direct input before tearing down text services.
        # Record both failures independently. A failed layout transition can
        # leave the message pump unable to process the subsequent WM_CLOSE.
        failures = []
        try:
            if layout_name == "japanese":
                evidence["after_off"] = release_japanese_input(bounds.handle, bounds.handle)
            evidence["cleanup_layout"] = activate_layout(bounds.handle, ENGLISH_KLID)
            if layout_name == "japanese":
                restored, probes = read_patient_value(bounds.handle)
                restored_value = value_record(restored)
                evidence["cleanup_uia_probes"] = probes
                evidence["cleanup_value"] = restored_value
                if restored_value != committed["value"]:
                    raise RuntimeError("Keyboard cleanup modified the committed patient value")
        except (OSError, RuntimeError, subprocess.SubprocessError) as error:
            failures.append(f"input deactivation: {error}")
        try:
            _close(process, bounds.handle)
        except (OSError, RuntimeError, subprocess.TimeoutExpired) as error:
            failures.append(f"native exit: {error}")
        if failures:
            return {**evidence, "status": "blocked", "reason": " / ".join(failures)}
        return {**evidence, "status": "passed"}
    finally:
        _cleanup(process, bounds.handle)


def _capture_unicode_fixture(
    executable: pathlib.Path,
    command_arguments: list[str],
    cwd: pathlib.Path | None,
    name: str,
    text: str,
    output_dir: pathlib.Path,
) -> dict[str, Any]:
    fixture_dir = output_dir / name
    fixture_dir.mkdir(parents=True, exist_ok=True)
    encoded, units = keyboard.validate_text(text)
    process, bounds = _launch(executable, command_arguments, cwd)
    try:
        layout, foreground_set = _initial_focus(bounds.handle)
        fixture_layout = activate_layout(bounds.handle, ENGLISH_KLID)
        before = capture_state(bounds.handle, "before", fixture_dir)
        require_demo_baseline(before["value"])
        _, foreground_set, target = focus.focus_window(bounds.handle)
        _require_native_focus(bounds.handle, foreground_set, target)
        keyboard.send_unicode_text(units)
        after = capture_state(bounds.handle, "after", fixture_dir)
        checks = {
            "value_exact": after["value"]["text"] == "demo" + text,
            "pixels_changed": after["sha256"] != before["sha256"],
        }
        if not all(checks.values()):
            raise RuntimeError(f"Unicode fixture contract failed for {name}: {checks}")
        _close(process, bounds.handle)
        return {
            "mechanism": "Win32 SendInput KEYEVENTF_UNICODE",
            "text": value_record(text),
            "focus_keyboard_layout": f"0x{layout:016x}",
            "fixture_keyboard_layout": fixture_layout,
            "foreground_window_set": foreground_set,
            "states": {"before": before, "after": after},
            "checks": checks,
            "utf8_bytes": len(encoded),
            "utf16_units": len(units),
        }
    finally:
        _cleanup(process, bounds.handle)


def _capture(
    command: pathlib.Path,
    command_arguments: list[str],
    cwd: pathlib.Path | None,
    layout_name: str | None,
    output_dir: pathlib.Path,
    manifest: pathlib.Path,
    source_revision: str,
) -> dict[str, Any]:
    output_dir, manifest = _validate_outputs(output_dir, manifest)
    source_revision = _validate_source_revision(source_revision)
    if command.resolve() == manifest:
        raise ValueError("The capture trace cannot overwrite the application")
    output_dir.mkdir(parents=True, exist_ok=True)
    run = CaptureTrace(manifest, source_revision, [str(command), *command_arguments], layout_name)
    with run.stage("launch_checks"):
        executable = _validate_command(command, cwd)
        if sys.platform != "win32":
            raise RuntimeError("native IME capture requires Windows")
        run.command[0] = str(executable)
    with run.stage("input_methods"):
        run.methods = installed_input_methods()

    # The direct fixtures deliberately switch the foreground thread to
    # English. Save the selected IME journey before launching any of them.
    if layout_name is not None:
        with run.stage("ime"):
            try:
                run.journey = _capture_ime_journey(
                    executable, command_arguments, cwd, layout_name, output_dir
                )
            except (OSError, RuntimeError, subprocess.SubprocessError) as error:
                run.journey = {
                    "status": "blocked",
                    "requested_layout": layout_name,
                    "reason": str(error),
                }
    for name, text in UNICODE_FIXTURES.items():
        with run.stage(f"unicode/{name}"):
            run.fixtures[name] = _capture_unicode_fixture(
                executable, command_arguments, cwd, name, text, output_dir
            )
    return run.finish()


def main() -> None:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
    arguments = _parser().parse_args()
    try:
        result = _capture(
            arguments.command,
            arguments.command_arguments,
            arguments.cwd,
            arguments.layout,
            arguments.output_dir,
            arguments.manifest,
            arguments.source_revision,
        )
    except (OSError, RuntimeError, ValueError, subprocess.SubprocessError) as error:
        raise SystemExit(str(error)) from error
    print(json.dumps(result, ensure_ascii=False, indent=2, sort_keys=True))
    if result["status"] != ("unicode_only" if arguments.layout is None else "passed"):
        raise SystemExit(2)


if __name__ == "__main__":
    main()

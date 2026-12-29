"""Compare real IME activation commands against one immutable distribution.

This diagnostic samples the first preview and Return only. A new session
and the complete package contract are required for qualification.
"""
import argparse
import ctypes
import os
import pathlib

import python_native_ime_capture as capture
from native_input.windows import abi, focus, keyboard, queue
from python_native_ime_host import WM_IME_CONTROL


def activate(handle: int, layout: int, method: str) -> None:
    focus.require_foreground(handle, reactivate=False)
    if method == "open":
        # Use the system's default IME window for this text input context.
        imm = ctypes.WinDLL("imm32", use_last_error=True)
        imm.ImmGetDefaultIMEWnd.argtypes = [ctypes.c_void_p]
        imm.ImmGetDefaultIMEWnd.restype = ctypes.c_void_p
        target = imm.ImmGetDefaultIMEWnd(handle)
        if not target:
            raise RuntimeError("Missing default IME window")
        queue.request(target, WM_IME_CONTROL, 0x0006, 1)  # IMC_SETOPENSTATUS
    elif method == "kanji":
        keyboard.send_virtual_key(capture.VK_KANJI, key_up=False)
        keyboard.send_virtual_key(capture.VK_KANJI, key_up=True)
    else:
        modifier, key = {"hiragana": (abi.VK_CONTROL, 0x14), "grave": (abi.VK_MENU, 0xC0)}[method]
        keyboard.send_virtual_key(modifier, key_up=False)
        try:
            capture.send_physical_keys((key,), layout)
        finally:
            keyboard.send_virtual_key(modifier, key_up=True)
    queue.flush_window(handle)


def compare(method: str, switch: bool) -> None:
    if os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted":
        raise RuntimeError("Requires an isolated test session")
    root = pathlib.Path("output/ime/package").resolve()
    folder = root.parent / "activation" / (method + ("-switch" if switch else "-default"))
    folder.mkdir(parents=True)
    fixture = capture.IME_LAYOUTS["japanese"]
    process, bounds = capture._launch(root / "app/metis-app.exe", ["--metis-native-window", "60", "2", "0.2"], root)
    handle = bounds.handle
    try:
        capture._initial_focus(handle)
        if switch:
            capture.activate_layout(handle, capture.ENGLISH_KLID)
        layout = capture.activate_layout(handle, fixture["klid"])
        hkl = int(layout["active_hkl"], 16)
        before = capture.capture_state(handle, "before", folder)
        initial = capture.ime_state(handle)
        if not initial["open"] or method in ("open", "hiragana"):
            activate(handle, hkl, method)
        ready = capture.wait_for_ime(handle)
        print(folder.name, "initial", initial, "ready", ready, flush=True)
        if not ready["open"]:
            raise RuntimeError("No open IME context")
        focus.require_foreground(handle, reactivate=False)
        capture.send_physical_keys(capture.ascii_keys(fixture["keys"]), hkl)
        preview = capture.capture_state(handle, "preedit", folder)
        unchanged = before["value"]["text"] == preview["value"]["text"] == "demo"
        visible = before["sha256"] != preview["sha256"]
        literal = preview["value"]["text"] == "demo" + fixture["keys"]
        print(folder.name, "unchanged", unchanged, "visible", visible, "literal", literal, flush=True)
        if not (visible and unchanged):
            raise RuntimeError("No marked preview")
        focus.require_foreground(handle, reactivate=False)
        capture.send_physical_keys(fixture["commit_keys"], hkl)
        result = capture.capture_state(handle, "commit", folder)
        if result["value"]["text"] != "demoこんにちは":
            raise RuntimeError("Commit mismatch")
        print(folder.name, "verified preview and exact commit", flush=True)
    finally:
        capture._close(process, handle)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("activation", choices=("open", "hiragana", "grave", "kanji"))
    parser.add_argument("layout", choices=("default", "switch"))
    args = parser.parse_args()
    compare(args.activation, args.layout == "switch")

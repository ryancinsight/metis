"""Windows primitives used by the production native IME evidence runner."""

from __future__ import annotations

import base64
import ctypes
import hashlib
import json
import pathlib
import subprocess
import time
from typing import Any

from native_capture.images import files
from native_capture.windows import gdi, window
from native_input.windows import abi, keyboard, queue


MAX_KEYS = 32
MAX_UIA_OUTPUT_BYTES = 16 * 1024
ENGLISH_KLID = "00000409"
KLF_ACTIVATE = 0x00000001
KLF_NOTELLSHELL = 0x00000080
VK_ESCAPE = 0x1B
VK_IME_ON = 0x16
VK_KANJI = 0x19
WM_INPUTLANGCHANGEREQUEST = 0x0050
WM_IME_CONTROL = 0x0283
IMC_GETCONVERSIONMODE = 0x0001
IMC_GETSENTENCEMODE = 0x0003
IMC_GETOPENSTATUS = 0x0005
VK_MENU = 0x12
VK_RETURN = 0x0D
VK_SPACE = 0x20
UIA_TIMEOUT_SECONDS = 5


IME_LAYOUTS: dict[str, dict[str, Any]] = {
    "japanese": {
        "klid": "00000411",
        "keys": "konnichiha",
        "commit_keys": (VK_RETURN,),
        "expected_commit": "こんにちは",
    },
    "chinese-simplified": {
        "klid": "00000804",
        "keys": "nihao",
        "commit_keys": (VK_SPACE, VK_RETURN),
        "expected_commit": "你好",
    },
}

UNICODE_FIXTURES = {
    "cjk-direct": "東京",
    "combining": "e\u0301",
    "emoji": "👩‍🔬",
    "mixed-direction": "ABC אבג 123",
}


def _powershell_script(handle: int) -> str:
    return f"""
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$handle = [IntPtr]{handle}
$scope = [System.Windows.Automation.TreeScope]::Descendants
$trueCondition = [System.Windows.Automation.Condition]::TrueCondition
$root = [System.Windows.Automation.AutomationElement]::FromHandle($handle)
if ($null -eq $root) {{ throw 'UI Automation root is unavailable' }}
$patient = @($root.FindAll($scope, $trueCondition) | Where-Object {{
    $_.Current.ControlType.ProgrammaticName -eq 'ControlType.Edit' -and
    $_.Current.Name -eq 'Patient ID'
}} | Select-Object -First 1)
if ($patient.Count -ne 1) {{ throw 'Patient ID UI Automation edit is unavailable' }}
$valuePattern = $patient[0].GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
$value = $valuePattern.Current.Value
if ($null -eq $value) {{ throw 'Patient ID UI Automation value is null' }}
$valueBase64 = [Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes([string]$value))
[pscustomobject]@{{ schema = 1; value_base64 = $valueBase64 }} |
    ConvertTo-Json -Compress -Depth 3
"""


def _read_patient_value(handle: int) -> str:
    encoded = base64.b64encode(_powershell_script(handle).encode("utf-16-le")).decode("ascii")
    completed = subprocess.run(
        [
            "powershell.exe",
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-EncodedCommand",
            encoded,
        ],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        check=False,
        timeout=UIA_TIMEOUT_SECONDS + 2,
    )
    stdout = completed.stdout.strip()
    stderr = completed.stderr.strip()
    if completed.returncode != 0:
        detail = stderr or stdout or f"PowerShell exited with {completed.returncode}"
        raise RuntimeError(f"UI Automation value read failed: {detail}")
    if not stdout or len(stdout.encode("utf-8")) > MAX_UIA_OUTPUT_BYTES:
        raise RuntimeError("UI Automation value read returned empty or oversized output")
    try:
        result = json.loads(stdout)
    except json.JSONDecodeError as error:
        raise RuntimeError("UI Automation value read returned malformed JSON") from error
    if not isinstance(result, dict) or result.get("schema") != 1:
        raise RuntimeError("UI Automation value read returned an unsupported schema")
    value_base64 = result.get("value_base64")
    if not isinstance(value_base64, str):
        raise RuntimeError("UI Automation value read returned no base64 value")
    try:
        return base64.b64decode(value_base64, validate=True).decode("utf-8")
    except (ValueError, UnicodeDecodeError) as error:
        raise RuntimeError("UI Automation value read returned invalid UTF-8") from error


def installed_input_methods() -> list[dict[str, str]]:
    script = """
$ErrorActionPreference = 'Stop'
$list = @(foreach ($item in (Get-WinUserLanguageList)) {
    [pscustomobject]@{
        language_tag = [string]$item.LanguageTag
        input_method_tips = [string]($item.InputMethodTips -join ',')
    }
})
$list | ConvertTo-Json -Compress -Depth 3
"""
    encoded = base64.b64encode(script.encode("utf-16-le")).decode("ascii")
    completed = subprocess.run(
        [
            "powershell.exe",
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-EncodedCommand",
            encoded,
        ],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        check=False,
        timeout=UIA_TIMEOUT_SECONDS,
    )
    stdout = completed.stdout.strip()
    stderr = completed.stderr.strip()
    if completed.returncode != 0:
        detail = stderr or stdout or f"PowerShell exited with {completed.returncode}"
        raise RuntimeError(f"Windows input-method inventory failed: {detail}")
    if not stdout or len(stdout.encode("utf-8")) > MAX_UIA_OUTPUT_BYTES:
        raise RuntimeError("Windows input-method inventory returned empty or oversized output")
    try:
        value = json.loads(stdout)
    except json.JSONDecodeError as error:
        raise RuntimeError("Windows input-method inventory returned malformed JSON") from error
    if isinstance(value, dict):
        value = [value]
    if not isinstance(value, list) or any(not isinstance(item, dict) for item in value):
        raise RuntimeError("Windows input-method inventory returned an unsupported shape")
    return [
        {
            "language_tag": str(item.get("language_tag", "")),
            "input_method_tips": str(item.get("input_method_tips", "")),
        }
        for item in value
    ]


def ime_state(handle: int) -> dict[str, Any]:
    # A helper process cannot borrow another process's HIMC. Query
    # the target thread's default IME window using scalar messages.
    imm32 = ctypes.WinDLL("imm32", use_last_error=True)
    imm32.ImmGetDefaultIMEWnd.argtypes = [ctypes.c_void_p]
    imm32.ImmGetDefaultIMEWnd.restype = ctypes.c_void_p
    target = imm32.ImmGetDefaultIMEWnd(handle)
    if not target:
        return {"context": False, "open": False, "conversion": None, "sentence": None}
    return {
        "context": True,
        "open": bool(queue.request(target, WM_IME_CONTROL, IMC_GETOPENSTATUS, 0)),
        "conversion": queue.request(target, WM_IME_CONTROL, IMC_GETCONVERSIONMODE, 0),
        "sentence": queue.request(target, WM_IME_CONTROL, IMC_GETSENTENCEMODE, 0),
    }


def wait_for_ime(handle: int) -> dict[str, Any]:
    deadline = time.monotonic() + UIA_TIMEOUT_SECONDS
    while True:
        state = ime_state(handle)
        if state["open"] or time.monotonic() >= deadline:
            return state
        time.sleep(0.05)


def _ime_layout(layout: int) -> bool:
    imm32 = ctypes.WinDLL("imm32", use_last_error=True)
    imm32.ImmIsIME.argtypes = [ctypes.c_void_p]
    imm32.ImmIsIME.restype = ctypes.c_int
    return bool(imm32.ImmIsIME(layout))


def _loaded_layout(language: int) -> int | None:
    # The bare Japanese keyboard shares a language ID with the installed
    # Japanese IME. Preserve the full input locale identifier of the IME.
    user32 = ctypes.WinDLL("user32", use_last_error=True)
    user32.GetKeyboardLayoutList.argtypes = [ctypes.c_int, ctypes.POINTER(ctypes.c_void_p)]
    user32.GetKeyboardLayoutList.restype = ctypes.c_int
    count = user32.GetKeyboardLayoutList(0, None)
    if count <= 0:
        raise ctypes.WinError(ctypes.get_last_error())
    layouts = (ctypes.c_void_p * count)()
    copied = user32.GetKeyboardLayoutList(count, layouts)
    if copied <= 0:
        raise ctypes.WinError(ctypes.get_last_error())
    candidates = [hkl for hkl in layouts[:copied] if hkl and hkl & 0xFFFF == language]
    return next((hkl for hkl in candidates if _ime_layout(hkl)),
                candidates[0] if candidates else None)


def activate_layout(handle: int, klid: str) -> dict[str, Any]:
    user32 = ctypes.windll.user32
    user32.GetWindowThreadProcessId.argtypes = [
        ctypes.c_void_p,
        ctypes.POINTER(ctypes.c_uint32),
    ]
    user32.GetWindowThreadProcessId.restype = ctypes.c_uint32
    user32.LoadKeyboardLayoutW.argtypes = [ctypes.c_wchar_p, ctypes.c_uint32]
    user32.LoadKeyboardLayoutW.restype = ctypes.c_void_p
    user32.GetKeyboardLayout.argtypes = [ctypes.c_uint32]
    user32.GetKeyboardLayout.restype = ctypes.c_void_p

    process_id = ctypes.c_uint32()
    target_thread = user32.GetWindowThreadProcessId(handle, ctypes.byref(process_id))
    if target_thread == 0:
        raise ctypes.WinError()
    previous_layout = int(user32.GetKeyboardLayout(target_thread) or 0)
    language = int(klid, 16) & 0xFFFF
    layout = _loaded_layout(language) or user32.LoadKeyboardLayoutW(klid, KLF_ACTIVATE | KLF_NOTELLSHELL)
    if not layout:
        raise ctypes.WinError()
    # ActivateKeyboardLayout affects only its calling thread. The form
    # must accept the language change on its own message pump.
    if previous_layout != layout:
        queue.request(handle, WM_INPUTLANGCHANGEREQUEST, 0, layout)
    deadline = time.monotonic() + UIA_TIMEOUT_SECONDS
    while True:
        active_layout = int(user32.GetKeyboardLayout(target_thread) or 0)
        if active_layout & 0xFFFF == language:
            break
        if time.monotonic() >= deadline:
            raise RuntimeError(f"requested {klid}, observed keyboard layout {active_layout:#x}")
        time.sleep(0.05)
    return {
        "klid": klid,
        "ime_layout": _ime_layout(active_layout),
        "hkl": f"0x{int(layout):016x}",
        "previous_hkl": f"0x{previous_layout:016x}",
        "active_hkl": f"0x{active_layout:016x}",
        "target_thread": target_thread,
    }


def send_physical_keys(keys: tuple[int, ...], layout: int) -> None:
    if not keys or len(keys) > MAX_KEYS:
        raise ValueError(f"physical key sequence must contain 1..{MAX_KEYS} keys")
    map_key = ctypes.windll.user32.MapVirtualKeyExW
    map_key.argtypes = [ctypes.c_uint, ctypes.c_uint, ctypes.c_void_p]
    map_key.restype = ctypes.c_uint
    for virtual_key in keys:
        if not 0 < virtual_key <= 0xFF:
            raise ValueError(f"virtual key is outside the Win32 byte range: {virtual_key}")
        scan = map_key(virtual_key, 0, layout)  # MAPVK_VK_TO_VSC
        for released in (False, True):
            keyboard.send_key_input(keyboard.scan_input(scan, key_up=released))


def release_foreground_lock() -> None:
    user32 = ctypes.windll.user32
    user32.keybd_event.argtypes = [
        ctypes.c_ubyte,
        ctypes.c_ubyte,
        ctypes.c_uint32,
        ctypes.c_size_t,
    ]
    user32.keybd_event.restype = None
    user32.keybd_event(VK_MENU, 0, 0, 0)
    user32.keybd_event(VK_MENU, 0, abi.KEYEVENTF_KEYUP, 0)


def focus_native_window(handle: int) -> tuple[int, bool]:
    user32 = ctypes.windll.user32
    kernel32 = ctypes.windll.kernel32
    user32.GetForegroundWindow.restype = ctypes.c_void_p
    user32.GetWindowThreadProcessId.argtypes = [
        ctypes.c_void_p,
        ctypes.POINTER(ctypes.c_uint32),
    ]
    user32.GetWindowThreadProcessId.restype = ctypes.c_uint32
    user32.AttachThreadInput.argtypes = [ctypes.c_uint32, ctypes.c_uint32, ctypes.c_bool]
    user32.AttachThreadInput.restype = ctypes.c_bool
    user32.SetForegroundWindow.argtypes = [ctypes.c_void_p]
    user32.SetForegroundWindow.restype = ctypes.c_bool
    user32.SetActiveWindow.argtypes = [ctypes.c_void_p]
    user32.SetActiveWindow.restype = ctypes.c_void_p
    user32.BringWindowToTop.argtypes = [ctypes.c_void_p]
    user32.BringWindowToTop.restype = ctypes.c_bool
    user32.SetFocus.argtypes = [ctypes.c_void_p]
    user32.SetFocus.restype = ctypes.c_void_p
    user32.GetKeyboardLayout.argtypes = [ctypes.c_uint32]
    user32.GetKeyboardLayout.restype = ctypes.c_void_p
    kernel32.GetCurrentThreadId.restype = ctypes.c_uint32

    target_thread = user32.GetWindowThreadProcessId(handle, None)
    if target_thread == 0:
        raise ctypes.WinError()
    foreground = int(user32.GetForegroundWindow() or 0)
    if foreground == handle:
        # An Alt tap can commit marked text or dismiss a candidate window.
        return int(user32.GetKeyboardLayout(target_thread) or 0), True
    foreground_thread = user32.GetWindowThreadProcessId(foreground, None) if foreground else 0
    current_thread = kernel32.GetCurrentThreadId()
    release_foreground_lock()
    attached = foreground_thread not in (0, current_thread) and bool(
        user32.AttachThreadInput(current_thread, foreground_thread, True)
    )
    try:
        user32.BringWindowToTop(handle)
        user32.SetActiveWindow(handle)
        user32.SetForegroundWindow(handle)
        user32.SetFocus(handle)
        # The Alt tap releases the foreground lock, but Windows can leave the
        # target queue's menu modifier logically down across the attachment.
        # Repeat a complete tap on the target queue before delivering text.
        keyboard.send_virtual_key(VK_MENU, key_up=False)
        keyboard.send_virtual_key(VK_MENU, key_up=True)
    finally:
        if attached and not user32.AttachThreadInput(current_thread, foreground_thread, False):
            raise ctypes.WinError()
    active = int(user32.GetForegroundWindow() or 0)
    return int(user32.GetKeyboardLayout(target_thread) or 0), active == handle


def ascii_keys(value: str) -> tuple[int, ...]:
    keys = tuple(ord(character.upper()) for character in value)
    if any(key < ord("A") or key > ord("Z") for key in keys):
        raise ValueError("IME fixture keys must be ASCII letters")
    return keys


def value_record(value: str) -> dict[str, Any]:
    encoded = value.encode("utf-8")
    return {
        "text": value,
        "utf8_bytes": len(encoded),
        "sha256": hashlib.sha256(encoded).hexdigest(),
    }


def capture_state(handle: int, name: str, output_dir: pathlib.Path) -> dict[str, Any]:
    queue.flush_window(handle)
    # SendInput may still be in the application pump when WM_NULL returns.
    # Read the UIA state before capturing its corresponding painted frame.
    value = _read_patient_value(handle)
    queue.flush_window(handle)
    observation = window.window_observation(handle)
    pixels = gdi.capture_window(observation.bounds)
    image = output_dir / f"{name}.png"
    digest = files.write_capture(image, observation.bounds, pixels)
    return {
        "image": image.as_posix(),
        "sha256": digest,
        "window": {
            "outer": [observation.bounds.width, observation.bounds.height],
            "client": [observation.client_width, observation.client_height],
            "dpi": observation.dpi,
        },
        "value": value_record(value),
    }

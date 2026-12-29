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

from native_capture import limits
from native_capture.images import files
from native_capture.windows import gdi, window
from native_input.windows import focus, keyboard, queue


MAX_KEYS = 32
MAX_UIA_OUTPUT_BYTES = 16 * 1024
ENGLISH_KLID = "00000409"
KLF_ACTIVATE = 0x00000001
KLF_NOTELLSHELL = 0x00000080
VK_ESCAPE = 0x1B
VK_IME_ON = 0x16
VK_IME_OFF = 0x1A
VK_KANJI = 0x19
WM_INPUTLANGCHANGEREQUEST = 0x0050
WM_IME_CONTROL = 0x0283
IMC_GETCONVERSIONMODE = 0x0001
IMC_GETSENTENCEMODE = 0x0003
IMC_GETOPENSTATUS = 0x0005
VK_RETURN = 0x0D
VK_SPACE = 0x20
UIA_TIMEOUT_SECONDS = 5


IME_LAYOUTS: dict[str, dict[str, Any]] = {
    "japanese": {
        "klid": "00000411",
        # こ + ん + に + ち + は. The syllabic ん consumes both n keys.
        "keys": "konnnichiha",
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


def _powershell_script(handle: int) -> str:
    return f"""
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$handle = [IntPtr]{handle}
$scope = [System.Windows.Automation.TreeScope]::Descendants
$trueCondition = [System.Windows.Automation.Condition]::TrueCondition
# A visible form may precede publication of its first accessibility tree.
# Reacquire the root on an empty result. Never retry an ambiguous target,
# an actual value or any keyboard action.
$clock = [Diagnostics.Stopwatch]::StartNew()
$budget = {UIA_TIMEOUT_SECONDS} * [Diagnostics.Stopwatch]::Frequency
$probes = 0
while ($clock.ElapsedTicks -lt $budget) {{
    $probes++
    $root = [System.Windows.Automation.AutomationElement]::FromHandle($handle)
    if ($null -eq $root) {{ throw 'UI Automation root is unavailable' }}
    $patient = @($root.FindAll($scope, $trueCondition) | Where-Object {{
        $_.Current.ControlType.ProgrammaticName -eq 'ControlType.Edit' -and
        $_.Current.Name -ceq 'Patient ID'
    }})
    if ($patient.Count -gt 1) {{ throw "Ambiguous Patient ID edits: $($patient.Count)" }}
    if ($patient.Count -eq 1) {{ break }}
    $left = [Math]::Floor(($budget - $clock.ElapsedTicks) * 1000 / [Diagnostics.Stopwatch]::Frequency)
    if ($left -lt 1) {{ break }}
    Start-Sleep -Milliseconds ([Math]::Min($left, [double]{limits.EVENT_WAIT_MILLISECONDS}))
}}
if ($patient.Count -ne 1) {{ throw "Patient ID edit unavailable after $probes probes" }}
$valuePattern = $patient[0].GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
$value = $valuePattern.Current.Value
if ($clock.ElapsedTicks -gt $budget) {{ throw 'Patient ID read exceeded the UI Automation deadline' }}
if ($null -eq $value) {{ throw 'Patient ID UI Automation value is null' }}
$valueBase64 = [Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes([string]$value))
[pscustomobject]@{{ schema = 1; value_base64 = $valueBase64; probes = $probes }} |
    ConvertTo-Json -Compress -Depth 3
"""


def read_patient_value(handle: int) -> tuple[str, int]:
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
    return decode_patient_read(stdout)


def decode_patient_read(stdout: str) -> tuple[str, int]:
    if not stdout or len(stdout.encode("utf-8")) > MAX_UIA_OUTPUT_BYTES:
        raise RuntimeError("UI Automation value read returned empty or oversized output")
    try:
        result = json.loads(stdout)
    except json.JSONDecodeError as error:
        raise RuntimeError("UI Automation value read returned malformed JSON") from error
    if not isinstance(result, dict) or result.get("schema") != 1:
        raise RuntimeError("UI Automation value read returned an unsupported schema")
    probes = result.get("probes")
    if type(probes) is not int or probes < 1:
        raise RuntimeError("UI Automation value read returned an invalid probe count")
    value_base64 = result.get("value_base64")
    if not isinstance(value_base64, str):
        raise RuntimeError("UI Automation value read returned no base64 value")
    try:
        return base64.b64decode(value_base64, validate=True).decode("utf-8"), probes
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


def ime_state(handle: int, *, deadline_ns: int | None = None) -> dict[str, Any]:
    # A helper process cannot borrow another process's HIMC. Query
    # the target thread's default IME window using scalar messages.
    imm32 = ctypes.WinDLL("imm32", use_last_error=True)
    imm32.ImmGetDefaultIMEWnd.argtypes = [ctypes.c_void_p]
    imm32.ImmGetDefaultIMEWnd.restype = ctypes.c_void_p
    target = imm32.ImmGetDefaultIMEWnd(handle)
    if not target:
        return {"context": False, "open": False, "conversion": None, "sentence": None}

    def query(command: int) -> int:
        budget = (queue.INPUT_FLUSH_TIMEOUT_MILLISECONDS if deadline_ns is None else
                  queue.probe_budget(deadline_ns - time.monotonic_ns()))
        if not budget:
            raise TimeoutError(f"IME mode deadline expired before command {command:#x}")
        return queue.request(target, WM_IME_CONTROL, command, 0, timeout_ms=budget)

    return {
        "context": True,
        "open": bool(query(IMC_GETOPENSTATUS)),
        "conversion": query(IMC_GETCONVERSIONMODE),
        "sentence": query(IMC_GETSENTENCEMODE),
    }


def wait_for_ime(handle: int, *, opened: bool = True) -> dict[str, Any]:
    # On first use the installed input processor can still be starting
    # after the target HKL is active. Probe the owner and observe the IME
    # within one deadline instead of failing before the mode wait starts.
    deadline = time.monotonic_ns() + UIA_TIMEOUT_SECONDS * 1_000_000_000
    timeouts = 0
    while True:
        timeouts += queue.wait_for_window(handle, deadline, "IME mode")
        state = ime_state(handle, deadline_ns=deadline)
        state["readiness_timeouts"] = timeouts
        remaining = deadline - time.monotonic_ns()
        if remaining < 0:
            raise TimeoutError(f"IME mode response arrived after deadline: {state}")
        if state["open"] == opened:
            return state
        time.sleep(min(0.05, remaining / 1_000_000_000))
        if not queue.probe_budget(deadline - time.monotonic_ns()):
            return state


def release_japanese_input(root: int, editor: int) -> dict[str, Any]:
    """End Hiragana mode on the still-focused editor before a layout change."""
    focus.require_foreground(root, reactivate=False)
    prior = ime_state(editor)
    if not prior["context"]:
        raise RuntimeError("Lost Japanese input context before deactivation")
    keyboard_type = ctypes.windll.user32.GetKeyboardType(0)
    method = "already closed"
    if prior["open"]:
        focus.require_foreground(root, reactivate=False)
        if keyboard_type == 4:
            method = "Alt+Backquote"
            keyboard.toggle_japanese_on_english_keyboard()
        else:
            method = "VK_IME_OFF"
            keyboard.send_virtual_key(VK_IME_OFF, key_up=False)
            keyboard.send_virtual_key(VK_IME_OFF, key_up=True)
    state = wait_for_ime(editor, opened=False)
    state.update(keyboard_type=keyboard_type, method=method)
    if not state["context"] or state["open"]:
        raise RuntimeError(f"Japanese input did not leave composition mode: {state}")
    return state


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


def layout_confirmed(language: int, requested: int, observed: int) -> bool:
    """A matching LANGID alone cannot distinguish two input profiles."""
    if not requested or requested & 0xffff != language:
        raise ValueError(f"Wrong keyboard layout {requested:#x} for language {language:#x}")
    return observed == requested


def activate_layout(handle: int, klid: str) -> dict[str, Any]:
    user32 = ctypes.WinDLL("user32", use_last_error=True)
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
        raise ctypes.WinError(ctypes.get_last_error())
    previous_layout = int(user32.GetKeyboardLayout(target_thread) or 0)
    language = int(klid, 16) & 0xFFFF
    layout = _loaded_layout(language) or user32.LoadKeyboardLayoutW(klid, KLF_ACTIVATE | KLF_NOTELLSHELL)
    if not layout:
        raise ctypes.WinError(ctypes.get_last_error())
    # WM_INPUTLANGCHANGEREQUEST is posted to the focused window. Delivery
    # can succeed even if the control rejects the change. Only the owning
    # thread's observed HKL confirms that the switch actually happened.
    if not layout_confirmed(language, layout, previous_layout):
        user32.PostMessageW.argtypes = [
            ctypes.c_void_p, ctypes.c_uint, ctypes.c_size_t, ctypes.c_ssize_t,
        ]
        user32.PostMessageW.restype = ctypes.c_int
        if not user32.PostMessageW(handle, WM_INPUTLANGCHANGEREQUEST, 0, layout):
            raise ctypes.WinError(ctypes.get_last_error())
    # HKL changes while the window is processing the request. Require
    # responsiveness as well as that handle before querying IME mode.
    # Only a read-only WM_NULL may be repeated. Never replay a layout
    # change or a key. Charge every probe to one activation deadline.
    deadline = time.monotonic_ns() + UIA_TIMEOUT_SECONDS * 1_000_000_000
    timeouts = 0
    while True:
        active_layout = int(user32.GetKeyboardLayout(target_thread) or 0)
        budget = queue.probe_budget(deadline - time.monotonic_ns())
        if not budget:
            raise RuntimeError(f"layout {klid} ({layout:#x}) not ready, observed {active_layout:#x}, "
                               f"{timeouts} window probe timeouts")
        if not layout_confirmed(language, layout, active_layout):
            time.sleep(min(0.05, budget / 1000))
            continue
        timeouts += queue.wait_for_window(handle, deadline, f"keyboard layout {klid}")
        active_layout = int(user32.GetKeyboardLayout(target_thread) or 0)
        if time.monotonic_ns() <= deadline and layout_confirmed(language, layout, active_layout):
            break
    return {
        "klid": klid,
        "readiness_timeouts": timeouts,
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
    value, probes = read_patient_value(handle)
    queue.flush_window(handle)
    observation = window.window_observation(handle)
    pixels = gdi.capture_window(observation.bounds)
    image = output_dir / f"{name}.png"
    digest = files.write_capture(image, observation.bounds, pixels)
    return {
        "image": image.as_posix(),
        "sha256": digest,
        "window": {
            "class": focus.window_class(handle),
            "uia_probes": probes,
            "outer": [observation.bounds.width, observation.bounds.height],
            "client": [observation.client_width, observation.client_height],
            "dpi": observation.dpi,
        },
        "value": value_record(value),
    }

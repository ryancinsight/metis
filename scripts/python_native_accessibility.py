"""Exercise the production Windows UI Automation surface of metis-app."""

from __future__ import annotations

import argparse
import base64
import hashlib
import json
import pathlib
import re
import subprocess
import sys
from typing import Any

from native_capture import limits, model
from native_capture.images import files
from native_capture.windows import gdi, processes, window
from native_input.windows import focus, keyboard, queue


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


def _powershell_script(handle: int, value: str, surface: str = "native") -> str:
    if surface not in {"native", "webview2"}:
        raise ValueError(f"unsupported accessibility surface: {surface!r}")
    encoded_value = base64.b64encode(value.encode("utf-8")).decode("ascii")
    return f"""
$ErrorActionPreference = 'Stop'
$clock = [Diagnostics.Stopwatch]::StartNew()
$phases = [ordered]@{{}}
function Start-Phase([string] $name) {{
    $ms = $clock.ElapsedMilliseconds
    $phases[$name] = $ms
    [Console]::Error.WriteLine("METIS-UIA $name $ms")
}}
Start-Phase 'load'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$handle = [IntPtr]{handle}
$requested = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('{encoded_value}'))
$surface = '{surface}'
$scope = [System.Windows.Automation.TreeScope]::Descendants
$trueCondition = [System.Windows.Automation.Condition]::TrueCondition

# Cache only properties for elements returned by this FindAll. Request
# the raw view to preserve every descendant. Full references keep action
# patterns live. The next retrieval builds a fresh observation.
$cache = [System.Windows.Automation.CacheRequest]::new()
$cache.TreeScope = [System.Windows.Automation.TreeScope]::Element
$cache.TreeFilter = [System.Windows.Automation.Automation]::RawViewCondition
$cache.AutomationElementMode = [System.Windows.Automation.AutomationElementMode]::Full
$cache.Add([System.Windows.Automation.AutomationElement]::NameProperty)
$cache.Add([System.Windows.Automation.AutomationElement]::AutomationIdProperty)
$cache.Add([System.Windows.Automation.AutomationElement]::ControlTypeProperty)
$cache.Add([System.Windows.Automation.AutomationElement]::IsEnabledProperty)
$cache.Add([System.Windows.Automation.AutomationElement]::IsKeyboardFocusableProperty)

function Get-Nodes([System.Windows.Automation.AutomationElement] $root) {{
    $cache.Push()
    try {{ @($root.FindAll($scope, $trueCondition)) }}
    finally {{ $cache.Pop() }}
}}

function Get-Patient([System.Windows.Automation.AutomationElement[]] $nodes) {{
    if ($surface -eq 'webview2') {{
        $nodes | Where-Object {{
            $_.Cached.AutomationId -eq 'patient-id' -and
            $_.Cached.ControlType.ProgrammaticName -eq 'ControlType.Edit'
        }} | Select-Object -First 1
        return
    }}
    $nodes | Where-Object {{
        $_.Cached.ControlType.ProgrammaticName -eq 'ControlType.Edit' -and
        $_.Cached.Name -eq 'Patient ID'
    }} | Select-Object -First 1
}}

function Get-Submit([System.Windows.Automation.AutomationElement[]] $nodes) {{
    if ($surface -eq 'webview2') {{
        $nodes | Where-Object {{
            $_.Cached.ControlType.ProgrammaticName -eq 'ControlType.Button' -and
            $_.Cached.Name -eq 'Submit calculation'
        }} | Select-Object -First 1
        return
    }}
    $nodes | Where-Object {{
        $_.Cached.ControlType.ProgrammaticName -eq 'ControlType.Button' -and
        $_.Cached.Name -like '*SUBMIT CALCULATION*'
    }} | Select-Object -First 1
}}

function Get-Status([System.Windows.Automation.AutomationElement[]] $nodes) {{
    if ($surface -eq 'webview2') {{
        $nodes | Where-Object {{
            $_.Cached.AutomationId -eq 'result' -and
            $_.Cached.ControlType.ProgrammaticName -eq 'ControlType.StatusBar'
        }} | Select-Object -First 1
        return
    }}
    $nodes | Where-Object {{
        $_.Cached.ControlType.ProgrammaticName -eq 'ControlType.Group' -and
        $_.Cached.Name -like 'Backend Calculation Output*'
    }} | Select-Object -First 1
}}

function Get-TreeRecord([System.Windows.Automation.AutomationElement[]] $nodes) {{
    $records = @($nodes | Where-Object {{ $_.Cached.Name -or $_.Cached.AutomationId }} | ForEach-Object {{
        [pscustomobject]@{{
            role = $_.Cached.ControlType.ProgrammaticName
            name = $_.Cached.Name
            automation_id = $_.Cached.AutomationId
            enabled = $_.Cached.IsEnabled
            keyboard_focusable = $_.Cached.IsKeyboardFocusable
        }}
    }})
    if ($records.Count -eq 0 -or $records.Count -gt 256) {{ throw 'bounded UI Automation tree is empty or oversized' }}
    $records
}}

function Get-StatusText([System.Windows.Automation.AutomationElement] $statusNode) {{
    if ($surface -eq 'webview2') {{
        $text = Get-Nodes $statusNode | Where-Object {{
            $_.Cached.ControlType.ProgrammaticName -eq 'ControlType.Text' -and
            $_.Cached.Name
        }} | Select-Object -First 1
        if ($null -ne $text) {{ return [string]$text.Cached.Name }}
    }}
    return [string]$statusNode.Cached.Name
}}

Start-Phase 'discovery'
$patient = $null
$submit = $null
$discoveryDeadline = $clock.Elapsed.TotalSeconds + {UIA_TIMEOUT_SECONDS}
do {{
    $root = [System.Windows.Automation.AutomationElement]::FromHandle($handle)
    if ($null -ne $root) {{
        $nodes = @(Get-Nodes $root)
        $patient = Get-Patient $nodes
        $submit = Get-Submit $nodes
    }}
    if ($null -ne $patient -and $null -ne $submit) {{ break }}
    Start-Sleep -Milliseconds {UIA_POLL_MILLISECONDS}
}} while ($clock.Elapsed.TotalSeconds -lt $discoveryDeadline)
if ($null -eq $patient -or $null -eq $submit) {{ throw 'required UI Automation controls are missing' }}
$tree = @(Get-TreeRecord $nodes)
Start-Phase 'edit'
$valuePattern = $patient.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
$invokePattern = $submit.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern)
$before = $valuePattern.Current.Value
$patient.SetFocus()
$valuePattern.SetValue($requested)
$deadline = $clock.Elapsed.TotalSeconds + {UIA_TIMEOUT_SECONDS}
$after = $null
do {{
    $root = [System.Windows.Automation.AutomationElement]::FromHandle($handle)
    $patient = Get-Patient @(Get-Nodes $root)
    if ($null -ne $patient) {{ $after = $patient.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).Current.Value }}
    $applied = [string]::Equals($after, $requested, [StringComparison]::Ordinal)
    if ($applied) {{ break }}
    Start-Sleep -Milliseconds {UIA_POLL_MILLISECONDS}
}} while ($clock.Elapsed.TotalSeconds -lt $deadline)
if (-not $applied) {{ throw 'UI Automation SetValue did not apply the requested value' }}
Start-Phase 'submit'
$invokePattern.Invoke()
Start-Phase 'result'
$status = $null
do {{
    $root = [System.Windows.Automation.AutomationElement]::FromHandle($handle)
    $statusNode = Get-Status @(Get-Nodes $root)
    if ($null -ne $statusNode) {{ $status = Get-StatusText $statusNode }}
    if ($surface -eq 'webview2') {{
        if ($status -and $status -notlike 'No calculation submitted.' -and $status -notlike 'Submitting*') {{ break }}
    }} elseif ($status -and $status -notlike '*Awaiting Backend Calculation*') {{ break }}
    Start-Sleep -Milliseconds {UIA_POLL_MILLISECONDS}
}} while ($clock.Elapsed.TotalSeconds -lt $deadline)
if ($surface -eq 'webview2') {{
    if (-not $status -or $status -like 'No calculation submitted.' -or $status -like 'Submitting*') {{ throw 'UI Automation submit did not produce a WebView2 result' }}
}} elseif (-not $status -or $status -like '*Awaiting Backend Calculation*') {{ throw 'UI Automation submit did not produce a backend result' }}
Start-Phase 'complete'
[pscustomobject]@{{
    schema = 1
    phase_starts_ms = $phases
    surface = $surface
    controls = [pscustomobject]@{{
        patient = [pscustomobject]@{{ role = $patient.Cached.ControlType.ProgrammaticName; name = $patient.Cached.Name }}
        submit = [pscustomobject]@{{ role = $submit.Cached.ControlType.ProgrammaticName; name = $submit.Cached.Name }}
    }}
    tree = [pscustomobject]@{{ named_count = $tree.Count; nodes = $tree }}
    value = [pscustomobject]@{{ before = $before; after = $after; action = 'ValuePattern.SetValue' }}
    submit_action = 'InvokePattern.Invoke'
    status = $status
}} | ConvertTo-Json -Compress -Depth 8
"""


def _prepare_surface(handle: int, surface: str) -> int:
    if surface == "native":
        return 0
    if surface != "webview2":
        raise ValueError(f"unsupported accessibility surface: {surface!r}")
    focus.focus_window(handle)
    for _ in range(WEBVIEW2_FOCUS_PRIMER_TABS):
        keyboard.send_virtual_key(0x09, key_up=False)
        keyboard.send_virtual_key(0x09, key_up=True)
        queue.flush_window(handle)
    return WEBVIEW2_FOCUS_PRIMER_TABS


def _last_phase(stderr: bytes | str | None) -> str:
    """Report only probe-generated markers, even if the last line is partial."""
    text = stderr.decode("ascii", "replace") if isinstance(stderr, bytes) else stderr or ""
    for line in reversed(text.splitlines()):
        match = re.fullmatch(r"METIS-UIA ([a-z]+) ([0-9]{1,5})", line)
        if match and match[1] in UIA_PHASES:
            return f"{match[1]} at {match[2]} ms"
    return "process startup"


def _timeout_message(error: subprocess.TimeoutExpired) -> str:
    # TimeoutExpired.__str__ includes argv and the encoded patient value.
    return (f"Windows UI Automation timed out after {error.timeout} s. "
            f"Last phase was {_last_phase(error.stderr)}.")


def _run_uia(handle: int, value: str, surface: str = "native") -> dict[str, Any]:
    script = _powershell_script(handle, value, surface)
    encoded = base64.b64encode(script.encode("utf-16-le")).decode("ascii")
    try:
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
            check=False,
            timeout=UIA_PROCESS_SECONDS,
        )
    except subprocess.TimeoutExpired as error:
        raise RuntimeError(_timeout_message(error)) from None
    stdout = completed.stdout.strip()
    stderr = completed.stderr.strip()
    if completed.returncode != 0:
        detail = stderr or stdout or f"PowerShell exited with {completed.returncode}"
        raise RuntimeError(f"Windows UI Automation probe failed: {detail}")
    return _parse_trace(stdout)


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


def _capture(
    command: pathlib.Path,
    command_arguments: list[str],
    cwd: pathlib.Path | None,
    value: str,
    surface: str,
    initial_output: pathlib.Path,
    output: pathlib.Path,
    manifest: pathlib.Path,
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
        initial_observation = window.window_observation(bounds.handle)
        initial_pixels = gdi.capture_window(initial_observation.bounds)
        initial_digest = files.write_capture(
            initial_output, initial_observation.bounds, initial_pixels
        )
        focus_primer_tabs = _prepare_surface(bounds.handle, surface)
        trace = _run_uia(bounds.handle, value, surface)
        after_observation = window.window_observation(bounds.handle)
        after_pixels = gdi.capture_window(after_observation.bounds)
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
            },
            "value_sha256": hashlib.sha256(value.encode("utf-8")).hexdigest(),
            "surface": surface,
            "focus_primer_tabs": focus_primer_tabs,
            "initial": {"image": initial_output.as_posix(), "sha256": initial_digest},
            "after": {"image": output.as_posix(), "sha256": after_digest},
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
        )
    except (OSError, RuntimeError, ValueError, subprocess.SubprocessError) as error:
        raise SystemExit(str(error)) from error
    print(json.dumps(result, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()

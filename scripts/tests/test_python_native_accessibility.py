"""Value-semantic contracts for the Windows UI Automation journey."""

from __future__ import annotations

import base64
import json
import pathlib
import subprocess
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
import python_native_accessibility as capture


class NativeAccessibilityTests(unittest.TestCase):
    def test_value_validation_rejects_empty_controls_and_overflow(self) -> None:
        with self.assertRaisesRegex(ValueError, "must not be empty"):
            capture._validate_value("")
        with self.assertRaisesRegex(ValueError, "control character"):
            capture._validate_value("patient\n")
        with self.assertRaisesRegex(ValueError, "128-byte bound"):
            capture._validate_value("界" * 43)

    def test_parser_preserves_arguments_and_distinct_outputs(self) -> None:
        parsed = capture._parser().parse_args(
            [
                "--command",
                "metis-app.exe",
                "--argument=--metis-native-window",
                "--argument",
                "60",
                "--surface",
                "webview2",
                "--patient-value",
                "UIA-PATIENT",
                "--initial-output",
                "before.png",
                "--output",
                "after.png",
                "--manifest",
                "trace.json",
            ]
        )
        self.assertEqual(parsed.command_arguments, ["--metis-native-window", "60"])
        self.assertEqual(parsed.surface, "webview2")
        self.assertEqual(parsed.patient_value, "UIA-PATIENT")
        self.assertEqual(parsed.initial_output, pathlib.Path("before.png"))
        self.assertEqual(parsed.output, pathlib.Path("after.png"))
        self.assertEqual(parsed.manifest, pathlib.Path("trace.json"))

    def test_script_contains_real_uia_actions_and_bounded_tree(self) -> None:
        script = capture._powershell_script(42, "UIA-PATIENT")
        self.assertIn("AutomationElement]::FromHandle", script)
        self.assertIn("ValuePattern]::Pattern", script)
        self.assertIn("ValuePattern.SetValue", script)
        self.assertIn("InvokePattern]::Pattern", script)
        self.assertIn("InvokePattern.Invoke", script)
        self.assertIn("records.Count -gt 256", script)

    def test_webview2_script_targets_real_dom_controls_and_live_status(self) -> None:
        script = capture._powershell_script(42, "UIA-PATIENT", "webview2")
        self.assertIn("AutomationId -eq 'patient-id'", script)
        self.assertIn("Name -eq 'Submit calculation'", script)
        self.assertIn("AutomationId -eq 'result'", script)
        self.assertIn("ControlType.Text", script)
        self.assertIn("surface = $surface", script)

    def test_cache_applies_to_one_observation_and_actions_stay_live(self) -> None:
        for surface in ("native", "webview2"):
            with self.subTest(surface=surface):
                script = capture._powershell_script(42, "UIA-PATIENT", surface)
                self.assertIn("CacheRequest]::new()", script)
                self.assertIn("AutomationElementMode]::Full", script)
                self.assertIn("Automation]::RawViewCondition", script)
                self.assertLess(script.index("$cache.Push()"), script.index("$root.FindAll"))
                self.assertLess(script.index("$root.FindAll"), script.index("$cache.Pop()"))
                for prop in ("Name", "AutomationId", "ControlType", "IsEnabled", "IsKeyboardFocusable"):
                    self.assertIn(f"AutomationElement]::{prop}Property", script)
                    self.assertIn(f".Cached.{prop}", script)
                self.assertIn("$patient = Get-Patient $nodes", script)
                self.assertIn("$submit = Get-Submit $nodes", script)
                self.assertIn("$tree = @(Get-TreeRecord $nodes)", script)
                edit = script.index("$valuePattern.SetValue($requested)")
                submit = script.index("$invokePattern.Invoke()")
                self.assertIn("Get-Nodes $root", script[edit:submit])
                self.assertIn(".Current.Value", script[edit:submit])
                self.assertIn("[string]::Equals($after, $requested, [StringComparison]::Ordinal)", script[edit:submit])
                self.assertIn("if (-not $applied)", script[edit:submit])
                self.assertIn("Get-Nodes $root", script[submit:])
                self.assertNotIn(".Cached.Value", script)

    def test_timeout_reports_only_known_timing_markers(self) -> None:
        for stderr in (b"METIS-UIA load 0\r\nMETIS-UIA edit 670\r\nother data",
                       "METIS-UIA edit 670\nMETIS-UIA unknown 52"):
            with self.subTest(stderr=stderr):
                self.assertEqual(capture._last_phase(stderr), "edit at 670 ms")
        for stderr in (None, b"", b"METIS-UIA edit 23 private", b"METIS-UIA private 0", b"invalid\xff"):
            with self.subTest(stderr=stderr):
                self.assertEqual(capture._last_phase(stderr), "process startup")

    def test_timeout_diagnostic_excludes_the_encoded_command_and_raw_output(self) -> None:
        error = subprocess.TimeoutExpired(
            ["powershell.exe", "-EncodedCommand", "opaque-argument"], 20,
            output=b"private output", stderr=b"METIS-UIA result 518\r\nother output",
        )
        self.assertEqual(capture._timeout_message(error),
                         "Windows UI Automation timed out after 20 s. Last phase was result at 518 ms.")

    def test_probe_fits_windows_command_line_and_has_ordered_phase_markers(self) -> None:
        for surface in ("native", "webview2"):
            script = capture._powershell_script(2**63 - 1, "x" * capture.MAX_VALUE_BYTES, surface)
            payload = base64.b64encode(script.encode("utf-16-le")).decode("ascii")
            command = subprocess.list2cmdline(["powershell.exe", "-NoProfile", "-NonInteractive",
                                              "-ExecutionPolicy", "Bypass", "-EncodedCommand", payload])
            # CreateProcessW accepts at most 32,767 UTF-16 units including the terminator.
            self.assertLessEqual(len(command.encode("utf-16-le")) // 2 + 1, 32767)
            offsets = [script.index(f"Start-Phase '{name}'")
                       for name in ("load", "discovery", "edit", "submit", "result", "complete")]
            self.assertEqual(offsets, sorted(offsets))
            self.assertIn("phase_starts_ms = $phases", script)

    def test_surface_preparation_primes_only_webview2_focus(self) -> None:
        with patch.object(capture.focus, "focus_window") as focus:
            with patch.object(capture.keyboard, "send_virtual_key") as key:
                with patch.object(capture.queue, "flush_window") as flush:
                    self.assertEqual(capture._prepare_surface(42, "native"), 0)
                    focus.assert_not_called()
                    self.assertEqual(
                        capture._prepare_surface(42, "webview2"),
                        capture.WEBVIEW2_FOCUS_PRIMER_TABS,
                    )
        focus.assert_called_once_with(42)
        self.assertEqual(key.call_count, 4)
        self.assertEqual(flush.call_count, 2)

    def test_powershell_trace_parser_rejects_non_object_schema(self) -> None:
        with self.assertRaisesRegex(RuntimeError, "unsupported schema"):
            capture._parse_trace("[]")

    def test_powershell_trace_parser_preserves_value_and_status(self) -> None:
        trace = {
            "schema": 1, "value": {"after": "UIA-PATIENT"}, "status": "Rate: 1",
            "phase_starts_ms": {"load": 0, "discovery": 120, "edit": 256,
                                "submit": 300, "result": 300, "complete": 810},
        }
        self.assertEqual(capture._parse_trace(json.dumps(trace)), trace)
        for invalid in (None, -1, True, "256", 119, 301):
            with self.subTest(invalid=invalid):
                trace["phase_starts_ms"]["edit"] = invalid
                with self.assertRaisesRegex(RuntimeError, "phase"):
                    capture._parse_trace(json.dumps(trace))
        del trace["phase_starts_ms"]["edit"]
        with self.assertRaisesRegex(RuntimeError, "phase"):
            capture._parse_trace(json.dumps(trace))


if __name__ == "__main__":
    unittest.main()

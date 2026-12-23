"""Value-semantic contracts for the Windows UI Automation journey."""

from __future__ import annotations

import base64
import json
import pathlib
import shutil
import tempfile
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
                "--edit-numbers",
                "--screen", "--client-size", "800", "600",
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
        self.assertTrue(parsed.edit_numbers and parsed.screen)
        self.assertEqual(parsed.client_size, [800, 600])
        self.assertIn("-EditNumbers", capture._probe_command(42, parsed.surface, parsed.edit_numbers))
        self.assertNotIn("-EditNumbers", capture._probe_command(42, "native"))
        self.assertEqual(parsed.surface, "webview2")
        self.assertEqual(parsed.patient_value, "UIA-PATIENT")
        self.assertEqual(parsed.initial_output, pathlib.Path("before.png"))
        self.assertEqual(parsed.output, pathlib.Path("after.png"))
        self.assertEqual(parsed.manifest, pathlib.Path("trace.json"))

    def test_script_contains_real_uia_actions_and_bounded_tree(self) -> None:
        script = capture.UIA_SCRIPT.read_text(encoding="ascii")
        self.assertIn("AutomationElement]::FromHandle", script)
        self.assertIn("ValuePattern]::Pattern", script)
        self.assertIn("ValuePattern.SetValue", script)
        self.assertIn("InvokePattern]::Pattern", script)
        self.assertIn("InvokePattern.Invoke", script)
        self.assertIn("records.Count -gt 256", script)

    def test_webview2_script_targets_real_dom_controls_and_live_status(self) -> None:
        script = capture.UIA_SCRIPT.read_text(encoding="ascii")
        self.assertIn("AutomationId -eq 'patient-id'", script)
        self.assertIn("Name -eq 'Submit calculation'", script)
        self.assertIn("AutomationId -eq 'result'", script)
        self.assertIn("ControlType.Text", script)
        self.assertIn("Name -like 'Rate: *'", script)
        self.assertIn("surface = $surface", script)

    def test_cache_applies_to_one_observation_and_actions_stay_live(self) -> None:
        script = capture.UIA_SCRIPT.read_text(encoding="ascii")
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
        interrupted = b"METIS-UIA load 0\r\nMETIS-UIA result 5"
        self.assertEqual(capture._last_phase(interrupted), "load at 0 ms")
        for stderr in (None, b"", b"METIS-UIA edit 23 private\n", b"METIS-UIA private 0\n", b"invalid\xff"):
            with self.subTest(stderr=stderr):
                self.assertEqual(capture._last_phase(stderr), "unobserved")

    def test_timeout_diagnostic_uses_the_marker_stream_without_argv_or_output(self) -> None:
        error = subprocess.TimeoutExpired(
            ["pwsh.exe", "-File", "private-script.ps1"], 20,
            output=b"private output", stderr=None,
        )
        with tempfile.TemporaryFile() as progress:
            progress.write(b"METIS-UIA load 0\r\nMETIS-UIA result 518\r\nother output")
            self.assertEqual(capture._timeout_message(error, progress),
                             "Windows UI Automation timed out after 20 s in pwsh.exe. Last phase was result at 518 ms.")

    def test_probe_uses_a_static_script_and_keeps_input_out_of_argv(self) -> None:
        self.assertEqual(capture.UIA_PROCESS_SECONDS, 20)
        script = capture.UIA_SCRIPT.read_text(encoding="utf-8")
        for surface in ("native", "webview2"):
            argv = capture._probe_command(2**63 - 1, surface)
            self.assertEqual(argv[0], shutil.which("pwsh.exe") or "powershell.exe")
            self.assertIn("-File", argv)
            self.assertEqual(argv[argv.index("-File") + 1], str(capture.UIA_SCRIPT))
            self.assertNotIn("-EncodedCommand", argv)
            self.assertIn(surface, argv)
            self.assertIn(str(2**63 - 1), argv)
            command = subprocess.list2cmdline(argv)
            self.assertLessEqual(len(command.encode("utf-16-le")) // 2 + 1, 32767)
            for text in ("A11Y-V03", "東京’$", "x" * capture.MAX_VALUE_BYTES):
                line = capture._probe_input(text)
                self.assertNotIn(text, command)
                self.assertNotIn(line.strip(), command)
                self.assertEqual(base64.b64decode(line.strip(), validate=True), text.encode("utf-8"))
        self.assertIn("[Console]::In.ReadLine()", script)
        offsets = [script.index(f"Start-Phase '{name}'")
                   for name in ("load", "discovery", "edit", "submit", "result", "complete")]
        self.assertEqual(offsets, sorted(offsets))
        self.assertIn("phase_starts_ms = $phases", script)
        with self.assertRaises(ValueError):
            capture._probe_command(42, "unsupported")
        with self.assertRaises(ValueError):
            capture._probe_input("界" * 43)

    def test_surface_preparation_primes_only_webview2_focus(self) -> None:
        with patch.object(capture.focus, "require_foreground") as focus:
            with patch.object(capture.keyboard, "send_virtual_key") as key:
                with patch.object(capture.queue, "flush_window") as flush:
                    self.assertEqual(capture._prepare_surface(42, "native"), 0)
                    focus.assert_not_called()
                    self.assertEqual(
                        capture._prepare_surface(42, "webview2"),
                        capture.WEBVIEW2_FOCUS_PRIMER_TABS,
                    )
        self.assertEqual(focus.call_count, capture.WEBVIEW2_FOCUS_PRIMER_TABS)
        focus.assert_called_with(42)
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

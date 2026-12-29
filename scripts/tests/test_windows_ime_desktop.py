"""Admission checks for an isolated hosted keyboard test."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from native_input.windows import desktop


class DesktopTests(unittest.TestCase):
    def test_redirected_console_preserves_the_utf8_report_on_a_legacy_codepage(self):
        report = "demoこんにちは\n東京 e\u0301 👩‍🔬 ABC אבג 123\n".encode()
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp, "trace.txt")
            path.write_bytes(report)
            process = subprocess.run(
                [sys.executable, "-B", "-S", "-c",
                 "from pathlib import Path; import sys, desktop; desktop.emit_report(Path(sys.argv[1]))",
                 str(path)],
                cwd=Path(desktop.__file__).parent,
                env={**os.environ, "PYTHONIOENCODING": "cp1252"},
                capture_output=True, timeout=10,
            )
            self.assertEqual(process.returncode, 0, process.stderr)
            self.assertEqual(process.stdout, report)

    def test_require_active_unlocked_session_on_the_expected_input_desktop(self):
        ready = ("WinSta0", "Default", "Default", 2, 0, 1)
        desktop.require_session("Default", *ready)
        desktop.require_session("Metis", "WinSta0", "Metis", "Metis", 2, 0, 1)
        for index, refused in enumerate((("Service",), ("Other",), ("Winlogon", "ScreenSaver"),
                                         (0,), (1, 4), (0, -1))):
            for value in refused:
                with self.subTest(index=index, value=value), self.assertRaises(RuntimeError):
                    desktop.require_session("Default", *ready[:index], value, *ready[index + 1:])

    def test_command_declines_local_execution_before_opening_a_desktop(self):
        for variant in ("reference", "package"):
            process = subprocess.run(
                [sys.executable, "-I", "-B", "-S", desktop.__file__, variant],
                env={**os.environ, "RUNNER_ENVIRONMENT": "self-hosted"},
                text=True, capture_output=True, timeout=10,
            )
            self.assertNotEqual(process.returncode, 0)
            self.assertIn("Requires a dispatched 64-bit hosted Windows test", process.stderr)

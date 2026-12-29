"""Value-semantic contracts for the native Windows IME capture utility."""

from __future__ import annotations

import base64
import json
import pathlib
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
import python_native_ime_capture as capture
from native_input.windows import geometry, keyboard


class NativeImeCaptureTests(unittest.TestCase):
    def test_patient_read_preserves_utf8_and_requires_a_completed_probe(self) -> None:
        from python_native_ime_host import decode_patient_read

        for text in ("demo", "demoこんにちは", "demoe\u0301", "demo👩‍🔬"):
            encoded = base64.b64encode(text.encode()).decode("ascii")
            observation = {"schema": 1, "value_base64": encoded}
            for probes in (1, 2, 7):
                observed = json.dumps(dict(observation, probes=probes))
                self.assertEqual(decode_patient_read(observed), (text, probes))
            for probes in (None, 0, -1, True, 1.5, "1"):
                with self.assertRaisesRegex(RuntimeError, "probe count"):
                    decode_patient_read(json.dumps(dict(observation, probes=probes)))
        for invalid in ("!", "/w=="):
            with self.assertRaisesRegex(RuntimeError, "UTF-8"):
                decode_patient_read(json.dumps({"schema": 1, "value_base64": invalid, "probes": 1}))

    def test_failed_cli_launch_cannot_reuse_an_older_pass(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            root = pathlib.Path(folder)
            trace = root / "trace.json"
            trace.write_text('{"status":"passed","source_revision":"abcd123"}')
            result = subprocess.run(
                [sys.executable, "-B", "-S", capture.__file__,
                 "--command", str(root / "missing.exe"), "--source-revision", "fba1456",
                 "--output-dir", folder, "--manifest", str(trace)],
                timeout=10, capture_output=True, text=True,
            )
            self.assertEqual(result.returncode, 1)
            current = json.loads(trace.read_bytes())
            self.assertEqual(current["status"], "blocked")
            self.assertEqual(current["stage"], "launch_checks")
            self.assertEqual(current["source_revision"], "fba1456")
            self.assertIn("missing.exe", current["reason"])
            self.assertEqual(current["ime_journey"]["status"], "not_started")
            self.assertEqual(current["unicode_fixtures"], {})
            self.assertEqual(list(root.iterdir()), [trace])

    def test_incomplete_unicode_only_capture_never_qualifies(self) -> None:
        from native_input.windows.evidence import CaptureTrace

        with tempfile.TemporaryDirectory() as folder:
            trace = pathlib.Path(folder) / "trace.json"
            run = CaptureTrace(trace, "fba1456", [sys.executable], None)
            with self.assertRaisesRegex(RuntimeError, "incomplete"):
                run.finish()
            with self.assertRaises(FileNotFoundError):
                with run.stage("unicode/combining"):
                    pending = json.loads(trace.read_bytes())
                    self.assertEqual(pending["status"], "in_progress")
                    self.assertEqual(pending["stage"], "unicode/combining")
                    (trace.parent / "absent.png").read_bytes()
            failed = json.loads(trace.read_bytes())
            self.assertEqual(failed["status"], "blocked")
            self.assertEqual(failed["stage"], "unicode/combining")
            self.assertIn("absent.png", failed["reason"])
            self.assertEqual(failed["ime_journey"]["status"], "not_requested")

    def test_all_demo_observations_start_at_the_actual_patient_id(self) -> None:
        from python_native_ime_host import value_record

        capture.require_demo_baseline(value_record("demo"))
        for invalid in ("", "DEMO", "demo ", "demoこんにちは", "demokonnnichiha"):
            with self.assertRaisesRegex(RuntimeError, "Patient ID baseline"):
                capture.require_demo_baseline(value_record(invalid))

    def test_expired_readiness_deadline_cannot_start_another_probe(self) -> None:
        import time
        from native_input.windows import queue

        with self.assertRaisesRegex(TimeoutError, "IME mode"):
            queue.wait_for_window(1, time.monotonic_ns(), "IME mode")

    def test_english_keyboard_ime_toggle_is_a_balanced_physical_chord(self) -> None:
        records = keyboard.english_ime_toggle()
        self.assertEqual(
            [(key.kind, key.keyboard.virtual_key, key.keyboard.scan_code, key.keyboard.flags)
             for key in records],
            [(1, 0, 0x38, 8), (1, 0, 0x29, 8), (1, 0, 0x29, 10), (1, 0, 0x38, 10)],
        )

    def test_activation_probe_cannot_exceed_the_message_or_layout_deadline(self) -> None:
        from native_input.windows import queue

        # The Win32 timeout is an integer count of milliseconds. A partial
        # millisecond cannot fund another synchronous message.
        unit = 1_000_000
        for left in (-1, 0, unit - 1, unit, unit + 1, 999 * unit, 1000 * unit, 5000 * unit):
            with self.subTest(remaining=left):
                self.assertEqual(queue.probe_budget(left), min(1000, max(0, left // unit)))
        for invalid in (-1, 0, 1001):
            with self.assertRaises(ValueError):
                queue.flush_window(1, timeout_ms=invalid)

    def test_language_alone_cannot_confirm_a_layout_switch(self) -> None:
        from python_native_ime_host import layout_confirmed

        # A Japanese keyboard and an IME can have the same LANGID.
        for requested, alternate in ((0x04110411, 0xE0010411), (0x04090409, 0xF0010409)):
            with self.subTest(requested=requested):
                language = requested & 0xffff
                self.assertFalse(layout_confirmed(language, requested, 0))
                self.assertFalse(layout_confirmed(language, requested, alternate))
                self.assertTrue(layout_confirmed(language, requested, requested))
        for invalid, language in ((0, 0), (0x04110411, 0x0409)):
            with self.assertRaises(ValueError):
                layout_confirmed(language, invalid, invalid)

    def test_close_timeout_is_a_failure_and_reaps_the_owned_process(self) -> None:
        # Keep stdin open so this real child cannot complete an EOF read.
        command = [sys.executable, "-I", "-S", "-c", "import sys; sys.stdin.read()"]
        with subprocess.Popen(command, stdin=subprocess.PIPE) as child:
            try:
                with self.assertRaises(subprocess.TimeoutExpired):
                    capture._wait_for_exit(child, timeout=0)
                self.assertIsNotNone(child.poll())
            finally:
                if child.poll() is None:
                    child.kill()

    def test_only_an_intact_japanese_preview_can_receive_a_second_escape(self) -> None:
        from hashlib import sha256
        from python_native_ime_host import value_record

        value = value_record("demoこんにちは")
        frame = sha256("demoこんにちは [こんにちは]".encode()).hexdigest()
        preview = {"value": value, "sha256": frame}
        self.assertTrue(capture._preview_remains("japanese", preview, preview))
        self.assertFalse(capture._preview_remains("chinese-simplified", preview, preview))
        for text in ("demo", "demoこんにちはこんにちは", "demoこんにちは!"):
            self.assertFalse(capture._preview_remains(
                "japanese", preview, dict(preview, value=value_record(text))
            ))
        for text in ("demoこんにちは", "demoこんにちは [こ]", "demoこんにちは []"):
            changed = sha256(text.encode()).hexdigest()
            self.assertFalse(capture._preview_remains(
                "japanese", preview, dict(preview, sha256=changed)
            ))

    def test_japanese_uses_a_complete_syllabic_n_before_ni(self) -> None:
        fixture = capture.IME_LAYOUTS["japanese"]
        # Microsoft IME consumes both letters for ん. The next に needs
        # an independent leading n, even without automatic correction.
        self.assertEqual(fixture["keys"], "".join(("ko", "nn", "ni", "chi", "ha")))
        self.assertEqual(fixture["expected_commit"], "こんにちは")
        self.assertEqual(fixture["commit_keys"], (0x0D,))

    def test_caption_hit_test_uses_two_signed_screen_coordinates(self) -> None:
        for x in (-32768, -1, 0, 1, 32767):
            for y in (-32768, -1, 0, 1, 32767):
                expected = x.to_bytes(2, "little", signed=True) + y.to_bytes(2, "little", signed=True)
                self.assertEqual(geometry.hit_test_parameter(x, y).to_bytes(4, "little"), expected)
        for invalid in (-32769, 32768):
            for point in ((invalid, 0), (0, invalid)):
                with self.assertRaises(ValueError):
                    geometry.hit_test_parameter(*point)

    def test_native_ime_requires_its_own_foreground_and_keyboard_target(self) -> None:
        window = 0x123456789
        capture._require_native_focus(window, True, window)
        for foreground, target in ((False, window), (True, window + 1), (True, 0)):
            with self.subTest(foreground=foreground, target=target):
                with self.assertRaisesRegex(RuntimeError, "native keyboard focus"):
                    capture._require_native_focus(window, foreground, target)

    def test_physical_input_records_carry_scan_codes_without_unicode_or_virtual_keys(self) -> None:
        for scan in (0x1E, 0x25, 0x1C, 0x01):  # A, K, Enter and Escape
            for released in (False, True):
                event = keyboard.scan_input(scan, key_up=released)
                self.assertEqual(event.kind, 1)
                self.assertEqual(event.keyboard.virtual_key, 0)
                self.assertEqual(event.keyboard.scan_code, scan)
                self.assertEqual(event.keyboard.flags, 0x000A if released else 0x0008)
        for invalid in (-1, 0, 0x100):
            with self.assertRaises(ValueError):
                keyboard.scan_input(invalid, key_up=False)

    def test_layout_fixtures_have_bounded_physical_sequences_and_oracles(self) -> None:
        for fixture in capture.IME_LAYOUTS.values():
            keys = capture._ascii_keys(fixture["keys"])
            self.assertGreater(len(keys), 0)
            self.assertLessEqual(len(keys), capture.MAX_KEYS)
            self.assertTrue(fixture["expected_commit"])

    def test_ascii_key_conversion_rejects_nonletters(self) -> None:
        self.assertEqual(
            capture._ascii_keys("NiHaO"),
            (ord("N"), ord("I"), ord("H"), ord("A"), ord("O")),
        )
        with self.assertRaisesRegex(ValueError, "ASCII letters"):
            capture._ascii_keys("ni1")

    def test_source_revision_and_output_scope_are_bounded(self) -> None:
        self.assertEqual(capture._validate_source_revision("c29d8a3"), "c29d8a3")
        with self.assertRaisesRegex(ValueError, "lowercase hexadecimal"):
            capture._validate_source_revision("C29D8A3")
        with self.assertRaisesRegex(ValueError, "directly inside"):
            capture._validate_outputs(
                pathlib.Path("output/native-ime"),
                pathlib.Path("output/native-ime/nested/trace.json"),
            )

    def test_unicode_only_requires_an_explicit_request(self) -> None:
        args = ["--command", "metis-app.exe", "--output-dir", "evidence",
                "--manifest", "evidence/trace.json", "--source-revision", "ace1234"]
        self.assertEqual(capture._parser().parse_args(args).layout, "japanese")
        self.assertIsNone(capture._parser().parse_args([*args, "--unicode-only"]).layout)

    def test_unicode_fixtures_are_exact_and_bounded(self) -> None:
        self.assertEqual(capture.UNICODE_FIXTURES["combining"], "e\u0301")
        self.assertEqual(capture.UNICODE_FIXTURES["cjk-direct"], "東京")
        self.assertIn("\u200d", capture.UNICODE_FIXTURES["emoji"])
        self.assertIn("\u05d0", capture.UNICODE_FIXTURES["mixed-direction"])
        for text in capture.UNICODE_FIXTURES.values():
            encoded, units = keyboard.validate_text(text)
            self.assertLessEqual(len(encoded), keyboard.MAX_TEXT_BYTES)
            self.assertGreater(len(units), 0)


if __name__ == "__main__":
    unittest.main()

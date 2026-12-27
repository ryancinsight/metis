"""Acceptance boundaries for a supervised, visible desktop session."""
import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
from native_input.installed import verify

REPORT = """backend_pid=152
native_dpi=192 display_scale=2.000x
native_window_presented=1600x1200
native_submission=success frontend_pid=175 rate_ml_hr=0.36 drug_rate_mg_hr=0.72 audit_sequence=2 frame=1600x1200
native_submission=success frontend_pid=175 rate_ml_hr=0.36 drug_rate_mg_hr=0.72 audit_sequence=3 frame=1600x1200
frontend_pid=175 native_steps=7
Metis session completed; 3 audit records verified
"""


class InstalledDesktop(unittest.TestCase):
    def test_one_scaled_window_and_two_operations(self):
        self.assertEqual(verify(REPORT, 152), (175, 1600, 1200))

    def test_rounds_half_a_milliscale_up(self):
        report = (REPORT.replace("192 display_scale=2.000x", "102 display_scale=1.063x")
                  .replace("1600x1200", "850x638"))
        self.assertEqual(verify(report, 152), (175, 850, 638))
        with self.assertRaises(ValueError):
            verify(report.replace("1.063x", "1.062x"), 152)

    def test_offscreen_stale_duplicate_or_different_child_fails(self):
        for original, altered in [
            ("backend_pid=152", "backend_pid=158"),
            ("native_window_presented=1600x1200", ""),
            ("native_window_presented=1600x1200", "native_window_presented=800x600"),
            ("175", "152"),
            ("175 native_steps", "178 native_steps"),
            ("sequence=3", "sequence=2"),
            ("0.72", "0.36"),
            ("1600x1200", "1x1"),
            ("1600x1200", "800x600"),
            ("native_dpi=192", "native_dpi=96"),
            ("display_scale=2.000x", "display_scale=1.000x"),
            ("frame=1600x1200", "frame=800x600"),
            ("steps=7", "steps=6"),
            ("3 audit records verified", "2 audit records verified"),
            ("Metis session completed", REPORT.splitlines()[4] + "\nMetis session completed"),
        ]:
            with self.subTest(change=original), self.assertRaises(ValueError):
                verify(REPORT.replace(original, altered), 152)

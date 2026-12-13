"""Validate the supervised two-submission journey against the X11 transcript."""

import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
from native_input import submissions

# Xvfb, ARM64, e6dfa3f3. The interactive form starts at 800 x 600,
# then receives a resize, Return, a pointer click and Escape.
TRANSCRIPT = """backend_pid=442
native_frontend_pid=447 window=800x600
native_dpi=96 display_scale=1.000x
native_submission=success frontend_pid=447 rate_ml_hr=0.36 drug_rate_mg_hr=0.72 audit_sequence=2 frame=900x700
native_submission=success frontend_pid=447 rate_ml_hr=0.36 drug_rate_mg_hr=0.72 audit_sequence=3 frame=900x700
Metis session completed; 3 audit records verified
"""


class NativeWindowSubmissions(unittest.TestCase):
    def test_input_requires_the_current_supervisors_frontend(self):
        header = "\n".join(TRANSCRIPT.splitlines()[:3])
        self.assertEqual(submissions.frontend(header, 442), 447)
        for report, owner in (
            (header, 443),
            (header, 447),
            (header + "\n" + header, 442),
        ):
            with self.subTest(owner=owner), self.assertRaises(ValueError):
                submissions.frontend(report, owner)

    def test_resized_keyboard_and_pointer_submissions(self):
        self.assertEqual(submissions.verify(TRANSCRIPT, (900, 700)), 447)
        self.assertEqual(
            submissions.verify(
                TRANSCRIPT.replace("447", "32515").replace("900x700", "1800x1400"),
                (1800, 1400),
            ),
            32515,
        )

    def test_rejects_wrong_owner_rate_order_geometry_and_shutdown(self):
        for before, after in (
            ("frontend_pid=447 rate", "frontend_pid=448 rate"),
            ("backend_pid=442", "backend_pid=447"),
            ("0.36", "0.3601"),
            ("0.72", "0.7"),
            ("900x700", "800x600"),
            ("audit_sequence=2", "audit_sequence=3"),
            ("3 audit records verified", "2 audit records verified"),
        ):
            with self.subTest(before=before), self.assertRaises(ValueError):
                submissions.verify(TRANSCRIPT.replace(before, after, 1), (900, 700))

    def test_incomplete_duplicate_and_reordered_transcripts_fail(self):
        lines = TRANSCRIPT.splitlines()
        for indices in (
            (0, 1, 3, 5),
            (0, 1, 3, 4),
            (0, 1, 3, 3, 4, 5),
            (0, 1, 4, 3, 5),
            (0, 1, 3, 5, 4),
            (0, 3, 4, 5),
        ):
            with self.subTest(indices=indices), self.assertRaises(ValueError):
                submissions.verify("\n".join(lines[i] for i in indices), (900, 700))

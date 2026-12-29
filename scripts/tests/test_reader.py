"""Contract checks for the reader runner. Only installed runs establish speech."""

from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))


class WorkbenchTests(unittest.TestCase):
    def test_live_regions_do_not_cover_the_patient_preview(self):
        shell = (ROOT / "examples/browser/index.html").read_text(encoding="utf-8")
        self.assertNotIn('<main id="metis-app" aria-live', shell)

    def test_numeric_feedback_and_dialog_share_a_parent(self):
        controls = (ROOT / "crates/metis-web/src/controls.rs").read_text(encoding="utf-8")
        form = controls.split('<form id="metis-form"', 1)[1].split("</form>", 1)[0]
        header = controls.split('<header class="metis-header">', 1)[1].split("</header>", 1)[0]
        self.assertIn('<div id="metis-status" aria-live="polite" aria-atomic="true"', header)
        self.assertIn('<dialog id="session-dialog"', header)
        self.assertEqual(form.count('aria-errormessage="metis-status"'), 3)
        self.assertNotIn('aria-describedby="metis-status"', controls)
        self.assertIn('<p id="result-state" aria-busy="false">', controls)

    def test_session_tabs_label_distinct_panels(self):
        controls = (ROOT / "crates/metis-web/src/controls.rs").read_text(encoding="utf-8")
        dialog = controls.split("<dialog ", 1)[1].split("</dialog>", 1)[0]
        self.assertIn('role="tablist" aria-label="Session information"', dialog)
        for name, selected, stop in (("status", "true", "0"), ("capabilities", "false", "-1")):
            tab = f"session-{name}-tab"
            panel = f"session-{name}-panel"
            self.assertIn(
                f'id="{tab}" type="button" role="tab" aria-controls="{panel}" '
                f'aria-selected="{selected}" tabindex="{stop}"', dialog)
            self.assertIn(f'id="{panel}" role="tabpanel" aria-labelledby="{tab}"', dialog)


class SpeechTests(unittest.TestCase):
    def test_only_dispatched_utterances_count(self):
        from reader.speech import utterances

        lines = [
            "01:31:14.045454 - SPEECH OUTPUT: 'Close button.'",
            "01:31:14.045456 - SPEECH DISPATCHER: Speaking 'Close button.' as string",
            "01:31:14.045458 - EVENT MANAGER: [button: 'Close']",
            "01:31:14.045460 - SPEECH DISPATCHER: Speaking '<speak>tab</speak>'",
            """01:31:14.045461 - SPEECH DISPATCHER: Speaking '<speak><mark name="0:5"/>Close button.</speak>' """,
        ]
        self.assertEqual(utterances(lines), ["tab", "Close button."])

    def test_missing_reordered_or_contradictory_speech_fails(self):
        from reader.speech import compare

        expected = ("Drug mass rate selected radio button.", "2 of 2")
        for wrong in ([], ["tab"], expected[::-1], ["Drug mass rate not selected radio button.", "2 of 2"],
                      [*expected, "Volume rate selected radio button."],
                      ["Drug mass rate selected radio button. More", "2 of 2"]):
            with self.subTest(wrong=wrong), self.assertRaises(ValueError):
                compare(wrong, expected)
        self.assertEqual(compare(["right", *expected], expected), list(expected))

    def test_focus_return_has_no_background_speech(self):
        from reader.speech import compare, OPENER

        for echo in ("return", "escape"):
            self.assertEqual(compare([echo, *OPENER], OPENER), list(OPENER))
            for unrelated in ("Pointer capture: idle", "Entries 0 of 0", "Text: ready",
                              "Byte access: waiting for a selected file", "Selection: caret 16"):
                with self.subTest(echo=echo, extra=unrelated), self.assertRaises(ValueError):
                    compare([echo, *OPENER, unrelated], OPENER)

    def test_repeated_errors_and_stale_success_fail(self):
        from reader.speech import compare, ERROR, READY

        for wrong in ([ERROR, ERROR], [ERROR, READY], [ERROR, "Weight (kg) spin button 7."]):
            with self.assertRaises(ValueError):
                compare(wrong, (ERROR,))

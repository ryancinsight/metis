"""Only reader speech is evidence of traversal, never a control dump."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from native_input.reader import speech_lines, queued_label


class ScreenReaderEvidence(unittest.TestCase):
    def test_event_names_and_other_reader_logs_do_not_count(self):
        messages = [
            "object:state-changed:focused Role.BUTTON Workspace",
            "SPEECH OUTPUT: 'Workspace'",
            "Speaking [LangChangeCommand ('en'), 'Notifications']",
            "key pressed: Tab",
        ]
        self.assertEqual(speech_lines("\n".join(messages), False), [messages[1]])
        self.assertEqual(speech_lines("\n".join(messages), True), [messages[2]])

    def test_label_requires_a_speech_payload_and_excludes_neighbors(self):
        self.assertFalse(queued_label("Workspace", ["Speaking ['Workspace name']"], True))
        self.assertFalse(queued_label("Workspace", ["Workspace SPEECH OUTPUT: 'button'"], False))
        self.assertFalse(queued_label("Notifications", ["Speaking ['Enable notifications']"], True))
        self.assertTrue(queued_label("Workspace", ["Speaking ['Workspace', 'tab']"], True))
        self.assertTrue(queued_label("Enable notifications", ["SPEECH OUTPUT: 'Enable notifications check box checked'"], False))

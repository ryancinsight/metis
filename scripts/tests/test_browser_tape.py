"""Tapes are validated before dispatch, including late corruption."""

import unittest
from scripts.browser_tape import Capture, Frame, Input, encode, frames, run, scenario


class TapeTest(unittest.TestCase):
    def test_limits_and_lifecycle(self):
        data = scenario("a" * 40, 128)
        for bad in (data[:-1], data * 200, data.replace(b"128,", b"false,"),
                    data.replace(b"resize", b"unknown"), data.replace(b"stop", b"idle"),
                    data.replace(b"200,160", b"401,160"), data.replace(b"[32,", b"[16,"),
                    data.replace(b"a" * 40, b"G" * 40)):
            with self.assertRaises(ValueError):
                run(bad, self.fail)
        with self.assertRaises(ValueError):
            encode((Frame(i, "a" * 40, Input.IDLE), None) for i in range(129))

    def test_cross_revision_and_first_difference(self):
        tape = scenario("a" * 40, 255).replace(b"a" * 40, b"b" * 40, 1)
        recorded = run(tape, lambda batch: (f.revision for f in batch), record=True)
        self.assertEqual(next(frames(recorded))[1], "b" * 40)
        with self.assertRaisesRegex(ValueError, "frame 1: runtime source"):
            run(recorded, self.fail, revision="b" * 40)
        run(recorded, lambda batch: (f.revision for f in batch),
            revision=lambda i: ("b" if i == 0 else "a") * 40)
        with self.assertRaisesRegex(ValueError, "frame 1"):
            run(recorded, lambda batch: ["b" * 40, "wrong"])
        with self.assertRaisesRegex(ValueError, "trailing"):
            run(recorded, lambda batch: [f.revision for f in batch] + [0])

    def test_observed_input_and_teardown_on_divergence(self):
        releases = []

        def host(batch):
            try:
                yield Capture(batch[0], [1])
                yield Capture(Frame(16, "a" * 40, Input.DRAG, (1, 2, 3, 4)), [2])
            finally:
                releases.append(True)

        with self.assertRaisesRegex(ValueError, "frame 1: input"):
            run(scenario("a" * 40, 128), host, record=True)
        self.assertEqual(releases, [True])

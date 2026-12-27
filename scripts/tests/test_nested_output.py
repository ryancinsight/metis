"""Only one mapped client can be the private compositor output."""
import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "native_input"))
from wayland import mapped_output


class NestedOutput(unittest.TestCase):
    def test_mapping_does_not_require_an_active_window(self):
        clients = b"_NET_CLIENT_LIST(WINDOW): window id # "
        self.assertIsNone(mapped_output(clients))
        self.assertIsNone(mapped_output(b"_NET_CLIENT_LIST:  not found."))
        self.assertEqual(mapped_output(clients + b"0x40000A\n"), "4194314")

    def test_ambiguous_or_root_handles_cannot_receive_input(self):
        clients = b"_NET_CLIENT_LIST(WINDOW): window id # "
        for ids in (b"0x0", b"0x400002, 0x600008"):
            with self.subTest(ids=ids), self.assertRaises(RuntimeError):
                mapped_output(clients + ids)

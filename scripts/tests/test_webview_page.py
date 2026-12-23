"""Detect and preserve drift in the packaged WebView2 module and its loader."""

import pathlib
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
import webview_page


class WebViewPageChecks(unittest.TestCase):
    def test_compare_diagnoses_and_retains_the_exact_pair(self):
        assets = {name: (webview_page.GENERATED / name).read_bytes()
                  for name in ("page.js", "page_bg.wasm")}
        with tempfile.TemporaryDirectory() as temporary:
            root = pathlib.Path(temporary)
            evidence = root / "drift"
            for name, data in assets.items():
                (root / name).write_bytes(data)
            webview_page.compare_pair(assets, root, evidence)
            self.assertFalse(evidence.exists())
            for name, data in assets.items():
                target = root / name
                middle = len(data) // 2
                changed = data[:middle] + bytes([data[middle] ^ 1]) + data[middle + 1:]
                for stored, reason in ((changed, f"at byte {middle}:"),
                                       (data[:-1], f"at byte {len(data) - 1}:"),
                                       (data + b"\n", f"at byte {len(data)}:"),
                                       (None, "is missing")):
                    with self.subTest(name=name, reason=reason):
                        if stored is None:
                            target.unlink()
                        else:
                            target.write_bytes(stored)
                        with self.assertRaises(SystemExit) as failure:
                            webview_page.compare_pair(assets, root, evidence)
                        self.assertIn(name, str(failure.exception))
                        self.assertIn(reason, str(failure.exception))
                        self.assertEqual({p.name: p.read_bytes() for p in evidence.iterdir()}, assets)
                        self.assertEqual(target.read_bytes() if target.exists() else None, stored)
                        for artifact in evidence.iterdir():
                            artifact.unlink()
                target.write_bytes(data)

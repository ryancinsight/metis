"""Admission-directory contract for the offline file: harness."""
from __future__ import annotations

import pathlib
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))

from browser_offline import SAFARI_CONTAINER_TMP, admission_parent, run  # noqa: E402
from browser_protocol import BrowserRuntimeError  # noqa: E402
from browser_trace import BrowserEngine  # noqa: E402


class AdmissionParentTests(unittest.TestCase):
    def test_webkit_on_darwin_uses_the_safari_container_temporary_directory(self) -> None:
        home = pathlib.Path("/Users/runner")
        temporary = pathlib.Path("/var/folders/xx/yy/T")
        parent = admission_parent(BrowserEngine.WEBKIT, home, temporary, "darwin")
        self.assertEqual(parent, home / SAFARI_CONTAINER_TMP)
        self.assertEqual(
            parent.parts[-5:],
            ("Library", "Containers", "com.apple.Safari", "Data", "tmp"),
        )
        self.assertFalse(str(parent).startswith(str(temporary)))

    def test_other_engines_and_platforms_keep_the_process_temporary_directory(self) -> None:
        home = pathlib.Path("/Users/runner")
        temporary = pathlib.Path("/tmp/metis-test")
        for engine in (BrowserEngine.CHROMIUM, BrowserEngine.FIREFOX, BrowserEngine.WEBKIT):
            if engine is BrowserEngine.WEBKIT:
                continue
            self.assertEqual(admission_parent(engine, home, temporary, "darwin"), temporary)
        self.assertEqual(
            admission_parent(BrowserEngine.WEBKIT, home, temporary, "linux"), temporary
        )
        self.assertEqual(
            admission_parent(BrowserEngine.CHROMIUM, home, temporary, "linux"), temporary
        )

    def test_qualification_rejects_an_artifact_directory_that_is_not_one_html_file(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            page = root / "page.html"
            page.write_text("<!doctype html><title>extra</title>", encoding="utf-8")
            (root / "sibling.txt").write_text("not isolated", encoding="utf-8")
            with self.assertRaises(BrowserRuntimeError) as caught:
                run("http://127.0.0.1:9", BrowserEngine.CHROMIUM, page)
        self.assertIn("isolated HTML artifact", str(caught.exception))

    def test_qualification_rejects_a_symlink_and_a_non_file(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            target = root / "page.html"
            target.write_text("<!doctype html><title>linked</title>", encoding="utf-8")
            alone = root / "alone"
            alone.mkdir()
            link = alone / "link.html"
            link.symlink_to(target)
            with self.assertRaises(BrowserRuntimeError) as caught:
                run("http://127.0.0.1:9", BrowserEngine.FIREFOX, link)
            self.assertIn("isolated HTML artifact", str(caught.exception))
            with self.assertRaises(BrowserRuntimeError) as caught:
                run("http://127.0.0.1:9", BrowserEngine.WEBKIT, root)
            self.assertIn("isolated HTML artifact", str(caught.exception))


if __name__ == "__main__":
    unittest.main()

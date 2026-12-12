"""Check the real Clipboard API on the hosted Chromium runner's Xvfb display."""

import os
import unittest

from browser_protocol import ROOT, StaticServer, WebDriverClient
from browser_runtime import _wait_for_text

LIMIT = 1 << 20
NOTE = "Río 東京"
# The payload stays in the browser. Only boolean results cross WebDriver.
SEED = """
const done = arguments[arguments.length - 1];
const text = arguments[0] === null
  ? 'é'.repeat(arguments[2] / 2) + arguments[1]
  : arguments[0];
navigator.clipboard.writeText(text)
  .then(() => navigator.clipboard.readText())
  .then(actual => done(actual === text), () => done(false));
"""
COPY_MATCHES = """
const done = arguments[arguments.length - 1];
const expected = arguments[0];
navigator.clipboard.readText().then(value => done(value === expected), () => done(false));
"""


class Clipboard(unittest.TestCase):
    def setUp(self):
        if (os.environ.get("METIS_CLIPBOARD_RUNNER"), os.environ.get("DISPLAY")) != ("github-hosted", ":99"):
            self.fail("Requires the GitHub-hosted Chromium job and its disposable Xvfb clipboard")

    def test_rejected_paste_preserves_note_and_allows_edit(self):
        with StaticServer(ROOT / "output/browser") as url:
            client = WebDriverClient("http://127.0.0.1:9515", timeout_seconds=20)
            try:
                client.create_session("chrome")
                client.set_timeouts(15000)
                # Limit clipboard access to the disposable profile and loopback origin.
                client._request("POST", client._session_path("goog/cdp/execute"), {
                    "cmd": "Browser.grantPermissions",
                    "params": {
                        "origin": url.rstrip("/"),
                        "permissions": ["clipboardReadWrite", "clipboardSanitizedWrite"],
                    },
                })
                client.navigate(url)
                self.check_browser(client)
            finally:
                client.close()

    def check_browser(self, client):
        def expect(element, text):
            _wait_for_text(client, element, text, include=False, timeout_ms=10000)

        def read(value, suffix, expected):
            self.assertTrue(client.execute_async(SEED, [value, suffix, LIMIT]))
            client.click(client.find("#clipboard-read"))
            expect("clipboard-status", "Clipboard: " + expected)

        def check_note(value):
            self.assertTrue(client.execute(
                "return document.querySelector('#text-specimen').value === arguments[0];",
                [value],
            ))
            expect("text-preview", "Text value preview: " + value)

        def copy(value):
            client.click(client.find("#clipboard-write"))
            expect("clipboard-status", f"Clipboard: wrote {len(value.encode())} UTF-8 bytes")
            self.assertTrue(client.execute_async(COPY_MATCHES, [value]))

        expect("clipboard-status", "Clipboard: ready; choose an action")
        read(None, "", f"read {LIMIT} UTF-8 bytes into the note")
        self.assertTrue(client.execute(
            "return document.querySelector('#text-specimen').value === 'é'.repeat(arguments[0] / 2);",
            [LIMIT],
        ))
        read(NOTE, "", f"read {len(NOTE.encode())} UTF-8 bytes into the note")
        check_note(NOTE)
        selection = client.execute("return document.querySelector('#selection-status').textContent")
        read(None, "!", "read failed (Browser text value exceeds the bounded size)")
        check_note(NOTE)
        expect("selection-status", selection)
        copy(NOTE)
        client.send_keys(client.find("#text-specimen"), "!")
        check_note(NOTE + "!")
        copy(NOTE + "!")


if __name__ == "__main__":
    unittest.main(verbosity=2)

"""Exercise the Linux CLI, USTAR writer and desktop launcher in a private prefix."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import time
import unittest

APP = "org.metis.launch"
ENTRY = "metis-launch"
ARGS = ["", "two words", "a'b", 'a"b', r"a\b", "$cost", "100%", "a;b&c|d*#", "`tick`", "é"]
# The last slash follows byte 155. The earlier slash leaves exactly 100
# bytes in the name field, including its internal slash and four-byte leaf.
DESTINATION = "a" * 90 + "/" + "b" * 95 + "/file"
PAYLOAD = "λ\n".encode()
PROGRAM = r'''
use std::{env, fs, path::PathBuf};

fn main() -> std::io::Result<()> {
    let receipt = PathBuf::from(env::var_os("METIS_RECEIPT").unwrap());
    let mut words = vec![env::current_exe()?.into_os_string().into_string().unwrap()];
    words.extend(env::args().skip(1));
    let pending = receipt.with_extension("pending");
    fs::write(&pending, words.join("\n"))?;
    fs::rename(pending, receipt)
}
'''


def prepare(root):
    """Create an application that records its installed path and actual argv."""
    (root / "src").mkdir()
    (root / "src/main.rs").write_text(PROGRAM, encoding="utf-8")
    (root / "Cargo.toml").write_text(
        f'[workspace]\n[package]\nname="{ENTRY}"\nversion="0.1.0"\nedition="2024"\n',
        encoding="utf-8",
    )
    (root / "resource").write_bytes(PAYLOAD)
    subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, check=True, timeout=30)
    return {
        "schema": 1,
        "name": "Metis Launch",
        "id": APP,
        "entry": ENTRY,
        "arguments": ARGS,
        "version": "0.1.0",
        "manufacturer": "Metis",
        "upgrade_code": "{76F5E96D-E407-4C78-8659-6C772C565D4B}",
        "cargo_manifest": "Cargo.toml",
        "binaries": [{"package": ENTRY, "bin": ENTRY}],
        "resources": [{"source": "resource", "destination": DESTINATION}],
    }


class LinuxPackage(unittest.TestCase):
    def test_installed_application(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            app = prepare(root)
            manifest = root / "metis.json"
            output = root / "package"
            prefix = root / "user prefix"
            prefix.mkdir()
            keep = prefix / "user.txt"
            keep.write_bytes(b"preserve me")
            env = dict(os.environ, CARGO_TARGET_DIR=str(root / "target"))

            def cli(*args, check=True):
                return subprocess.run(
                    [METIS, *args], cwd=root, env=env, check=check, timeout=60,
                    stderr=None if check else subprocess.PIPE, text=True,
                )

            # One additional byte rules out every slash. Reject before compilation.
            app["resources"][0]["destination"] = DESTINATION + "x"
            manifest.write_text(json.dumps(app), encoding="utf-8")
            invalid = cli("package", manifest, output, check=False)
            self.assertNotEqual(invalid.returncode, 0)
            self.assertIn("tar path exceeds the USTAR prefix and name fields", invalid.stderr)
            self.assertFalse((root / "target").exists())
            self.assertFalse(output.exists())

            app["resources"][0]["destination"] = DESTINATION
            manifest.write_text(json.dumps(app), encoding="utf-8")
            cli("package", manifest, output)
            archive = output / f"{APP}.tar"
            resource = f"share/{APP}/{DESTINATION}"
            with tarfile.open(archive, "r:") as package:
                self.assertEqual(package.extractfile("usr/" + resource).read(), PAYLOAD)
                self.assertEqual(package.getmember(f"usr/bin/{ENTRY}").mode, 0o755)

            cli("install", archive, prefix)
            executable = prefix / "bin" / ENTRY
            desktop = prefix / f"share/applications/{APP}.desktop"
            self.assertEqual((prefix / resource).read_bytes(), PAYLOAD)
            icon = prefix / f"share/{APP}/metis-mark.png"
            mark = Path(__file__).resolve().parents[1] / "examples/browser/assets/metis-mark.png"
            self.assertEqual(icon.read_bytes(), mark.read_bytes())
            escaped = str(icon).replace(" ", r"\s")
            self.assertIn(f"Icon={escaped}", desktop.read_text(encoding="utf-8").splitlines())
            self.assertTrue(os.access(executable, os.X_OK))
            receipt = root / "argv"
            subprocess.run(
                ["gio", "launch", desktop], env=dict(env, METIS_RECEIPT=str(receipt)),
                check=True, timeout=30,
            )
            deadline = time.monotonic() + 10
            while not receipt.is_file() and time.monotonic() < deadline:
                time.sleep(0.05)
            self.assertTrue(receipt.is_file(), "desktop launch produced no receipt")
            self.assertEqual(receipt.read_text(encoding="utf-8").split("\n"), [str(executable), *ARGS])

            cli("uninstall", APP, prefix)
            self.assertEqual(keep.read_bytes(), b"preserve me")
            self.assertEqual([p for p in prefix.rglob("*") if p.is_file()], [keep])


if __name__ == "__main__":
    METIS = Path(sys.argv.pop(1)).resolve(strict=True)
    unittest.main(verbosity=2)

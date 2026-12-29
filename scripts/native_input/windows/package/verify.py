"""Verify local kit files or run the signed-in Japanese IME capture."""
import argparse
import hashlib
import json
import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--capture", action="store_true", help="take foreground on a dedicated Windows desktop")
args = parser.parse_args()
receipt = json.loads((ROOT / "receipt.json").read_bytes())
for name, expected in receipt["sha256"].items():
    item = ROOT / name
    if not item.is_file() or hashlib.sha256(item.read_bytes()).hexdigest() != expected:
        raise SystemExit(f"Missing or changed file {name}")
sys.path.insert(0, str(ROOT / "scripts"))
import python_native_ime_capture as capture

print("Verified", len(receipt["sha256"]), "files for application", receipt["revision"],
      "with capture version", receipt["capture_version"])
if not args.capture:
    raise SystemExit(0)
if sys.platform != "win32":
    raise SystemExit("Capture requires a signed-in Windows desktop.")
tips = [tip.upper() for method in capture.installed_input_methods()
        for tip in method["input_method_tips"].split(",")]
if ("0409:00000409" not in tips or
        "0411:{03B5835F-F03C-411B-9CE2-AA23E1171E36}{A76C93D9-5523-4E90-AAFA-4DB112F9AC76}" not in tips):
    raise SystemExit("This desktop needs the Microsoft Japanese IME and English (US) before sign-in.")
out = pathlib.Path(tempfile.mkdtemp(dir=ROOT, prefix="capture-"))
print("Capture directory", out.name, flush=True)
# Use the production CLI unchanged, with the same native role as the hosted tests.
result = subprocess.run(
    [sys.executable, "-B", "-S", "scripts/python_native_ime_capture.py",
     "--command", "app/metis-app.exe", "--argument=--metis-native-window",
     "--argument=60", "--argument=2", "--argument=0.2", "--layout", "japanese",
     "--source-revision", receipt["revision"], "--output-dir", out.name,
     "--manifest", str(pathlib.Path(out.name)/"trace.json")], cwd=ROOT, timeout=180)
raise SystemExit(result.returncode)

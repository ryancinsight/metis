"""Assemble the browser-free kit from the current Windows CI build."""
import hashlib
import json
import os
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
# Include only the native capture dependency closure and project licenses.
SOURCES = (
    "LICENSE-APACHE",
    "LICENSE-MIT",
    "scripts/native_capture/__init__.py",
    "scripts/native_capture/images/__init__.py",
    "scripts/native_capture/images/bmp.py",
    "scripts/native_capture/images/files.py",
    "scripts/native_capture/images/png.py",
    "scripts/native_capture/limits.py",
    "scripts/native_capture/model.py",
    "scripts/native_capture/windows/__init__.py",
    "scripts/native_capture/windows/gdi.py",
    "scripts/native_capture/windows/processes.py",
    "scripts/native_capture/windows/records.py",
    "scripts/native_capture/windows/window.py",
    "scripts/native_display.py",
    "scripts/native_input/__init__.py",
    "scripts/native_input/windows/__init__.py",
    "scripts/native_input/windows/abi.py",
    "scripts/native_input/windows/evidence.py",
    "scripts/native_input/windows/focus.py",
    "scripts/native_input/windows/geometry.py",
    "scripts/native_input/windows/keyboard.py",
    "scripts/native_input/windows/pointer.py",
    "scripts/native_input/windows/queue.py",
    "scripts/python_native_ime_capture.py",
    "scripts/python_native_ime_host.py",
)


def digest(path: Path) -> str:
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def assemble() -> None:
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True, cwd=ROOT).strip()
    if revision != os.environ["GITHUB_SHA"]:
        raise RuntimeError("Application checkout differs from the CI revision")
    sources = {path: ROOT / path for path in SOURCES}
    sources["app/metis-app.exe"] = ROOT / "target/debug/metis-app.exe"
    for name in ("README.txt", "verify.py"):
        sources[name] = HERE / name
    folder = ROOT / "output/ime/package"
    folder.mkdir(parents=True)
    hashes = {}
    for name, source in sources.items():
        data = source.read_bytes()
        destination = folder / name
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(data)
        hashes[name] = hashlib.sha256(data).hexdigest()
    run = os.environ["GITHUB_RUN_ID"]
    receipt = {
        "capture_version": 11,
        "cargo_lock_sha256": digest(ROOT / "Cargo.lock"),
        "revision": revision,
        "run": f"https://github.com/ryancinsight/metis/actions/runs/{run}",
        "sha256": hashes,
    }
    (folder / "receipt.json").write_text(
        json.dumps(receipt, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )


if __name__ == "__main__":
    assemble()

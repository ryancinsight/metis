"""Exercise only a Cargo-installed, browser-free metis-app outside the checkout."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

PLAN = [
    {"op": "click", "id": "command-menu-toggle"},
    {"op": "expect_expanded", "id": "command-menu-toggle", "expanded": True},
    {"op": "click", "id": "command-theme-dark"},
    {"op": "focus", "id": "btn-calc"},
    {"op": "press_enter", "id": "btn-calc"},
    {"op": "expect_name", "id": "output-rate", "name": "Rate: 0.360 mL/hr (0.72 mg/hr)"},
    {"op": "click", "id": "btn-calc"},
]
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"


def verify(report: str, supervisor: int) -> tuple[int, int, int]:
    lines = [line for line in report.splitlines() if line.startswith(
        ("backend_pid=", "frontend_pid=", "native_submission=", "native_window_presented=",
         "native_frontend_pid=", "Metis session completed")
    )]
    if len(lines) != 6 or lines[0] != f"backend_pid={supervisor}":
        raise ValueError(f"unexpected session or event count: {lines!r}")
    frame = re.fullmatch(r"native_window_presented=([1-9][0-9]*)x([1-9][0-9]*)", lines[1])
    owner = re.fullmatch(rf"frontend_pid=([1-9][0-9]*) native_steps={len(PLAN)}", lines[4])
    if not frame or not owner or int(owner[1]) == supervisor:
        raise ValueError(f"missing presentation or independent child: {lines!r}")
    # This fixed-display scenario never moves between monitors. AppKit
    # and X11 report the scale. Win32 at 96 DPI need not report a change.
    dpi = [line for line in report.splitlines() if line.startswith("native_dpi=")]
    if not dpi and (sys.platform != "win32" or frame[0] != "native_window_presented=800x600"):
        raise ValueError("initial display scale missing")
    for line in dpi:
        match = re.fullmatch(r"native_dpi=([1-9][0-9]*) display_scale=(\d+\.\d{3})x", line)
        if not match:
            raise ValueError(f"invalid DPI notification: {line}")
        scale = int(match[1])
        milli = (scale * 1000 + 48) // 96
        if (match[2] != f"{milli // 1000}.{milli % 1000:03d}" or
                (int(frame[1]), int(frame[2])) != tuple((d * scale + 48) // 96 for d in (800, 600))):
            raise ValueError(f"inconsistent extent: {line}, {frame[0]}")
    # 60 * 0.2 * 60 / 1000 = 0.72 mg/hr, divided by 2 mg/mL.
    for index in (2, 3):
        expected = (
            f"native_submission=success frontend_pid={owner[1]} rate_ml_hr=0.36 "
            f"drug_rate_mg_hr=0.72 audit_sequence={index} frame={frame[1]}x{frame[2]}"
        )
        if lines[index] != expected:
            raise ValueError(f"unexpected submission {lines[index]!r}")
    if lines[5] != "Metis session completed; 3 audit records verified":
        raise ValueError(f"unverified session: {lines[5]!r}")
    return int(owner[1]), int(frame[1]), int(frame[2])


def executable(root: Path, version: str, registry: bool) -> Path:
    installs = json.loads((root / ".crates2.json").read_text(encoding="utf-8"))["installs"]
    (identity, receipt), = installs.items()
    source = REGISTRY if registry else ("path+" + (
        Path(__file__).resolve().parents[2] / "crates/metis-app"
    ).as_uri())
    name = "metis-app.exe" if os.name == "nt" else "metis-app"
    if (identity != f"metis-app {version} ({source})" or receipt["bins"] != [name]
            or not receipt["no_default_features"] or receipt["all_features"] or receipt["features"]):
        raise ValueError(f"unexpected Cargo install: {identity} {receipt}")
    binary = root / "bin" / name
    if binary.resolve(strict=True) != binary or not binary.is_file():
        raise ValueError(f"not an installed executable: {binary}")
    print(f"{identity} sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}", flush=True)
    return binary


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("version")
    parser.add_argument("--registry", action="store_true")
    args = parser.parse_args()
    binary = executable(args.root.resolve(strict=True), args.version, args.registry)
    with tempfile.TemporaryDirectory() as work:
        if sys.platform == "linux":
            env = os.environ.copy()
            for key in ("DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XDG_RUNTIME_DIR"):
                env.pop(key, None)
            denied = subprocess.run(
                [binary, "--metis-native-window", "60", "2", "0.2"],
                cwd=work, env=env, capture_output=True, encoding="utf-8", timeout=30,
            )
            if (denied.returncode == 0 or denied.stdout
                    or "cannot open native desktop" not in denied.stderr
                    or any(token in denied.stderr for token in
                           ("native_window_presented=", "native_submission=", "session completed"))):
                raise ValueError(f"unexpected display denial: {denied}")
        with subprocess.Popen(
            [binary, "--metis-native-window-drive", json.dumps(PLAN), "60", "2", "0.2"],
            cwd=work, stdout=subprocess.PIPE, stderr=subprocess.PIPE, encoding="utf-8",
        ) as process:
            try:
                output, report = process.communicate(timeout=30)
            except subprocess.TimeoutExpired:
                process.kill()
                raise
            print(report, end="")
            if process.returncode or output:
                raise ValueError(f"unexpected status {process.returncode} or stdout {output!r}")
            verify(report, process.pid)


if __name__ == "__main__":
    main()

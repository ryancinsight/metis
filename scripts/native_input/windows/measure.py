"""Compare the same real Win32 form with selected Windows runtime paths."""
import argparse
import json
import os
from pathlib import Path
import re
import sys
import tempfile

import python_native_ime_capture as capture

RUNTIME = ("APPDATA", "LOCALAPPDATA", "PROGRAMDATA", "PROGRAMFILES", "PROGRAMFILES(X86)",
           "SYSTEMROOT", "TEMP", "TMP", "USERPROFILE")
PROFILES = {
    "isolated": (),
    "runtime": RUNTIME,
    "root": ("SYSTEMROOT",),
    "without-root": tuple(key for key in RUNTIME if key != "SYSTEMROOT"),
    "windows": ("SYSTEMROOT", "WINDIR"),
    "profile": ("SYSTEMROOT", "USERPROFILE"),
    "data": ("SYSTEMROOT", "APPDATA", "LOCALAPPDATA"),
    "complete": (*RUNTIME, "WINDIR"),
}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profile", choices=PROFILES)
    cfg = parser.parse_args()
    if os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted" or sys.platform != "win32":
        raise RuntimeError("Requires the disposable Windows desktop")
    chosen = PROFILES[cfg.profile]
    env = {key: os.environ[key] for key in chosen}
    folder = Path("output", "ime", cfg.profile).resolve()
    folder.mkdir(parents=True)
    with tempfile.TemporaryFile() as diagnostic:
        try:
            journey = capture._capture_ime_journey(
                Path("target/debug/metis-app.exe").resolve(),
                ["--metis-native-window", "60", "2", "0.2"], None, "japanese", folder,
                child_environment=env, diagnostic_fd=diagnostic.fileno(),
            )
        except (RuntimeError, OSError) as error:
            journey = {"status": "blocked", "reason": str(error)}
        diagnostic.seek(0)
        log = diagnostic.read().decode("utf-8", errors="replace")
    # Retain only the fixed counters. Discard all unrelated standard error.
    totals = re.findall(r"window_input keys=(\d+) processed=(\d+) characters=(\d+) starts=(\d+) previews=(\d+) results=(\d+) ends=(\d+)", log)
    if len(totals) != 1:
        raise RuntimeError(f"Expected a single native message record for {cfg.profile}, received {len(totals)}")
    fields = ("keys", "processed", "characters", "starts", "previews", "results", "ends")
    counts = dict(zip(fields, map(int, totals[0]), strict=True))
    evidence = {"profile": cfg.profile, "paths": chosen, "counts": counts, "journey": journey}
    (folder / "trace.json").write_text(json.dumps(evidence, ensure_ascii=False, indent=2), encoding="utf-8")
    print("Native counts", cfg.profile, counts, journey["status"], journey.get("reason", ""))
    if journey["status"] == "passed":
        return 0 if (counts["starts"] == counts["ends"] == 2 and counts["results"] == 1
                     and counts["previews"] >= 2 and counts["characters"] == 0) else 1
    return 2 if "literal_keys=True" in journey["reason"] else 1


if __name__ == "__main__":
    raise SystemExit(main())

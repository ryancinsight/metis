"""Linux same-runner comparison of uninstrumented presentation captures."""

import json
import pathlib
import statistics
import subprocess
import sys
import tempfile
import time


def measure(binary):
    with tempfile.TemporaryDirectory() as root:
        start = time.perf_counter_ns()
        subprocess.run(["/usr/bin/time", "-f", "%M", "-o", "rss", str(binary)],
                       cwd=root, check=True, timeout=60, stdout=subprocess.DEVNULL)
        elapsed = (time.perf_counter_ns() - start) / 1e6
        return elapsed, int((pathlib.Path(root) / "rss").read_text())


def main():
    paths = [pathlib.Path(arg).resolve(strict=True) for arg in sys.argv[1:]]
    baseline, candidate = paths
    samples = {path: [] for path in paths}
    for path in paths:
        measure(path)
    for i in range(10):
        for path in (paths if i % 2 == 0 else paths[::-1]):
            samples[path].append(measure(path))
    for metric, index in (("milliseconds", 0), ("peak_KiB", 1)):
        before = [pair[index] for pair in samples[baseline]]
        after = [pair[index] for pair in samples[candidate]]
        ratio = statistics.median(after) / statistics.median(before)
        print(json.dumps(dict(metric=metric, baseline=before, candidate=after, median_ratio=ratio)))


if __name__ == "__main__":
    main()

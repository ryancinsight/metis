"""Bounded logical-frame tapes for the software and WebDriver capture runners."""

from __future__ import annotations

import contextlib
import json
import pathlib
import re
import subprocess
import sys
import time
from dataclasses import dataclass
from enum import Enum


class Input(str, Enum):
    MOUNT = "mount"
    DRAG = "drag"
    OVERLAY = "overlay"
    RESIZE = "resize"
    STOP = "stop"
    IDLE = "idle"


@dataclass(frozen=True)
class Frame:
    ms: int
    revision: str
    event: Input
    args: tuple[int, ...] = ()

    def validate(self, previous):
        if type(self.ms) is not int or not previous < self.ms <= 3_600_000:
            raise ValueError("frame clock")
        if not isinstance(self.revision, str) or not re.fullmatch("[0-9a-f]{40}", self.revision):
            raise ValueError("source revision")
        bounds = {Input.DRAG: (99, 79, 99, 79), Input.OVERLAY: (255,),
                  Input.RESIZE: (400, 320)}.get(self.event, ())
        if len(bounds) != len(self.args) or any(
            type(v) is not int or not 0 <= v <= limit for v, limit in zip(self.args, bounds)
        ):
            raise ValueError("event operands")
        if self.event == Input.RESIZE and min(self.args) < 1:
            raise ValueError("empty viewport")

    def wire(self):
        return [self.ms, self.revision, self.event.value, *self.args]


@dataclass(frozen=True)
class Capture:
    frame: Frame
    observation: list


def frames(data):
    if type(data) is not bytes or len(data) > 65536 or not data.endswith(b"\n"):
        raise ValueError("oversized or incomplete tape")
    lines = data.split(b"\n")
    if lines[0] != b"metis-tape/1" or not 3 <= len(lines) <= 130:
        raise ValueError("schema or frame count")
    previous, live = -1, False
    for index, line in enumerate(lines[1:-1]):
        if len(line) > 1024:
            raise ValueError("frame size")
        row = json.loads(line)
        if type(row) is not list or len(row) != 2 or type(row[0]) is not list:
            raise ValueError("frame envelope")
        (ms, revision, kind, *args), expected = row
        frame = Frame(ms, revision, Input(kind), tuple(args))
        frame.validate(previous)
        if (frame.event == Input.MOUNT) == live:
            raise ValueError(f"frame {index}: invalid lifecycle")
        live = frame.event != Input.STOP
        previous = ms
        yield frame, expected


def encode(rows):
    lines = [b"metis-tape/1"]
    size = 13
    for frame, observed in rows:
        line = json.dumps([frame.wire(), observed], separators=(",", ":"), allow_nan=False).encode()
        size += len(line) + 1
        if len(lines) > 128 or len(line) > 1024 or size > 65536:
            raise ValueError("tape capacity")
        lines.append(line)
    return b"\n".join(lines) + b"\n"


def run(data, host, *, record=False, revision=None):
    rows = list(frames(data))
    if revision is not None:
        for index, (frame, _) in enumerate(rows):
            active = revision(index) if callable(revision) else revision
            if frame.revision != active:
                raise ValueError(f"frame {index}: runtime source revision mismatch")
    observations = iter(host([frame for frame, _ in rows]))
    with contextlib.ExitStack() as cleanup:
        if hasattr(observations, "close"):
            cleanup.callback(observations.close)
        return compare(rows, observations, record)


def compare(rows, observations, record):
    result = []
    for index, (frame, expected) in enumerate(rows):
        observed = next(observations, None)
        if isinstance(observed, Capture):
            actual = observed.frame
            if actual != frame:
                raise ValueError(f"frame {index}: input {actual!r} differs from {frame!r}")
            frame, observed = actual, observed.observation
        if observed is None or (not record and json.dumps(expected, sort_keys=True)
                                != json.dumps(observed, sort_keys=True)):
            raise ValueError(f"frame {index} {frame}: expected {expected!r}, observed {observed!r}")
        result.append((frame, observed))
    if any(True for _ in observations):
        raise ValueError("unexpected trailing frame")
    return encode(result)


def scenario(revision, opacity):
    return encode((Frame(ms, revision, event, args), None) for ms, event, args in [
        (0, Input.MOUNT, ()), (16, Input.DRAG, (20, 30, 45, 30)),
        (32, Input.OVERLAY, (opacity,)), (48, Input.RESIZE, (200, 160)),
        (80, Input.IDLE, ()), (96, Input.STOP, ()), (112, Input.MOUNT, ()),
        (128, Input.STOP, ()),
    ])


def qualify(host, revision):
    for name, opacity in (("opensdt", 255), ("asterslice", 128)):
        tape = run(scenario(revision, opacity), host, record=True)
        run(tape, host, revision=revision)
        # A delayed alpha ramp must disagree at the first resized frame.
        delayed = tape.replace(b'[[48,', b'[[40,', 1)
        try:
            run(delayed, host, revision=revision)
        except ValueError as error:
            if not str(error).startswith("frame 3 "):
                raise
        else:
            raise ValueError("clock perturbation went undetected")
        initial, pan, overlay, resize, idle, stop, reset, end = [v for _, v in frames(tape)]
        if not (initial == reset and resize == idle and stop == end == ["stopped"]
                and initial[:3] == [100, 80, "5ec962ff"]
                and pan[:3] == [100, 80, "00000000"]
                and overlay == pan
                and resize[:3] == [200, 160, f"ff0000{opacity:02x}"]):
            raise ValueError(f"{name} independent viewer oracle failed: {tape!r}")
        yield name, tape.decode()


def native(executable, batch):
    payload = "".join(" ".join(map(str, f.wire())) + "\n" for f in batch)
    output = subprocess.run([executable, "--frame-tape"], input=payload, text=True,
                            capture_output=True, timeout=30, check=True)
    return [json.loads(line) for line in output.stdout.splitlines()]


if __name__ == "__main__":
    path = pathlib.Path("output")
    path.mkdir(exist_ok=True)
    start = time.perf_counter()
    for label, recording in qualify(lambda batch: native(sys.argv[1], batch), sys.argv[2]):
        (path / (label + ".tape")).write_bytes(recording.encode())
    print(f"Two scenarios with negative controls including process startup: {time.perf_counter() - start:.6f}s")

"""Check the ordered interactive form transcript shared by Win32 and X11."""

from __future__ import annotations

import pathlib
import re
import sys


def events(report: str) -> list[str]:
    return [
        line
        for line in report.splitlines()
        if line.startswith(
            (
                "backend_pid=",
                "native_frontend_pid=",
                "native_submission=",
                "Metis session completed",
            )
        )
    ]


def owners(lines: list[str]) -> tuple[int, int]:
    backend = re.fullmatch(r"backend_pid=([1-9][0-9]*)", lines[0])
    child = re.fullmatch(r"native_frontend_pid=([1-9][0-9]*) window=800x600", lines[1])
    if not backend or not child or backend[1] == child[1]:
        raise ValueError(f"expected distinct supervised processes: {lines[:2]!r}")
    return int(backend[1]), int(child[1])


def frontend(report: str, supervisor: int) -> int:
    """Identify the supervised child before any input is allowed."""
    lines = events(report)
    if len(lines) != 2:
        raise ValueError(f"expected a fresh native session: {lines!r}")
    parent, child = owners(lines)
    if parent != supervisor:
        raise ValueError("unexpected native supervisor")
    return child


def verify(report: str, extent: tuple[int, int]) -> int:
    """Require one keyboard and one pointer submission by the same frontend.

    With 60 kg at 0.2 mcg/kg/min the dose is 12 * 60 / 1000 = 0.72 mg/hr.
    At 2 mg/mL this yields 0.36 mL/hr. The initial session consumes record 1.
    Compare the full ordered list so duplicated or late submissions fail.
    """
    lines = events(report)
    if len(lines) != 5:
        raise ValueError(f"unexpected number of session events: {lines!r}")
    _, child = owners(lines)
    width, height = extent
    for position in (2, 3):
        expected = (
            f"native_submission=success frontend_pid={child} rate_ml_hr=0.36 "
            f"drug_rate_mg_hr=0.72 audit_sequence={position} frame={width}x{height}"
        )
        if lines[position] != expected:
            raise ValueError(f"expected {expected!r}, observed {lines[position]!r}")
    if lines[4] != "Metis session completed; 3 audit records verified":
        raise ValueError(f"unverified shutdown: {lines[4]!r}")
    return child


if __name__ == "__main__":
    verify(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"), (900, 700))

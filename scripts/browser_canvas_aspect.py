"""Verify extent and RGBA readback for bounded display-spacing fixtures."""
from __future__ import annotations

from typing import Any

from browser_canvas_capture import pixel_observation
from browser_protocol import BrowserRuntimeError, WebDriverClient


PRESENT_ASPECT_CASE = """
const control = document.getElementById('canvas-present-aspect');
const canvas = document.getElementById(arguments[0]);
const status = document.getElementById(arguments[1]);
if (!control || !canvas || !status) throw new Error('aspect fixture controls are missing');
control.setAttribute('data-case', arguments[2]);
status.textContent = '';
control.click();
const outcome = status.textContent;
const width = canvas.width, height = canvas.height;
if (width < 1 || height < 1 || width > 2 || height > 2) {
  return {outcome, ok: false, error: `unexpected aspect backing extent ${width}x${height}`};
}
const context = canvas.getContext('2d');
if (!context) return {outcome, ok: false, error: '2D context unavailable'};
const pixels = context.getImageData(0, 0, width, height).data;
return {outcome, ok: true, width, height, pixels: Array.from(pixels)};
"""


def _validate_aspect_observation(
    case: str, expected_outcome: str, dimensions: tuple[int, int], expected: bytes,
    observation: Any,
) -> dict[str, Any]:
    outcome = observation.get("outcome") if isinstance(observation, dict) else None
    if outcome != expected_outcome:
        raise BrowserRuntimeError(
            f"aspect presentation {case}: expected {expected_outcome}, observed {outcome!r}"
        )
    try:
        pixels = pixel_observation(observation, dimensions, expected)
    except BrowserRuntimeError as error:
        raise BrowserRuntimeError(f"aspect presentation {case}: {error}") from error
    return {
        "case": case, "outcome": expected_outcome.removeprefix("aspect:"),
        **pixels,
    }


def verify_aspect_presentations(
    client: WebDriverClient, canvas_id: str, status_id: str,
) -> list[dict[str, Any]]:
    # Rejected cases must keep the last accepted extent and all its pixels.
    # Use different colors in every accepted frame so stale output cannot pass.
    maximum = bytes((21, 23, 25, 255, 31, 33, 35, 255, 41, 43, 45, 255, 51, 53, 55, 255))
    minimum = bytes((65, 63, 61, 255, 75, 73, 71, 255, 85, 83, 81, 255, 95, 93, 91, 255))
    compensated = bytes((19, 29, 39, 255, 49, 59, 69, 255))
    # Independent Matplotlib-derived RGB8 vectors at 0, 0.25, 0.5 and 1.
    # Both frames are top-down; transparent missing values are black.
    heatmap = bytes((253, 231, 37, 255, 0, 0, 0, 0, 59, 82, 139, 255, 33, 145, 140, 255))
    zoomed = bytes((68, 1, 84, 255, 59, 82, 139, 255) * 2)
    cases = (
        ("maximum-equal", "aspect:presented", (2, 2), maximum),
        ("minimum-equal", "aspect:presented", (2, 2), minimum),
        ("dimension-compensated", "aspect:presented", (2, 1), compensated),
        ("zero-width", "aspect:InvalidInput", (2, 1), compensated),
        ("unrepresentable-aspect", "aspect:InvalidInput", (2, 1), compensated),
        ("iris-heatmap", "aspect:presented", (2, 2), heatmap),
        ("iris-heatmap-zoom", "aspect:presented", (2, 2), zoomed),
    )
    return [
        _validate_aspect_observation(
            case, outcome, dimensions, expected,
            client.execute(PRESENT_ASPECT_CASE, [canvas_id, status_id, case]),
        )
        for case, outcome, dimensions, expected in cases
    ]

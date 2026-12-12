"""Exercise manual and scheduled heatmap presentation through the same canvas."""

from __future__ import annotations

from typing import Any

from browser_canvas import ensure_canvas_visible, settle_canvas_input
from browser_protocol import BrowserRuntimeError, WebDriverClient
from browser_runtime import _wait_for_text


def verify_heatmap_interaction(
    client: WebDriverClient, canvas_id: str, status_id: str, *, automatic: bool = False,
) -> dict[str, Any]:
    """Exercise Rust-owned view state using real browser pointer input."""
    ids = [canvas_id, status_id]
    start = """
const control = document.getElementById('canvas-present-aspect');
control.setAttribute('data-case', arguments[0]);
control.click();
"""
    read = """
const canvas = document.getElementById(arguments[0]);
const status = document.getElementById(arguments[1]);
const context = canvas.getContext('2d');
const pixels = [[10, 20], [35, 20], [10, 60], [35, 60]].map(
    ([x, y]) => Array.from(context.getImageData(x, y, 1, 1).data));
return {width: canvas.width, height: canvas.height,
        status: status.textContent, pixels};
"""
    case = "iris-automatic" if automatic else "iris-interactive"
    counts = """
const status = document.getElementById(arguments[1]);
return [Number(status.getAttribute('data-iris-ticks')),
        Number(status.getAttribute('data-iris-uploads'))];
"""
    client.execute(start, [case])
    if automatic:
        settle_canvas_input(client)
        if client.execute(counts, ids) != [0, 1]:
            raise BrowserRuntimeError("automatic heatmap scheduled idle work at startup")
    before = client.execute(read, ids)
    # Pixel centers x=0.105 and 0.355 map to source columns 0 and 1.
    expected_before = {
        "width": 100, "height": 80, "status": "iris:zoom=1.000000;cell=outside",
        "pixels": [[94, 201, 98, 255], [253, 231, 37, 255],
                   [68, 1, 84, 255], [59, 82, 139, 255]],
    }
    if before != expected_before:
        raise BrowserRuntimeError(f"initial Rust heatmap differs: {before!r}")
    ensure_canvas_visible(client, canvas_id)
    element = client.find(f"#{canvas_id}")
    # From content (20, 30) to (45, 30): a +0.25 normalized pan.
    client.pointer_drag(element, (-30, -10), (-5, -10), source_id=f"{case}-drag")
    settle_canvas_input(client)
    if not automatic:
        # Legacy fixture drains explicitly. The automatic path must not
        # use this control, or it would conceal a missed frame notification.
        client.execute("document.getElementById('canvas-drain').click();")
    else:
        _wait_for_text(
            client, status_id, "iris:zoom=1.000000;cell=1,1,1.000000",
            include=False, timeout_ms=10_000,
        )
    after = client.execute(read, ids)
    expected_after = {
        "width": 100, "height": 80, "status": "iris:zoom=1.000000;cell=1,1,1.000000",
        "pixels": [[0, 0, 0, 0], [94, 201, 98, 255],
                   [0, 0, 0, 0], [68, 1, 84, 255]],
    }
    if after != expected_after:
        raise BrowserRuntimeError(f"panned Rust heatmap differs: {after!r}")
    if automatic:
        drag_counts = client.execute(counts, ids)
        if not (1 <= drag_counts[0] and 2 <= drag_counts[1] <= drag_counts[0] + 1):
            raise BrowserRuntimeError(f"automatic drag counts differ: {drag_counts!r}")
        settle_canvas_input(client)
        if client.execute(counts, ids) != drag_counts:
            raise BrowserRuntimeError("automatic heatmap continued scheduling after drag")
    client.execute(start, [case])
    reset = client.execute(read, ids)
    if reset != expected_before:
        raise BrowserRuntimeError(f"reset Rust heatmap differs: {reset!r}")
    evidence = {"initial": before, "panned": after, "reset": reset}
    if not automatic:
        return evidence

    # Dispatch two deterministic DOM wheel events in one task. They exercise
    # the actual host metadata/admission path, but are not trusted hardware
    # input. This also covers engines lacking WebDriver's wheel source.
    wheel_burst = """
const canvas = document.getElementById(arguments[0]);
const rect = canvas.getBoundingClientRect();
for (let i = 0; i < 2; i++) {
  canvas.dispatchEvent(new WheelEvent('wheel', {
    deltaY: -175, deltaMode: 0, clientX: rect.left + 45, clientY: rect.top + 30,
    bubbles: true, cancelable: true
  }));
}
"""
    client.execute(wheel_burst, ids)
    _wait_for_text(
        client, status_id, "iris:zoom=2.013753;cell=1,1,1.000000",
        include=False, timeout_ms=10_000,
    )
    settle_canvas_input(client)
    zoomed = client.execute(read, ids)
    expected_zoom = {
        "width": 100, "height": 80, "status": "iris:zoom=2.013753;cell=1,1,1.000000",
        "pixels": [[253, 231, 37, 255], [253, 231, 37, 255],
                   [59, 82, 139, 255], [59, 82, 139, 255]],
    }
    if zoomed != expected_zoom or client.execute(counts, ids) != [1, 2]:
        raise BrowserRuntimeError(f"coalesced wheel frame differs: {zoomed!r}")
    client.execute("""
const canvas = document.getElementById(arguments[0]);
canvas.dispatchEvent(new KeyboardEvent('keydown', {
  key: 'Home', code: 'Home', bubbles: true, cancelable: true
}));
""", ids)
    _wait_for_text(
        client, status_id, expected_before["status"], include=False, timeout_ms=10_000,
    )
    settle_canvas_input(client)
    home = client.execute(read, ids)
    if home != expected_before or client.execute(counts, ids) != [2, 3]:
        raise BrowserRuntimeError(f"automatic Home reset differs: {home!r}")

    # Queue a frame and stop in the same browser task. Cancellation must
    # prevent any later tick from touching the stopped scene.
    client.execute(wheel_burst + "document.getElementById('canvas-stop').click();", ids)
    settle_canvas_input(client)
    stopped = client.execute(read, ids)
    final_counts = client.execute(counts, ids)
    if (stopped != (expected_before | {"status": "stopped"})
            or final_counts != [2, 3]):
        raise BrowserRuntimeError(f"cancelled frame mutated the stopped scene: {stopped!r}")
    return evidence | {
        "drag_counts": drag_counts, "coalesced_wheel": zoomed, "home": home,
        "stopped": stopped, "final_counts": final_counts,
        "wheel_and_key_provenance": "synthetic DOM; pointer drag trusted",
    }

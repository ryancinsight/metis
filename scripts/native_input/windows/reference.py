"""Compare the installed IME with a focused Win32 edit on a hosted desktop."""
import os
import sys
import time

from native_input.windows import focus, pointer, queue
from python_native_ime_host import (
    ENGLISH_KLID, IME_LAYOUTS, VK_ESCAPE, activate_layout, ascii_keys, ime_state,
    release_japanese_input, send_physical_keys,
)


def exercise(root: int, edit: int, layout: int) -> None:
    if os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted":
        raise RuntimeError("Requires a disposable Windows desktop")
    current, active, target = focus.focus_window(root)
    if not active and target == edit and os.environ.get("GITHUB_ACTIONS") == "true":
        pointer.activate_caption(root)
        current, active, target = focus.focus_window(root)
    if not active or target != edit or current != layout:
        raise RuntimeError(
            f"System edit activation failed: foreground={active}, focus={target == edit}, "
            f"Japanese layout={current == layout}"
        )
    fixture = IME_LAYOUTS["japanese"]
    print("System edit before input", ime_state(edit))
    send_physical_keys(ascii_keys(fixture["keys"]), layout)
    # Allow the text service to process the keys in a separate event
    # batch, as in the form's preedit UI Automation observation.
    time.sleep(0.5)
    focus.require_foreground(root, reactivate=False)
    # A synchronous mode query during preedit can block delivery of Return.
    send_physical_keys(fixture["commit_keys"], layout)

    # A synchronous query can overtake queued IME messages. Wait for the
    # transition within the reference EDIT's existing observation budget.
    def transitioned_to(expected: int) -> bool:
        deadline = time.monotonic() + 4
        while True:
            focus.require_foreground(root, reactivate=False)
            observed = queue.request(edit, 0x8001, 0, 0)
            if observed == expected:
                return True
            if observed > expected:
                raise RuntimeError("Unexpected system edit composition order")
            if time.monotonic() >= deadline:
                return False
            time.sleep(0.025)

    if not transitioned_to(2):
        raise RuntimeError("Return did not complete the system edit")
    send_physical_keys(ascii_keys(fixture["keys"]), layout)
    if not transitioned_to(3):
        raise RuntimeError("System edit did not begin the second composition")
    # Do not interrupt the second input batch after only its first letter.
    time.sleep(0.5)
    focus.require_foreground(root, reactivate=False)
    send_physical_keys((VK_ESCAPE,), layout)
    still_composing = not transitioned_to(4)
    print("System edit still composing after first Escape:", still_composing)
    if still_composing:
        focus.require_foreground(root, reactivate=False)
        send_physical_keys((VK_ESCAPE,), layout)
        if not transitioned_to(4):
            raise RuntimeError("Second Escape left the system edit composing")
    print("System edit after IME off", release_japanese_input(root, edit), flush=True)
    activate_layout(root, ENGLISH_KLID)


if __name__ == "__main__":
    exercise(*map(int, sys.argv[1:]))

"""Compare the installed IME with a focused Win32 edit on a hosted desktop."""
import os
import sys
import time

from native_input.windows import focus, queue
from python_native_ime_host import IME_LAYOUTS, VK_ESCAPE, ascii_keys, ime_state, send_physical_keys


def exercise(root: int, edit: int, layout: int) -> None:
    if os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted":
        raise RuntimeError("Requires a disposable Windows desktop")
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
    # Check the independent EDIT's count of unmatched WM_IME_STARTCOMPOSITION
    # events after the same separate input batches as the native form.
    def composing() -> bool:
        time.sleep(0.5)
        focus.require_foreground(root, reactivate=False)
        pending = queue.request(edit, 0x8001, 0, 0)
        if pending not in (0, 1):
            raise RuntimeError("Unbalanced system edit composition events")
        return bool(pending)

    if composing():
        raise RuntimeError("Return did not complete the system edit")
    send_physical_keys(ascii_keys(fixture["keys"]), layout)
    if not composing():
        raise RuntimeError("System edit did not begin the second composition")
    send_physical_keys((VK_ESCAPE,), layout)
    still_composing = composing()
    print("System edit still composing after first Escape:", still_composing)
    if still_composing:
        send_physical_keys((VK_ESCAPE,), layout)
        if composing():
            raise RuntimeError("Second Escape left the system edit composing")


if __name__ == "__main__":
    exercise(*map(int, sys.argv[1:]))

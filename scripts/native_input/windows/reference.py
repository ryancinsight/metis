"""Compare the installed IME with a focused Win32 edit on a hosted desktop."""
import os
import sys
import time

from native_input.windows import focus
from python_native_ime_host import IME_LAYOUTS, ascii_keys, ime_state, send_physical_keys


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
    keys = "konnichiha" if os.environ.get("METIS_REFERENCE_ORIGINAL") == "1" else fixture["keys"]
    send_physical_keys(ascii_keys(keys), layout)
    # Allow the text service to process the keys in a separate event
    # batch, as in the form's preedit UI Automation observation.
    time.sleep(0.5)
    focus.require_foreground(root, reactivate=False)
    print("System edit before Return", ime_state(edit))
    send_physical_keys(fixture["commit_keys"], layout)


if __name__ == "__main__":
    exercise(*map(int, sys.argv[1:]))

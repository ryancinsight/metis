"""Bounded synchronous flush of a Win32 window message queue."""
from __future__ import annotations
import ctypes
import time
from native_input.windows import abi


INPUT_FLUSH_TIMEOUT_MILLISECONDS = 1_000


def probe_budget(remaining_ns: int) -> int:
    """Whole milliseconds left for a read-only probe, capped at the usual bound."""
    return min(INPUT_FLUSH_TIMEOUT_MILLISECONDS, max(0, remaining_ns // 1_000_000))


def flush_window(handle: int, *, timeout_ms: int = INPUT_FLUSH_TIMEOUT_MILLISECONDS) -> None:
    request(handle, abi.WM_NULL, 0, 0, timeout_ms=timeout_ms)


def wait_for_window(handle: int, deadline_ns: int, phase: str) -> int:
    """Repeat only WM_NULL, never input. Return the number of timed-out probes."""
    timeouts = 0
    while budget := probe_budget(deadline_ns - time.monotonic_ns()):
        try:
            flush_window(handle, timeout_ms=budget)
        except OSError as error:
            if error.winerror != 1460:  # ERROR_TIMEOUT
                raise
            timeouts += 1
            # SMTO_ABORTIFHUNG can return before the requested interval.
            time.sleep(min(0.05, probe_budget(deadline_ns - time.monotonic_ns()) / 1000))
            continue
        if time.monotonic_ns() <= deadline_ns:
            return timeouts
        break
    raise TimeoutError(f"{phase}: window not ready after {timeouts} probe timeouts")


def request(handle: int, message: int, word: int, parameter: int, *,
            timeout_ms: int = INPUT_FLUSH_TIMEOUT_MILLISECONDS) -> int:
    """Deliver a scalar-only request and distinguish a zero result from timeout."""
    if not 0 < timeout_ms <= INPUT_FLUSH_TIMEOUT_MILLISECONDS:
        raise ValueError("Invalid window message timeout")
    user32 = ctypes.WinDLL("user32", use_last_error=True)
    user32.SendMessageTimeoutW.argtypes = [
        ctypes.c_void_p,
        ctypes.c_uint,
        ctypes.c_size_t,
        ctypes.c_ssize_t,
        ctypes.c_uint,
        ctypes.c_uint,
        ctypes.POINTER(ctypes.c_size_t),
    ]
    user32.SendMessageTimeoutW.restype = ctypes.c_ssize_t
    result = ctypes.c_size_t()
    ctypes.set_last_error(0)
    if not user32.SendMessageTimeoutW(
        handle,
        message,
        word,
        parameter,
        abi.SMTO_ABORT_IF_HUNG | abi.SMTO_BLOCK,
        timeout_ms,
        ctypes.byref(result),
    ):
        code = ctypes.get_last_error()
        if not code:
            raise OSError(f"message {message:#x}, command {word:#x} failed without a Win32 error code")
        cause = ctypes.WinError(code)
        raise OSError(cause.errno,
                      f"message {message:#x}, command {word:#x}, {timeout_ms} ms: {cause.strerror}",
                      None, code) from cause
    return result.value

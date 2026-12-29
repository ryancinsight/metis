"""Run the unchanged EDIT or kit on a temporary, visible WinSta0 desktop.

Only for a dispatched disposable runner. Never unlock, dismiss, close or
send input to a system surface. The child must prove desktop ownership
before starting the ordinary, foreground-guarded capture.
"""
import argparse
import ctypes as c
from ctypes import wintypes as w
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import uuid


def emit_report(report: Path) -> None:
    """Forward the child's bytes without a lossy console code-page round trip."""
    sys.stdout.buffer.write(report.read_bytes())
    sys.stdout.buffer.flush()


def require_runner():
    required = {"GITHUB_ACTIONS": "true", "RUNNER_ENVIRONMENT": "github-hosted",
                "GITHUB_REPOSITORY": "ryancinsight/metis", "GITHUB_EVENT_NAME": "workflow_dispatch",
                "GITHUB_REF": "refs/heads/verify/windows-ime-desktops", "RUNNER_OS": "Windows"}
    if sys.platform != "win32" or c.sizeof(c.c_void_p) != 8:
        raise RuntimeError("Requires a dispatched 64-bit hosted Windows test")
    for key, value in required.items():
        if os.environ.get(key) != value:
            raise RuntimeError(f"Requires a dispatched 64-bit hosted Windows test ({key})")


def require_session(expected, station, current, visible, session, state, flags):
    # WTSActive = 0 and WTS_SESSIONSTATE_UNLOCK = 1 on the supported images.
    if (station.casefold() != "winsta0" or current.casefold() != expected.casefold()
            or visible.casefold() != expected.casefold()
            or session <= 0 or state != 0 or flags != 1):
        raise RuntimeError("Requires an active, unlocked session on the expected input desktop")


class Startup(c.Structure):
    _fields_ = [("size", w.DWORD), ("reserved", w.LPWSTR), ("desktop", w.LPWSTR),
                ("title", w.LPWSTR), ("position_size_fill_flags", w.DWORD * 8),
                ("show", w.WORD), ("reserved_size", w.WORD), ("reserved_data", c.c_void_p),
                ("streams", w.HANDLE * 3)]


class Process(c.Structure):
    _fields_ = [("process", w.HANDLE), ("thread", w.HANDLE), ("pid", w.DWORD), ("tid", w.DWORD)]


class SessionHeader(c.Structure):
    # WTSINFOEXW.Data is an 8-byte-aligned union on x64 and Arm64. Only
    # read its level-1 prefix. No user, domain or session names are logged.
    _fields_ = [("level", w.DWORD), ("padding", w.DWORD), ("session", w.DWORD),
                ("state", w.DWORD), ("flags", w.LONG)]


def checked(result):
    if not result:
        raise c.WinError(c.get_last_error())
    return result


def bind(dll, name, result, *arguments):
    fn = getattr(dll, name)
    fn.restype, fn.argtypes = result, arguments
    return fn


class Desktop:
    SWITCH = 0x100
    READ = 0x01

    def __init__(self):
        user = c.WinDLL("user32", use_last_error=True)
        kernel = c.WinDLL("kernel32", use_last_error=True)
        terminal = c.WinDLL("wtsapi32", use_last_error=True)
        self.station = bind(user, "GetProcessWindowStation", w.HANDLE)
        self.thread = bind(kernel, "GetCurrentThreadId", w.DWORD)
        self.current = bind(user, "GetThreadDesktop", w.HANDLE, w.DWORD)
        self.open_input = bind(user, "OpenInputDesktop", w.HANDLE, w.DWORD, w.BOOL, w.DWORD)
        self.info = bind(user, "GetUserObjectInformationW", w.BOOL, w.HANDLE, c.c_int,
                         c.c_void_p, w.DWORD, c.POINTER(w.DWORD))
        self.query = bind(terminal, "WTSQuerySessionInformationW", w.BOOL, w.HANDLE, w.DWORD,
                          c.c_int, c.POINTER(c.c_void_p), c.POINTER(w.DWORD))
        self.free = bind(terminal, "WTSFreeMemory", None, c.c_void_p)
        self.create = bind(user, "CreateDesktopW", w.HANDLE, w.LPCWSTR, w.LPCWSTR, c.c_void_p,
                           w.DWORD, w.DWORD, c.c_void_p)
        self.switch = bind(user, "SwitchDesktop", w.BOOL, w.HANDLE)
        self.close = bind(user, "CloseDesktop", w.BOOL, w.HANDLE)
        self.launch = bind(kernel, "CreateProcessW", w.BOOL, w.LPCWSTR, w.LPWSTR, c.c_void_p,
                           c.c_void_p, w.BOOL, w.DWORD, c.c_void_p, w.LPCWSTR,
                           c.POINTER(Startup), c.POINTER(Process))
        self.wait = bind(kernel, "WaitForSingleObject", w.DWORD, w.HANDLE, w.DWORD)
        self.exit_code = bind(kernel, "GetExitCodeProcess", w.BOOL, w.HANDLE, c.POINTER(w.DWORD))
        self.release = bind(kernel, "CloseHandle", w.BOOL, w.HANDLE)

    def name(self, handle):
        buf = c.create_unicode_buffer(256)
        checked(self.info(checked(handle), 2, buf, c.sizeof(buf), None))
        return buf.value

    def verify(self, expected):
        input_desktop = checked(self.open_input(0, False, self.READ))
        try:
            visible = self.name(input_desktop)
        finally:
            checked(self.close(input_desktop))
        buffer, length = c.c_void_p(), w.DWORD()
        # WTS_CURRENT_SESSION, WTSSessionInfoEx
        checked(self.query(None, 0xffffffff, 25, c.byref(buffer), c.byref(length)))
        try:
            if length.value < c.sizeof(SessionHeader):
                raise RuntimeError("Missing session information")
            header = SessionHeader.from_address(buffer.value)
            if header.level != 1:
                raise RuntimeError("Unsupported session information")
            require_session(expected, self.name(self.station()), self.name(self.current(self.thread())),
                            visible, header.session, header.state, header.flags)
        finally:
            self.free(buffer)

    def exercise(self, name, control, report):
        info = Startup(size=c.sizeof(Startup), desktop="WinSta0\\" + name)
        process = Process()
        args = [sys.executable, "-I", "-B", "-S", __file__, control, "--inside", name, str(report)]
        line = c.create_unicode_buffer(subprocess.list2cmdline(args))
        checked(self.launch(sys.executable, line, None, None, False, subprocess.CREATE_NO_WINDOW,
                            None, None, c.byref(info), c.byref(process)))
        try:
            # The kit retains its own 180-second capture and 10-second exit
            # limits. Bound the enclosing desktop job separately.
            if self.wait(process.process, 250000) != 0:
                raise RuntimeError("Desktop test did not finish")
            status = w.DWORD()
            checked(self.exit_code(process.process, c.byref(status)))
            return status.value
        finally:
            checked(self.release(process.thread))
            checked(self.release(process.process))

    def run(self, control):
        self.verify("Default")
        original = checked(self.open_input(0, False, self.SWITCH | self.READ))
        try:
            if self.name(original).casefold() != "default":
                raise RuntimeError("Desktop changed before allocation")
            name = "Metis" + uuid.uuid4().hex
            # Read/write desktop objects, create windows and menus, enumerate, switch.
            test = checked(self.create(name, None, None, 0, self.READ | 2 | 4 | 0x40 | 0x80 | self.SWITCH, None))
            try:
                self.verify("Default")
                checked(self.switch(test))
                try:
                    with tempfile.TemporaryDirectory() as directory:
                        report = Path(directory) / "result.txt"
                        try:
                            return self.exercise(name, control, report)
                        finally:
                            if report.exists():
                                emit_report(report)
                finally:
                    checked(self.switch(original))
                    self.verify("Default")
                    print("Restored the original input desktop", flush=True)
            finally:
                checked(self.close(test))
        finally:
            checked(self.close(original))


def main():
    require_runner()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("control", choices=["reference", "package"])
    parser.add_argument("--inside", nargs=2)
    args = parser.parse_args()
    if not args.inside:
        return Desktop().run(args.control)
    name, report = args.inside
    with open(report, "x", encoding="utf-8") as output:
        try:
            Desktop().verify(name)
            print("Verified active, unlocked test desktop", file=output, flush=True)
            command = ["powershell.exe", "-NoProfile", "-File",
                       "scripts/native_input/windows/package/exercise.ps1", "-Control", args.control]
            return subprocess.run(command, stdout=output, stderr=subprocess.STDOUT, timeout=225,
                                  creationflags=subprocess.CREATE_NO_WINDOW).returncode
        except Exception:
            import traceback
            traceback.print_exc(file=output)
            return 1


if __name__ == "__main__":
    raise SystemExit(main())

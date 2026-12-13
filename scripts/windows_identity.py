"""Independent Windows checks for the actual portable and installed images."""

import ctypes
import pathlib
import struct

from windows_icon import validate_ico


def verify_shortcut_icon(location, target):
    """Accept shell inheritance or an explicit first icon of the verified EXE."""
    if location in ("", ",0"):
        return
    if isinstance(location, str):
        path, separator, index = location.rpartition(",")
        if separator and index == "0" and pathlib.PureWindowsPath(path) == target:
            return
    raise ValueError("Start Menu shortcut overrides the verified application icon")


def verify_icon(executable, source):
    """Read the Windows resource table as data, without executing the image."""
    ico = source.read_bytes()
    images = validate_ico(ico)
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    handle = ctypes.c_void_p
    word = ctypes.c_uint32
    bindings = (
        ("LoadLibraryExW", [ctypes.c_wchar_p, handle, word], handle),
        ("FindResourceW", [handle, handle, handle], handle),
        ("SizeofResource", [handle, handle], word),
        ("LoadResource", [handle, handle], handle),
        ("LockResource", [handle], handle),
        ("FreeLibrary", [handle], ctypes.c_int),
    )
    for name, args, result in bindings:
        function = getattr(kernel, name)
        function.argtypes = args
        function.restype = result

    def checked(value):
        if not value:
            raise ctypes.WinError(ctypes.get_last_error())
        return value

    def read(kind, ordinal, expected):
        entry = checked(kernel.FindResourceW(module, ordinal, kind))
        length = checked(kernel.SizeofResource(module, entry))
        if length != expected:
            raise ValueError(f"Incorrect resource size for {kind}/{ordinal}")
        address = checked(kernel.LockResource(checked(kernel.LoadResource(module, entry))))
        return ctypes.string_at(address, length)

    # LOAD_LIBRARY_AS_DATAFILE | LOAD_LIBRARY_AS_IMAGE_RESOURCE.
    module = checked(kernel.LoadLibraryExW(str(executable), None, 0x22))
    try:
        group = read(14, 1, 6 + 14 * len(images))
        if group[:6] != ico[:6]:
            raise ValueError("Executable icon header differs from the manifest ICO")
        for index, (edge, png) in enumerate(images):
            start = 6 + 14 * index
            offset = 6 + 16 * index
            ordinal, = struct.unpack_from("<H", group, start + 12)
            if (group[start:start + 12] != ico[offset:offset + 12]
                    or read(3, ordinal, len(png)) != png):
                raise ValueError(f"Executable icon differs at {edge} pixels")
        return [edge for edge, _ in images]
    finally:
        checked(kernel.FreeLibrary(module))


def verify_signature(workflow, label, path, thumbprint):
    """Check the requested leaf identity separately from SignTool's chain check."""
    literal = str(path).replace("'", "''")
    script = (
        "$ErrorActionPreference='Stop'; "
        f"$signature=Get-AuthenticodeSignature -LiteralPath '{literal}'; "
        "if ($signature.Status -ne 'Valid') {throw $signature.StatusMessage}; "
        "$signature.SignerCertificate.Thumbprint"
    )
    actual = workflow.run(f"signature-{label}", [
        "powershell.exe", "-NoProfile", "-NonInteractive", "-Command", script,
    ]).strip()
    if actual.casefold() != thumbprint.casefold():
        raise ValueError(f"Unexpected Authenticode signer on {label}")
    return actual

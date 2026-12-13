"""Independent Windows checks for the actual portable and installed images."""

import ctypes
import json
import os
import pathlib
import struct
import subprocess
import tempfile

from windows_icon import pack_ico, validate_ico


def verify_shortcut_icon(location, target):
    """Accept shell inheritance or an explicit first icon of the verified EXE."""
    if location in ("", ",0"):
        return
    if isinstance(location, str):
        path, separator, index = location.rpartition(",")
        if separator and index == "0" and pathlib.PureWindowsPath(path) == target:
            return
    raise ValueError("Start Menu shortcut overrides the verified application icon")


def verify_icon(executable, source, group_id=1):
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
        group = read(14, group_id, 6 + 14 * len(images))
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


def verify_default_icon(tool, mark):
    """Exercise all native entry points without a project ICO, then override it."""
    with tempfile.TemporaryDirectory(prefix="metis-default-icon-") as directory:
        root = pathlib.Path(directory)
        project = root / "project"
        target = root / "target"

        def run(*arguments):
            subprocess.run([tool, *arguments], cwd=root, check=True, timeout=60,
                           env=dict(os.environ, CARGO_TARGET_DIR=str(target)))

        run("init", project)
        manifest = project / "metis.json"
        app = json.loads(manifest.read_text(encoding="utf-8"))
        (project / app.pop("icon")).unlink()
        # The launched binary reports its own path, independent of Cargo layout.
        receipt = root / "entry.txt"
        (project / "app/src/main.rs").write_text(
            'fn main() { std::fs::write(std::env::args_os().nth(1).unwrap(), '
            'std::env::current_exe().unwrap().to_str().unwrap()).unwrap(); }',
            encoding="utf-8",
        )
        app["arguments"] = [str(receipt)]
        manifest.write_text(json.dumps(app), encoding="utf-8")
        run("dev", manifest, "--once")
        sizes = {"dev": verify_icon(pathlib.Path(receipt.read_text(encoding="utf-8")), mark)}
        for command in ("build", "package"):
            output = root / command
            run(command, manifest, output)
            inventory = json.loads((output / "inventory.json").read_text(encoding="utf-8"))
            sizes[command] = verify_icon(output / "app" / inventory["entry"], mark)
            if command == "package":
                installer = output / inventory["installer"]["file"]
                sizes["msi_bytes"] = verify_product_icon(installer, mark)
        override = project / "override.ico"
        override.write_bytes(pack_ico(validate_ico(mark.read_bytes())[1:3]))
        app["icon"] = override.name
        manifest.write_text(json.dumps(app), encoding="utf-8")
        output = root / "custom"
        run("build", manifest, output)
        sizes["custom"] = verify_icon(output / "app/metis-app.exe", override)
        # An application build script can own the resource independently of
        # the manifest. Relocate the group to ordinal 101 to catch checks
        # limited to group 1. Image ordinals stay unchanged.
        del app["icon"]
        manifest.write_text(json.dumps(app), encoding="utf-8")
        writer = pathlib.Path(__file__).resolve().parents[1] / "crates/metis-cli/src/manifest/icon/resource.rs"
        (project / "app/resource.rs").write_bytes(writer.read_bytes())
        (project / "app/build.rs").write_text(OWNED_ICON_BUILD, encoding="utf-8")
        output = root / "owned"
        run("build", manifest, output)
        sizes["owned"] = verify_icon(output / "app/metis-app.exe", override, group_id=101)
        return sizes


OWNED_ICON_BUILD = r"""
mod resource;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn main() -> Result<()> {
    let ico = include_bytes!("../override.ico");
    let mut bytes = resource::directory(ico)?.encode()?;
    let tag = [255, 255, 14, 0, 255, 255, 1, 0];
    let group = bytes.windows(tag.len()).rposition(|w| w == tag).expect("group 1");
    bytes[group + 6] = 101;
    let res = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("owned.res");
    std::fs::write(&res, bytes)?;
    println!("cargo:rustc-link-arg-bin=metis-app={}", res.display());
    Ok(())
}
"""


def verify_product_icon(installer, source):
    """Compare Installed Apps' selected stream, including its exact length."""
    api = ctypes.WinDLL("msi")
    word = ctypes.c_uint32
    pointer = ctypes.POINTER(word)
    string = ctypes.c_wchar_p
    for name, arguments in (
        ("MsiOpenDatabaseW", [string, string, pointer]),
        ("MsiDatabaseOpenViewW", [word, string, pointer]),
        ("MsiViewExecute", [word, word]),
        ("MsiViewFetch", [word, pointer]),
        ("MsiRecordReadStream", [word, word, ctypes.c_void_p, pointer]),
        ("MsiCloseHandle", [word]),
    ):
        function = getattr(api, name)
        function.argtypes = arguments
        function.restype = word

    def check(status):
        if status:
            raise ctypes.WinError(status)

    query = ("SELECT `Icon`.`Data` FROM `Icon`, `Property` "
             "WHERE `Icon`.`Name` = `Property`.`Value` "
             "AND `Property`.`Property` = 'ARPPRODUCTICON'")
    database, view, record = word(), word(), word()
    try:
        check(api.MsiOpenDatabaseW(str(installer), None, ctypes.byref(database)))
        check(api.MsiDatabaseOpenViewW(database, query, ctypes.byref(view)))
        check(api.MsiViewExecute(view, 0))
        check(api.MsiViewFetch(view, ctypes.byref(record)))
        expected = source.read_bytes()
        buffer = ctypes.create_string_buffer(len(expected) + 1)
        size = word(len(buffer))
        check(api.MsiRecordReadStream(record, 1, buffer, ctypes.byref(size)))
        if buffer.raw[:size.value] != expected:
            raise ValueError("Installed Apps icon differs from the selected ICO")
        return size.value
    finally:
        for handle in (record, view, database):
            if handle.value:
                api.MsiCloseHandle(handle)

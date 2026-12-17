"""Qualify the generated single-file starter through the existing WebDriver transport."""
from __future__ import annotations

import argparse
import json
import pathlib
import shutil
import sys
import tempfile
import time

from browser_protocol import BrowserRuntimeError, WebDriverClient
from browser_runtime import _wait_for_text, _write_trace
from browser_trace import BrowserEngine

# Safari's UI process can issue a WebContent sandbox extension only for paths
# it can read. The container temporary directory is inside that sandbox.
# $TMPDIR (/var/folders) and the Actions checkout are not, so navigating to
# them loads Safari's internal error page (protocol safari-resource:, title
# "Failed to open page") instead of the HTML document.
SAFARI_CONTAINER_TMP = pathlib.Path("Library/Containers/com.apple.Safari/Data/tmp")


def admission_parent(
    engine: BrowserEngine, home: pathlib.Path, temporary: pathlib.Path, platform: str
) -> pathlib.Path:
    """Return the directory whose file: URLs this engine can open."""
    if engine is BrowserEngine.WEBKIT and platform == "darwin":
        return home / SAFARI_CONTAINER_TMP
    return temporary


def _publish_readable(root: pathlib.Path) -> None:
    """Grant traversal and world-read so a sandboxed WebContent process can open the tree."""
    root.chmod(0o755)
    for path in root.rglob("*"):
        path.chmod(0o755 if path.is_dir() else 0o644)


def run(driver: str, engine: BrowserEngine, page: pathlib.Path, payload: bool = False, scientific: bool = False) -> dict:
    # The artifact directory contains the page alone: no sibling WASM,
    # JavaScript, styles or other resources can satisfy an accidental fetch.
    if page.is_symlink() or not page.is_file() or set(page.parent.iterdir()) != {page}:
        raise BrowserRuntimeError("offline qualification requires one isolated HTML artifact")
    # Keep the file scheme and single-file isolation requirement unchanged.
    parent = admission_parent(
        engine, pathlib.Path.home(), pathlib.Path(tempfile.gettempdir()), sys.platform
    )
    parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="metis-offline-", dir=parent) as directory:
        root = pathlib.Path(directory).resolve(strict=True)
        probe_dir = root / "probe"
        probe_dir.mkdir()
        probe = probe_dir / "plain.html"
        probe.write_text("<!doctype html><title>Metis file admission</title>", encoding="utf-8")
        package_dir = root / "package"
        package_dir.mkdir()
        staged = package_dir / "page.html"
        shutil.copyfile(page, staged)
        if engine is BrowserEngine.WEBKIT and sys.platform == "darwin":
            _publish_readable(root)
        return qualify(driver, engine, staged, probe, payload, scientific)


def qualify(
    driver: str,
    engine: BrowserEngine,
    page: pathlib.Path,
    probe: pathlib.Path,
    payload: bool,
    scientific: bool,
) -> dict:
    client = WebDriverClient(driver, 30.0)
    try:
        client.create_session(engine.resolve_webdriver_name(None))
        client.set_timeouts(30_000)
        client.set_window_rect(640, 480)
        client.navigate_local_html(probe)
        admission = client.execute("return {protocol:location.protocol,title:document.title};")
        if admission != {"protocol": "file:", "title": "Metis file admission"}:
            raise BrowserRuntimeError(f"browser rejected independent local-file control: {admission!r}")
        client.navigate_local_html(page)
        deadline = time.monotonic() + 15.0
        while True:
            state = client.execute(
                "return document.documentElement.getAttribute('data-metis-offline');"
            )
            if state == "ready":
                break
            if state == "failed" or time.monotonic() >= deadline:
                diagnostic = client.execute("""
return {
    protocol: location.protocol,
    title: document.title,
    ready_state: document.readyState,
    loader_present: !!document.getElementById('metis-offline-loader'),
    module_present: !!document.getElementById('metis-offline-module'),
    error: document.documentElement.getAttribute('data-metis-offline-error')
};
""")
                raise BrowserRuntimeError(
                    f"offline module did not initialize: {state!r}; diagnostic: {diagnostic!r}"
                )
            time.sleep(0.05)
        if scientific:
            expected = "scientific:6x4;cell=1,1,1.000000"
            _wait_for_text(
                client, "offline-data-status", expected, include=False, timeout_ms=10_000,
            )
            actual_pixels = client.execute("""
const c = document.getElementById('offline-scientific-canvas');
return {width:c.width,height:c.height,
        pixels:Array.from(c.getContext('2d').getImageData(0,0,c.width,c.height).data)};
""")
            upper = [94, 201, 98, 255] + [253, 231, 37, 255] * 2 + [0] * 12
            lower = [68, 1, 84, 255] + [59, 82, 139, 255] * 2 + [33, 145, 140, 255] * 3
            if actual_pixels != {"width": 6, "height": 4, "pixels": upper * 2 + lower * 2}:
                raise BrowserRuntimeError(f"scientific canvas differs from pixel oracle: {actual_pixels!r}")
        elif payload:
            # The independent Python struct encoding is the byte oracle.
            import hashlib
            import struct

            packet = struct.pack(
                "<8sII10dQ", b"IRIS-HM" + bytes([1]), 3, 2,
                1.0, 3.0, 9.0, 1.0, 3.0, 0.0, 0.25, 0.5, 0.75, 1.0, 0x7ff8000000000000,
            )
            expected = f"data:{len(packet)}:{hashlib.sha256(packet).hexdigest()}"
            _wait_for_text(
                client, "offline-data-status", expected, include=False, timeout_ms=10_000,
            )
        else:
            client.send_keys(client.find("#greet-input"), "Iris")
            client.click(client.find("#greet-button"))
            expected = "Hello, Iris! You've been greeted from Rust!"
            _wait_for_text(client, "greet-msg", expected, include=False, timeout_ms=10_000)
        observed = client.execute("""
const data = document.getElementById('metis-offline-data');
const status = document.getElementById(arguments[0]);
return {
    protocol: location.protocol,
    result: status.textContent,
    payloads_released: !document.getElementById('metis-offline-loader')
        && !document.getElementById('metis-offline-module'),
    data_consumed: data ? data.textContent === ''
        && data.getAttribute('data-metis-consumed') === 'true' : null,
    external_resources: performance.getEntriesByType('resource')
        .map(entry => entry.name)
        .filter(name => !name.startsWith('data:') && !name.startsWith('blob:'))
};
""", ["offline-data-status" if (payload or scientific) else "greet-msg"])
        if observed != {
            "protocol": "file:", "result": expected, "payloads_released": True,
            "data_consumed": True if (payload or scientific) else None, "external_resources": [],
        }:
            raise BrowserRuntimeError(f"offline page differs from its oracle: {observed!r}")
        return {"schema": 1, "status": "passed", "engine": engine.value,
                "bytes": page.stat().st_size, "file_admission": admission,
                "scientific_pixels": actual_pixels if scientific else None, **observed}
    finally:
        client.close()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", required=True, choices=[engine.value for engine in BrowserEngine])
    parser.add_argument("--driver-url", required=True)
    parser.add_argument("--page", required=True, type=pathlib.Path)
    parser.add_argument("--output", required=True, type=pathlib.Path)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--payload", action="store_true")
    modes.add_argument("--scientific", action="store_true")
    args = parser.parse_args()
    try:
        result = run(args.driver_url, BrowserEngine.parse(args.engine), args.page, args.payload, args.scientific)
    except (BrowserRuntimeError, OSError, ValueError) as error:
        _write_trace(args.output, {"schema": 1, "status": "failed", "error": str(error)})
        print(str(error))
        return 1
    _write_trace(args.output, result)
    print(json.dumps(result, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

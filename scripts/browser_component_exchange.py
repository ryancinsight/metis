"""Exercise edit invalidation and page teardown with a real loopback backend."""
from __future__ import annotations

import argparse
import contextlib
import pathlib
import subprocess
import urllib.parse

from browser_protocol import BrowserRuntimeError, StaticServer, WebDriverClient
from browser_runtime import _wait_for_text, _wait_quiet

PRINCIPAL = "66" * 16
DELAY_MS = 250
TIMEOUT_MS = 10000


@contextlib.contextmanager
def service(binary: pathlib.Path, origin: str):
    # The shipped workbench CSP grants this loopback WebSocket endpoint.
    number = 8765
    command = [str(binary.resolve()), "--metis-browser-service", origin.rstrip("/"),
               str(number), PRINCIPAL, "--response-delay-ms", str(DELAY_MS)]
    with subprocess.Popen(command, stderr=subprocess.PIPE, text=True) as process:
        try:
            endpoint = f"ws://127.0.0.1:{number}/socket"
            line = process.stderr.readline().strip()
            if line != f"browser_service_endpoint={endpoint}":
                raise BrowserRuntimeError(f"service did not bind the expected port: {line}")
            yield origin + "?" + urllib.parse.urlencode(
                {"endpoint": endpoint, "process": 42, "principal": PRINCIPAL})
        finally:
            if process.poll() is None:
                process.terminate()
                process.wait(timeout=5)


def verify(client: WebDriverClient, url: str) -> None:
    client.navigate(url)
    _wait_for_text(client, "metis-status", "Authorized backend session ready",
                   include=True, timeout_ms=TIMEOUT_MS)
    # Both actions run in the same browser turn, before any socket callback.
    pending = client.execute("""
        const byId = id => document.getElementById(id);
        byId("submit-calculation").click();
        const pending = byId("result-state").textContent;
        byId("weight-kg").value = "80";
        byId("weight-kg").dispatchEvent(new Event("input", {bubbles: true}));
        return pending;
    """)
    if "Request in progress" not in pending:
        raise BrowserRuntimeError(f"request did not start: {pending}")
    _wait_quiet(client, 4 * DELAY_MS)
    observed = client.execute("""
        return ["result-weight","result-metrics","metis-events","explorer-status","result-state"]
            .map(id => document.getElementById(id).textContent.trim());
    """)
    expected = ["80.00 kg", "Volume rate: unavailable", "Remote events: none",
                "Explorer: no backend results", "Authorized backend session ready"]
    if observed != expected:
        raise BrowserRuntimeError(f"edited view after first exchange: {observed!r}")
    client.click(client.find("#submit-calculation"))
    _wait_for_text(client, "result-state", "Backend result received", include=True,
                   timeout_ms=TIMEOUT_MS)
    # 80 kg * 0.5 mcg/(kg min) * 60 min/hr / (1000 mcg/mg * 4 mg/mL).
    result = client.execute("""
        return ["result-metrics","metis-events","explorer-status"]
            .map(id => document.getElementById(id).textContent.trim());
    """)
    if (result[0] != "Volume rate: 0.600000 mL/hr" or "rate=0.600000 ml/hr" not in result[1]
            or result[2] != "Explorer: 1 result retained"):
        raise BrowserRuntimeError(f"new calculation did not own the result: {result!r}")
    pending = client.execute("""
        document.getElementById("submit-calculation").click();
        const pending = document.getElementById("result-state").textContent;
        document.getElementById("metis-stop").click();
        document.getElementById("metis-websocket-endpoint").value = "";
        document.getElementById("metis-start").click();
        return pending;
    """)
    if "Request in progress" not in pending:
        raise BrowserRuntimeError("teardown did not interrupt a live request")
    _wait_quiet(client, 4 * DELAY_MS)
    remounted = client.execute("""
        return ["result-weight","result-metrics","metis-events","explorer-status"]
            .map(id => document.getElementById(id).textContent.trim());
    """)
    if remounted != ["72.50 kg", *expected[1:4]]:
        raise BrowserRuntimeError(f"remount retained work: {remounted!r}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--driver-url", required=True)
    parser.add_argument("--app", type=pathlib.Path, required=True)
    parser.add_argument("--serve-dir", type=pathlib.Path, default=pathlib.Path("output/browser"))
    args = parser.parse_args()
    client = WebDriverClient(args.driver_url, 20)
    try:
        client.create_session("chrome", 1000, headless=True)
        client.set_timeouts(TIMEOUT_MS)
        with StaticServer(args.serve_dir) as origin, service(args.app, origin) as url:
            verify(client, url)
    finally:
        client.close()


if __name__ == "__main__":
    main()

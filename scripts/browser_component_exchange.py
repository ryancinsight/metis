"""Exercise edit invalidation and page teardown with a real loopback backend."""
from __future__ import annotations

import argparse
import contextlib
import pathlib
import queue
import threading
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
            ready = queue.Queue(maxsize=1)
            reader = threading.Thread(
                target=lambda: ready.put(process.stderr.readline(1024).strip()), daemon=True)
            reader.start()
            try:
                line = ready.get(timeout=TIMEOUT_MS / 1000)
            except queue.Empty as error:
                raise BrowserRuntimeError("timed out waiting for the loopback service") from error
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
    # Exercise revocation before the first poll. The backend audit ID below
    # proves that the page nevertheless sent and drained the first exchange.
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
    _wait_for_text(client, "result-state", "Authorized backend session ready",
                   include=True, timeout_ms=TIMEOUT_MS)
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
    if (result[0] != "Volume rate: 0.600000 mL/hr" or "#5 (audit=5 rate=0.600000 ml/hr drug=2.400000 mg/hr)" not in result[1]
            or result[2] != "Explorer: 1 result retained"):
        raise BrowserRuntimeError(f"new calculation did not own the result: {result!r}")
    verify_local_rejection(client)
    verify_invalid_fields(client, client.execute('return document.getElementById("metis-events").textContent;'))
    # Observe the native send returning on the live socket. Defer teardown
    # until Rust has yielded so this also covers cancellation after dispatch.
    pending = client.execute_async("""
        const done = arguments[arguments.length - 1];
        const send = WebSocket.prototype.send;
        WebSocket.prototype.send = function(frame) {
            const result = send.call(this, frame);
            WebSocket.prototype.send = send;
            queueMicrotask(() => {
                const status = document.getElementById("result-state").textContent;
                document.getElementById("metis-stop").click();
                document.getElementById("metis-websocket-endpoint").value = "";
                document.getElementById("metis-start").click();
                done(status);
            });
            return result;
        };
        document.getElementById("submit-calculation").click();
    """)
    if "Request in progress" not in pending:
        raise BrowserRuntimeError("teardown did not interrupt a live exchange")
    _wait_quiet(client, 4 * DELAY_MS)
    remounted = client.execute("""
        return ["result-weight","result-metrics","metis-events","explorer-status"]
            .map(id => document.getElementById(id).textContent.trim());
    """)
    if remounted != ["72.50 kg", *expected[1:4]]:
        raise BrowserRuntimeError(f"remount retained work: {remounted!r}")


def verify_local_rejection(client: WebDriverClient) -> None:
    """An unencodable length is rejected before consuming an audit sequence."""
    previous = client.execute("""
        const capabilities = document.getElementById("metis-capabilities").textContent;
        const field = document.getElementById("patient-id");
        field.value = "x".repeat(65536);
        field.dispatchEvent(new Event("input", {bubbles:true}));
        document.getElementById("submit-calculation").click();
        return capabilities;
    """)
    _wait_for_text(client, "result-state", "Input rejected", include=True, timeout_ms=TIMEOUT_MS)
    observed = client.execute("""
        const field = document.getElementById("patient-id");
        field.value = "PT-CORRECTED";
        field.dispatchEvent(new Event("input", {bubbles:true}));
        return [document.getElementById("metis-capabilities").textContent,
                document.getElementById("submit-calculation").disabled];
    """)
    if observed != [previous, False]:
        raise BrowserRuntimeError(f"lost the client after local rejection: {observed}")
    client.click(client.find("#submit-calculation"))
    _wait_for_text(client, "result-state", "Backend result received", include=True,
                   timeout_ms=TIMEOUT_MS)
    _wait_for_text(client, "metis-events", "#6 (audit=6 rate=0.600000 ml/hr", include=True,
                   timeout_ms=TIMEOUT_MS)


def verify_invalid_fields(client: WebDriverClient, last_event: str) -> None:
    """Keep prior accepted rows but never submit a hidden stale numeric value."""
    pending = client.execute("""
        const el = id => document.getElementById(id);
        window.changeField = (id, value) => {
            el(id).value = value;
            el(id).dispatchEvent(new Event("input", {bubbles:true}));
        };
        el("submit-calculation").click();
        const state = el("result-state").textContent;
        changeField("weight-kg", "");
        changeField("concentration-mg-ml", "");
        changeField("target-dose", "0.75");
        return state;
    """)
    if "Request in progress" not in pending:
        raise BrowserRuntimeError("invalid edit did not interrupt a request")
    # The prior result must remain in the explorer as the second edit drains.
    _wait_quiet(client, 4 * DELAY_MS)
    for weight, field, label in (
        ("", "weight-kg", "Weight (kg)"),
        ("60", "concentration-mg-ml", "Drug concentration (mg/mL)"),
    ):
        observed = client.execute("""
            const el = id => document.getElementById(id);
            changeField("weight-kg", arguments[0]);
            el("metis-form").dispatchEvent(new Event("submit", {bubbles:true, cancelable:true}));
            return [el("submit-calculation").disabled, el("result-state").textContent,
                    el("result-metrics").textContent, el("metis-events").textContent,
                    el("explorer-status").textContent, el("metis-status").textContent,
                    Array.from(el("metis-form").querySelectorAll('[aria-invalid="true"]'), n => n.id)];
        """, [weight])
        message = f"Input rejected. Enter a number for {label}. [ERR_NUMERIC_INSTABILITY]"
        if observed != [True, message, "Volume rate: unavailable", last_event,
                        "Explorer: 2 results retained", message, [field]]:
            raise BrowserRuntimeError(f"incorrect invalid form feedback or state: {observed!r}")
    client.execute('changeField("concentration-mg-ml", "3");')
    _wait_for_text(client, "result-state", "Authorized backend session ready",
                   include=True, timeout_ms=TIMEOUT_MS)
    client.click(client.find("#submit-calculation"))
    _wait_for_text(client, "result-state", "Backend result received", include=True,
                   timeout_ms=TIMEOUT_MS)
    if client.execute("""return !!document.querySelector('#metis-form [aria-invalid="true"]');"""):
        raise BrowserRuntimeError("form still marks a repaired field invalid")
    # 60 kg * 0.75 mcg/(kg min) * 60 min/hr / (1000 mcg/mg * 3 mg/mL).
    repaired = client.execute("""
        return ["result-metrics", "metis-events", "explorer-status"]
            .map(id => document.getElementById(id).textContent.trim());
    """)
    if (repaired[0] != "Volume rate: 0.900000 mL/hr" or "#8 (audit=8 rate=0.900000 ml/hr" not in repaired[1]
            or repaired[2] != "Explorer: 3 results retained"):
        raise BrowserRuntimeError(f"incorrect corrected form outcome: {repaired!r}")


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

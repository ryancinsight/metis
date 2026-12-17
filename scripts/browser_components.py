"""Build and inspect the keyed ownership example with a real browser."""
from __future__ import annotations

import argparse
import shutil

import browser
from browser_protocol import BrowserRuntimeError, StaticServer, WebDriverClient
from browser_trace import BrowserEngine

OUTPUT = browser.OUTPUT / "ownership"


def build() -> None:
    browser.cargo(["build", "--locked", "-p", "metis-starter", "--lib", "--example",
                   "ownership", "--target", "wasm32-unknown-unknown", "--release"])
    shutil.copytree(browser.ROOT / "crates/metis-starter/frontend", OUTPUT, dirs_exist_ok=True)
    for artifact in ("metis_starter.wasm", "examples/ownership.wasm"):
        browser.run([browser.wasm_bindgen(), str(browser.wasm_artifact(artifact)),
                     "--target", "web", "--out-dir", str(OUTPUT)])
    # Keep the test exports separate from the shipping loader and application.
    (OUTPUT / "fixture.html").write_text(
        '<!doctype html><html lang="en"><title>Ownership</title><body>'
        '<form id="greet-form"><input id="greet-input"><output id="greet-msg"></output></form>'
        '<section id="owners"></section></body></html>', encoding="utf-8")


def verify(client: WebDriverClient, origin: str) -> None:
    client.navigate(origin)
    greeting = client.execute_async("""
        const done = arguments[arguments.length - 1];
        const form = document.getElementById("greet-form");
        const submit = () => {
            document.getElementById("greet-input").value = "  Ada 東京 ";
            form.requestSubmit();
            done(document.getElementById("greet-msg").textContent);
        };
        if (form.dataset.metisReady === "true") submit();
        else {
            const listener = new MutationObserver(() => {
                listener.disconnect();
                submit();
            });
            listener.observe(form, {attributes:true, attributeFilter:["data-metis-ready"]});
        }
    """)
    if greeting != "Hello,   Ada 東京 ! You've been greeted from Rust!":
        raise BrowserRuntimeError(f"starter greeting changed: {greeting!r}")
    for focus in ("row1", "row2", "greet-input"):
        client.navigate(origin + "fixture.html")
        verify_focus(client, focus)


def verify_focus(client: WebDriverClient, focus: str) -> None:
    loaded = client.execute_async("""
        const done = arguments[arguments.length - 1];
        import("./ownership.js").then(async module => {
            await module.default();
            window.advance = module.advance;
            done(typeof window.advance);
        }).catch(error => done(String(error)));
    """)
    if loaded != "function":
        raise BrowserRuntimeError(f"ownership module did not load: {loaded!r}")
    for starter in (False, True):
        for step, names in enumerate((["Ada", "Lin"], ["Lin", "Ada"], ["Lin"], ["Lin", "Eve"], [])):
            observed = client.execute("""
                const [starter, step, focus] = arguments;
                if (step === 1) document.getElementById(focus).focus();
                window.advance(starter, step);
                const nodes = Array.from(document.querySelectorAll("#owners button"));
                if (step === 0) window.originals = nodes;
                return [nodes.map(node => node.textContent), document.activeElement.id,
                        nodes.map(node => window.originals.indexOf(node)),
                        window.originals.map(node => node.isConnected)];
            """, [starter, step, focus])
            expected = [f"Hello, {name}! You've been greeted from Rust!" for name in names] if starter else names
            active = "row1" if step == 0 else focus
            if (active == "row1" and step >= 2) or (active == "row2" and step == 4):
                active = ""
            identities = ([0, 1], [1, 0], [1], [1, -1], [])[step]
            if observed != [expected, active, identities, [step < 2, step < 4]]:
                raise BrowserRuntimeError(f"ownership divergence at starter={starter}, step={step}: {observed}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--build", action="store_true")
    parser.add_argument("--engine", choices=[engine.value for engine in BrowserEngine])
    parser.add_argument("--driver-url")
    parser.add_argument("--headless", action="store_true")
    args = parser.parse_args()
    if args.build:
        build()
        return
    if not args.driver_url or not args.engine:
        parser.error("the DOM probe requires --driver-url and --engine")
    client = WebDriverClient(args.driver_url, 20)
    try:
        client.create_session(BrowserEngine(args.engine).webdriver_name, headless=args.headless)
        client.set_timeouts(10000)
        with StaticServer(OUTPUT) as origin:
            verify(client, origin)
    finally:
        client.close()


if __name__ == "__main__":
    main()

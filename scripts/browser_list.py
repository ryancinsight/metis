"""Verify keyed options, selection and subscription lifetime against a linear layout."""
from __future__ import annotations

import argparse
from pathlib import Path

import browser
from browser_protocol import BrowserRuntimeError, StaticServer, WebDriverClient
from browser_trace import BrowserEngine

OUTPUT = browser.OUTPUT / "list"
PAGE = """<!doctype html><html lang="en"><meta charset="utf-8">
<title>Métis • Results</title>
<style>
body {font: 16px/24px system-ui; color:#18354b; margin:32px; max-width:32rem}
h1 {font-size:24px; font-weight:600; margin:0 0 16px}
#results:focus {outline:2px solid #246b90; outline-offset:4px}
[role=option] {padding-block:20px; min-height:44px}
[role=option] > div {padding-left:16px; height:calc(100% - 4px); overflow:clip; background:#e6f0f9}
[role=option][aria-selected=true] > div {background:#b6d8ff; font-weight:600}
[role=option][data-last=true] > div {height:100%}
</style><h1 id="title"></h1><div id="results"></div>
<script type="module">
import init, {Example} from "./keyed_list.js";
await init();
const count = Number(new URL(location.href).searchParams.get("count") || 10000);
document.querySelector("#title").textContent = count.toLocaleString("en-US") + " results";
window.example = new Example(count);
window.previous = new Map();
document.querySelector("#results").focus();
</script></html>"""


def build() -> None:
    browser.cargo(["build", "--locked", "-p", "metis-web", "--example", "keyed_list",
                   "--target", "wasm32-unknown-unknown", "--release"])
    OUTPUT.mkdir(parents=True, exist_ok=True)
    browser.run([browser.wasm_bindgen(), str(browser.wasm_artifact("examples/keyed_list.wasm")),
                 "--target", "web", "--out-dir", str(OUTPUT)])
    (OUTPUT / "index.html").write_text(PAGE, encoding="utf-8")


OBSERVE = """
const [action, delta, mode, ctrl] = arguments;
const list = document.querySelector("#results");
const changes = new MutationObserver(() => {});
changes.observe(list.firstElementChild, {childList:true});
let consumed = false;
if (action === "wheel" || action[0] === action[0].toUpperCase()) {
    const common = {bubbles:true, cancelable:true, ctrlKey:ctrl};
    const event = action === "wheel"
        ? new WheelEvent("wheel", {...common, deltaY:delta, deltaMode:mode})
        : new KeyboardEvent("keydown", {...common, key:action});
    consumed = !list.dispatchEvent(event);
} else if (action === "margin") {
    list.querySelector("[role=option] > div").style.marginTop = "16px";
} else if (action !== "initial") window.example.edit(action);
const track = list.firstElementChild;
const bounds = list.getBoundingClientRect();
const current = new Map();
// Check the spacer edges in their containing block. In Firefox a far
// offscreen DOMRect top of -1183657 can report -1183657.125. Do not
// add that rounded viewport coordinate to a separately rounded height.
const before = track.firstElementChild, after = track.lastElementChild;
if (before.offsetParent !== track || after.offsetParent !== track ||
    before.offsetTop + before.offsetHeight !== 0 || after.offsetTop !== track.offsetHeight)
    throw new Error("misplaced spacers at " + action);
const rows = Array.from(track.querySelectorAll("[role=option]"), node => {
    const rect = node.getBoundingClientRect();
    const key = +node.dataset.key;
    current.set(key,node);
    if (window.previous.has(key) && window.previous.get(key) !== node)
        throw new Error("rebuilt visible option " + key);
    return [key, node.id, node.textContent, rect.top-bounds.top, rect.height,
            +node.getAttribute("aria-posinset"), +node.getAttribute("aria-setsize"),
            node.getAttribute("aria-selected")];
});
for (const [key,node] of window.previous)
    if (!current.has(key) && node.isConnected) throw new Error("retained offscreen option");
const unchanged = [...current.keys()].join() === [...window.previous.keys()].join();
const records = changes.takeRecords();
changes.disconnect();
if (unchanged && records.length) throw new Error("reconnected unchanged options at " + action);
window.previous = current;
const d = list.dataset;
return [rows, bounds.height, +d.offset, before.getBoundingClientRect().height,
        after.getBoundingClientRect().height, track.children.length,
        +d.scans, +d.builds, +d.subscriptions, JSON.parse(d.listeners),
        document.activeElement === list, list.getAttribute("aria-activedescendant"),
        list.scrollTop, consumed];
"""


class Journey:
    """Full-model oracle. No window index or application positions are consulted."""

    def __init__(self, client: WebDriverClient, origin: str, count: int):
        self.client = client
        client.navigate(f"{origin}?count={count}")
        ready = client.execute_async("""
            const done = arguments[arguments.length - 1];
            const ready = () => window.example ? done(true) : setTimeout(ready, 10);
            ready();
        """)
        if not ready:
            raise BrowserRuntimeError("keyed list failed to mount")
        self.model = [(k, (24, 48, 96, 36, 72)[k % 5] + (4 if k+1 < count else 0))
                      for k in range(count)]
        self.height = 500
        self.scans = count
        self.previous: set[int] = set()
        self.builds = 0
        self.selected: int | None = None
        self.check("initial", 0)

    def check(self, action: str, offset: int, delta: float = 0, mode: int = 0,
              ctrl: bool = False) -> None:
        if action in ("prepend", "reorder", "remove", "empty"):
            self.scans += len(self.model)
        actual = self.client.execute(OBSERVE, [action, delta, mode, ctrl])
        y = -offset
        visible = []
        before = after = 0
        for i, (key, h) in enumerate(self.model):
            if y+h <= 0:
                before += h
            elif self.height and y < self.height:
                visible.append([key, f"result-{key}", f"Row {key}", y, h, i+1,
                                len(self.model), str(key == self.selected).lower()])
            else:
                after += h
            y += h
        keys = {row[0] for row in visible}
        self.builds += len(keys - self.previous)
        self.previous = keys
        active = f"result-{self.selected}" if self.selected in keys else ""
        consumed = (action == "wheel" or action[0].isupper()) and not ctrl
        expected = [visible, self.height, offset, before, after, len(keys)+2,
                    self.scans, self.builds, len(keys), sorted(keys), True, active, 0, consumed]
        if actual != expected:
            raise BrowserRuntimeError(f"{action} mismatch: expected {expected}, observed {actual}")


def check_limits(client: WebDriverClient) -> None:
    result = client.execute("""
        const root = document.querySelector("#results");
        const maximum = 2 ** 23;
        const old = root.outerHTML;
        const denied = !example.boundary(true, 500) && root.outerHTML === old
            && !example.boundary(false, maximum + 1) && root.outerHTML === old;
        const accepted = example.boundary(false, 500);
        const option = root.querySelector("[role=option]");
        const top = root.getBoundingClientRect().top;
        const bottom = option.getBoundingClientRect().bottom;
        const last = [option.id, bottom - top, root.querySelectorAll("[role=option]").length];
        return [denied, accepted, last, example.boundary(false, maximum),
                root.getBoundingClientRect().height];
    """)
    if result != [True, True, ["limit-127", 500, 1], True, 2 ** 23]:
        raise BrowserRuntimeError(f"CSS coordinate boundary mismatch: {result}")


def verify(client: WebDriverClient, origin: str, capture: Path | None) -> None:
    small = Journey(client, origin, 10_000)
    small.check("margin", 0)
    small.check("wheel", 532_800, 532_800)
    small.selected = 9000
    small.check("ArrowDown", 532_800)
    if capture:
        capture.write_bytes(client.screenshot())
    small.check("wheel", 532_800, 0.5)
    small.check("wheel", 532_801, 0.5)
    small.check("wheel", 532_777, -1, 1)
    small.check("wheel", 533_277, 1, 2)
    small.check("wheel", 533_277, -500, ctrl=True)
    small.selected = 8999
    small.check("ArrowUp", 532_724)
    small.selected = 9000
    small.check("ArrowDown", 532_724)
    check_limits(client)
    large = Journey(client, origin, 20_000)
    large.check("jump", 1_065_600)
    large.check("wheel", 1_065_613, 13)
    large.selected = 18_000
    large.check("ArrowDown", 1_065_613)
    large.model.insert(0, (20_000, 53))
    large.check("prepend", 1_065_666)
    large.model.insert(18_002, large.model.pop(18_003))
    large.check("reorder", 1_065_666)
    large.height = 311
    large.check("resize", 1_065_666)
    large.model[1] = (0, 47)
    large.check("measure", 1_065_685)
    large.model[18_001] = (18_000, 10)
    large.check("shrink", 1_065_681)
    large.model.pop(18_001)
    large.selected = None
    large.check("remove", 1_065_672)
    large.selected = 18_002
    large.check("ArrowDown", 1_065_672)
    end = sum(h for _, h in large.model) - large.height
    large.check("End", end)
    large.check("PageUp", end - large.height)
    large.check("PageDown", end)
    large.check("Home", 0)
    large.height = 0
    large.check("collapse", 0)
    large.model.clear()
    large.selected = None
    large.check("empty", 0)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--build", action="store_true")
    parser.add_argument("--engine", choices=[engine.value for engine in BrowserEngine])
    parser.add_argument("--driver-url")
    parser.add_argument("--headless", action="store_true")
    parser.add_argument("--capture", type=Path)
    args = parser.parse_args()
    if args.build:
        build()
        return
    if not args.driver_url or not args.engine:
        parser.error("the browser journey requires --driver-url and --engine")
    client = WebDriverClient(args.driver_url, 20)
    try:
        client.create_session(BrowserEngine(args.engine).webdriver_name, headless=args.headless)
        client.set_timeouts(10000)
        if args.capture:
            client.set_window_rect(680, 800)
        with StaticServer(OUTPUT) as origin:
            verify(client, origin, args.capture)
    finally:
        client.close()


if __name__ == "__main__":
    main()

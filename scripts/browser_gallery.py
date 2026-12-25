"""Build and drive the same localized export panel as the software host."""
from __future__ import annotations

import argparse
import shutil
from pathlib import Path

import browser
from browser_protocol import BrowserRuntimeError, StaticServer, WebDriverClient
from browser_trace import BrowserEngine

OUTPUT = browser.OUTPUT / "gallery"
SOURCE = browser.ROOT / "crates/metis-starter/examples/localized_gallery"
FONT = browser.ROOT / "crates/metis-platform/fonts"


def build() -> None:
    browser.cargo(["build", "--locked", "-p", "metis-starter", "--example", "localized_gallery",
                   "--target", "wasm32-unknown-unknown", "--release"])
    OUTPUT.mkdir(parents=True, exist_ok=True)
    browser.run([browser.wasm_bindgen(), str(browser.wasm_artifact("examples/localized_gallery.wasm")),
                 "--target", "web", "--out-dir", str(OUTPUT)])
    shutil.copyfile(SOURCE / "index.html", OUTPUT / "index.html")
    for name in ("AtkinsonHyperlegible-Regular.ttf", "OFL.txt", "mplus/MPLUS1p-Regular.ttf",
                 "mplus/OFL.txt"):
        (OUTPUT / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(FONT / name, OUTPUT / name)


class GalleryClient(WebDriverClient):
    def accessible_name(self, element: str) -> str:
        """Use the browser's accessible name computation, including live regions."""
        path = self._session_path(f"element/{self._element_component(element)}/computedlabel")
        return self._request("GET", path)


# Observe actual text fragments, including the last line. Scroll dimensions
# alone miss clipped ancestors and text whose entire run is off the start edge.
OBSERVE = """
const main = document.querySelector("main");
const area = main.getBoundingClientRect();
let bottom = area.top;
const rows = [...main.children].filter(n => n.getClientRects().length).map(n => {
    const b = n.getBoundingClientRect(), s = getComputedStyle(n);
    const range = document.createRange();
    range.selectNodeContents(n);
    const fragments = [...range.getClientRects()];
    const contained = fragments.length && fragments.every(r =>
        r.width > 0 && r.height > 0 && r.left >= b.left + 2 && r.right <= b.right - 2 &&
        r.top >= b.top + 2 && r.bottom <= b.bottom - 2);
    if (!contained || b.left < area.left || b.right > area.right || b.top < bottom ||
        b.bottom > area.bottom || b.height < 44 || n.scrollWidth > n.clientWidth ||
        n.scrollHeight > n.clientHeight || s.visibility !== "visible" || s.opacity !== "1")
        throw new Error("clipped, hidden or overlapping row " + n.id);
    bottom = b.bottom;
    // These rows have one script, no surrogate pairs or combining marks,
    // and no ligatures. Check every non-space glyph on each visual line.
    let previous, lines = 0;
    for (let i = 0; i < n.textContent.length; i++) {
        if (n.textContent[i] === " ") continue;
        range.setStart(n.firstChild, i);
        range.setEnd(n.firstChild, i+1);
        const glyph = range.getBoundingClientRect();
        if (!glyph.width || !glyph.height) throw new Error("invisible glyph in " + n.id);
        if (!previous || glyph.top > previous.top) lines++;
        else if (glyph.top !== previous.top ||
                 (s.direction === "rtl" ? glyph.left >= previous.left : glyph.left <= previous.left))
            throw new Error("wrong glyph order in " + n.id);
        previous = glyph;
    }
    return [n.id, n.innerText.replace(/\\s+/g," ").trim(), n.lang, s.direction,
        !!n.disabled, s.color, s.backgroundColor,
        s.borderTopColor, document.activeElement === n,
        lines];
});
return [area.width, main.dataset.last, Number(main.dataset.count), main.dataset.missing,
    main.scrollWidth <= main.clientWidth, rows];
"""

EN = ["Export selected items to the workspace archive", "Dismiss message", "Switch language",
      "High contrast", "Standard contrast", "Select an item before exporting"]
HE = ["ייצוא הפריטים שנבחרו לארכיון של סביבת העבודה", "סגירת ההודעה", "החלפת שפה",
      "ניגודיות גבוהה", "ניגודיות רגילה", "יש לבחור פריט לפני הייצוא"]
IDS = ("export", "dismiss", "language", "contrast", "error")


def expected_view(width: int, count: int, last: str, focus: str, *,
                  hebrew: bool = False, high: bool = False, error: bool = False, missing: bool = False) -> list:
    if high:
        paper, edge, ring = (0, 0, 0), (255, 255, 255), (255, 255, 0)
        ink, muted, alert = (255, 255, 255), (192, 192, 192), (255, 188, 128)
    else:
        paper, edge, ring = (255, 255, 255), (148, 166, 187), (0, 84, 180)
        ink, muted, alert = (24, 45, 66), (88, 99, 115), (158, 31, 45)
    expected = []
    for i, key in enumerate(IDS):
        if key == "error" and not error:
            continue
        rtl = hebrew and not (key == "export" and missing)
        disabled = key == "dismiss" and not error
        name = (HE if rtl else EN)[(0, 1, 2, 4 if high else 3, 5)[i]]
        color = alert if key == "error" else muted if disabled else ink
        lines = {"export": 3, "error": 2}.get(key, 1) if width == 216 else 1
        expected.append([key, name, "he" if rtl else "en", "rtl" if rtl else "ltr",
                         disabled, f"rgb{color}", f"rgb{paper}", f"rgb{ring if focus == key else edge}",
                         focus == key, lines])
    return [width, last, count, EN[0] if missing and hebrew else "", True, expected]


def check(client: GalleryClient, width: int, count: int, last: str, focus: str, **state: bool) -> None:
    wanted = expected_view(width, count, last, focus, **state)
    for key, name, *_ in wanted[-1]:
        accessible = client.accessible_name(client.find("#" + key))
        if accessible != name:
            raise BrowserRuntimeError(f"{key} accessible name {accessible!r}, expected {name!r}")
    actual = client.execute(OBSERVE)
    if actual != wanted:
        raise BrowserRuntimeError(f"gallery after {count} actions: expected {wanted!r}, observed {actual!r}")


def verify(client: GalleryClient, origin: str, capture: Path | None) -> None:
    for width, missing in ((216, False), (480, False), (216, True)):
        client.navigate(origin + ("?missing" if missing else ""))
        ready = client.execute_async("""
            const [width, done] = arguments;
            document.querySelector("main").style.width = width + "px";
            window.ready.then(() => done(true), e => done(String(e)));
        """, [width])
        if ready is not True:
            raise BrowserRuntimeError(f"gallery startup failed: {ready!r}")
        buttons = {key: client.find("#" + key) for key in IDS[:-1]}
        check(client, width, 0, "", "export")
        client.execute('document.querySelector("#dismiss").focus()')
        check(client, width, 0, "", "export")
        client.click(buttons["dismiss"])
        # A pointer can blur the active button. The disabled target must
        # neither acquire focus nor dispatch an action.
        if client.execute('return [document.activeElement.id, document.querySelector("main").dataset.count]') not in (
                ["export", "0"], ["", "0"]):
            raise BrowserRuntimeError("disabled button received focus or delivered a command")
        client.click(buttons["language"])
        check(client, width, 1, "language", "language", hebrew=True, missing=missing)
        if missing:
            client.click(buttons["export"])
            check(client, width, 2, "export", "export", hebrew=True, error=True, missing=True)
            continue
        client.click(buttons["contrast"])
        check(client, width, 2, "contrast", "contrast", hebrew=True, high=True)
        client.click(buttons["export"])
        check(client, width, 3, "export", "export", hebrew=True, high=True, error=True)
        if capture and width == 216:
            capture.write_bytes(client.element_screenshot(client.find("main")))
        client.click(buttons["dismiss"])
        check(client, width, 4, "dismiss", "export", hebrew=True, high=True)
        client.key_press("Enter")
        check(client, width, 5, "export", "export", hebrew=True, high=True, error=True)
        client.click(buttons["language"])
        check(client, width, 6, "language", "language", high=True, error=True)
        client.click(buttons["contrast"])
        check(client, width, 7, "contrast", "contrast", error=True)
        client.click(buttons["dismiss"])
        check(client, width, 8, "dismiss", "export")
        client.key_press("Enter")
        check(client, width, 9, "export", "export", error=True)
        if buttons != {key: client.find("#" + key) for key in buttons}:
            raise BrowserRuntimeError("language or theme switch replaced a bound control")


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
    client = GalleryClient(args.driver_url, 20)
    try:
        client.create_session(BrowserEngine(args.engine).webdriver_name, headless=args.headless)
        client.set_timeouts(10000)
        with StaticServer(OUTPUT) as origin:
            verify(client, origin, args.capture)
    finally:
        client.close()


if __name__ == "__main__":
    main()

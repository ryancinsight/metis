"""Measure the shipped workbench's control pixels and computed CSS with WebDriver."""
from __future__ import annotations

import argparse
from collections.abc import Iterator
from contextlib import contextmanager
import json
import math
from pathlib import Path
from tempfile import TemporaryDirectory

from control_tokens import MODES, catalog
from browser_component_exchange import service
from browser_runtime import _wait_for_text
from browser_protocol import BrowserRuntimeError, StaticServer, WebDriverClient
from browser_trace import BrowserEngine

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "output/browser"

# Switch using the mounted Rust listener. Wait for layout, transitions and fonts,
# including the case where the requested mode is already active.
SELECT = """
const [mode, done] = arguments;
function select() {
    const picker = document.getElementById('theme-mode');
    if (!picker || !document.body.dataset.metisTheme) return requestAnimationFrame(select);
    picker.value = mode;
    picker.dispatchEvent(new Event("change", {bubbles: true}));
    document.getElementById("patient-id").focus();
    requestAnimationFrame(async () => {
        await document.fonts.ready;
        await Promise.all(document.getAnimations().filter(a => a instanceof CSSTransition)
            .map(a => a.finished.catch(() => {})));
        requestAnimationFrame(() => done(document.body.dataset.metisTheme));
    });
}
select();
"""

MEASURE = """
const get = id => document.getElementById(id);
const rect = e => e.getBoundingClientRect();
const nav = get('application-navigation'), a = get('command-menu-toggle');
const b = get('open-session-dialog'), submit = get('submit-calculation');
const s = getComputedStyle(a), toolbar = getComputedStyle(get('application-toolbar'));
const paint = e => {
    const style = getComputedStyle(e);
    return [style.color, style.backgroundColor, style.opacity, e.disabled];
};
return {
    ready: get('metis-app').dataset.metisTheme,
    normal: paint(a), submit: paint(submit), submitWidth: rect(submit).width,
    outline: [s.outlineStyle,s.outlineColor,s.outlineWidth,s.outlineOffset],
    focus: document.activeElement === a && a.matches(':focus-visible'),
    gap: [toolbar.columnGap, rect(a).left, rect(b).left],
    aligned: rect(a).top === rect(b).top,
    box: [rect(a).width,rect(a).height,rect(b).height,rect(submit).height],
    sample: [(rect(a).left + rect(a).width/2 - rect(nav).left)/rect(nav).width,
             rect(a).top-rect(nav).top,rect(nav).width]
};
"""

# Read the driver's actual PNG. The navigation has padding above the toolbar,
# so the sample crosses panel, outline, gap, border and button interior.
# Derive physical scale from the capture itself (some drivers return CSS pixels).
SCAN = """
const [path, xFraction, top, cssWidth, ink, done] = arguments;
const image = new Image();
image.src = new URL(path, document.baseURI).href;
image.decode().then(() => {
    const canvas = document.createElement("canvas");
    canvas.width = image.naturalWidth;
    canvas.height = image.naturalHeight;
    const context = canvas.getContext("2d");
    context.drawImage(image,0,0);
    // Cropping can round each edge outwards by strictly less than a CSS pixel.
    const scale = Math.round(canvas.width/cssWidth);
    if (scale < 1 || Math.abs(canvas.width - cssWidth*scale) >= 2*scale)
        throw new Error("non-integral screenshot scale "+ canvas.width+" for "+cssWidth);
    const x = Math.floor(canvas.width*xFraction);
    const sample = dy => Array.from(context.getImageData(x,Math.floor((top+dy)*scale),1,1).data);
    let text = null;
    if (ink) {
        // Ignore borders and curved corners. An opaque glyph pixel must
        // exist in the text area, independently of the authored CSS color.
        const inset = 8 * scale;
        const pixels = context.getImageData(inset, inset,
            canvas.width-2*inset, canvas.height-2*inset).data;
        for (let i=0; i<pixels.length; i+=4) {
            if (ink.every((channel,k) => pixels[i+k] === channel)) {
                text = Array.from(pixels.slice(i,i+4));
                break;
            }
        }
    }
    done({line: Array.from({length: 12}, (_,i) => sample(i-7.5)), text});
}).catch(e => done({error:String(e)}));
"""


def require(condition: bool, message: str) -> None:
    if not condition:
        raise BrowserRuntimeError(message)


def gap_matches(expected: int, left: float, width: float, next_left: float) -> bool:
    """Allow only the coordinate rounding of the three DOMRect operands.

    Gecko can expose each layout coordinate rounded to binary32. At
    |x| in [2**(e-1), 2**e), the 24-bit significand gives spacing 2**(e-24).
    Each rounded coordinate is within half that spacing of its source.
    The triangle inequality bounds the residual, including at powers of two.
    """
    terms = (next_left, -left, -width)
    bound = sum(math.ldexp(1.0, math.frexp(x)[1] - 25) for x in terms if x)
    return abs(math.fsum((*terms, -expected))) <= bound


def contrast(a: list[int], b: list[int], minimum: float) -> float:
    """WCAG relative luminance of opaque sRGB, before any display rounding."""
    def luminance(pixel):
        require(len(pixel) == 4 and pixel[3] == 255, f"nonopaque pixel {pixel}")
        channels = [c / 255 for c in pixel[:3]]
        linear = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in channels]
        return sum(k * v for k, v in zip((0.2126, 0.7152, 0.0722), linear)) + 0.05
    low, high = sorted((luminance(a), luminance(b)))
    require(high >= minimum * low, f"contrast {a} on {b} is {high / low}, below {minimum}")
    return high / low


@contextmanager
def capture_url(png: bytes) -> Iterator[str]:
    """Serve one driver's PNG under the workbench's existing img-src 'self'.

    A fresh path for each sample prevents a cached unfocused frame from
    substituting for its focused successor. Close the file before the local
    server reads it and remove the directory on every exit.
    """
    with TemporaryDirectory(dir=OUTPUT) as directory:
        path = Path(directory) / "control.png"
        path.write_bytes(png)
        yield path.relative_to(OUTPUT).as_posix()


def scan(client: WebDriverClient, selector: str, sample: list, ink=None) -> dict:
    # WebDriver clips element captures to the viewport even when the
    # focused descendant is visible. Center the entire sampling area.
    client.execute("""
        const node = document.querySelector(arguments[0]);
        node.scrollIntoView({block: 'center', behavior: 'instant'});
        const rect = node.getBoundingClientRect();
        if (rect.top < 0 || rect.bottom > innerHeight) throw new Error("capture clipped");
    """, [selector])
    png = client.element_screenshot(client.find(selector))
    with capture_url(png) as path:
        result = client.execute_async(SCAN, [path, *sample, ink])
    require("line" in result, f"{selector} capture failed {result}")
    return result


def verify_mode(client: WebDriverClient, tokens: tuple[dict, dict], mode: str, connected: bool = False) -> dict:
    index = MODES.index(mode)
    colors, spaces = tokens

    def rgba(role):
        return [*bytes.fromhex(colors[role][index][1:]), 255]

    def css(role):
        return "rgb({}, {}, {})".format(*rgba(role)[:3])

    require(client.execute_async(SELECT, [mode]) == mode, f"body rejected {mode}")
    client.key_press("ArrowRight")
    rest = client.execute(MEASURE)
    require(rest["ready"] == mode and not rest["focus"], f"{mode} initial state {rest}")
    require(rest["normal"] == [css("text-strong"), css("surface"), "1", False],
            f"{mode} normal {rest['normal']}")
    role = "action" if connected else "disabled"
    require(rest["submit"] == [css("on-" + role), css(role), "1", not connected],
            f"{mode} {role} {rest['submit']}")
    gap = spaces["control-gap"]
    css_gap, left, next_left = rest["gap"]
    button_width = rest["box"][0]
    require(css_gap == f"{gap}px" and rest["aligned"]
            and gap_matches(gap, left, button_width, next_left)
            and min(rest["box"]) >= spaces["hit-target"],
            f"{mode} spacing or targets {rest}")
    normal = scan(client, "#command-menu-toggle", [0.5, 8, rest["box"][0]], rgba("text-strong"))
    require(normal["text"] == rgba("text-strong") and normal["line"][-1] == rgba("surface"),
            f"{mode} normal fill or label ink {normal}")
    before = scan(client, "#application-navigation", rest["sample"])["line"]
    client.execute("document.getElementById('command-menu-toggle').focus()")
    focused = client.execute(MEASURE)
    require(focused["focus"] and focused["aligned"] and focused["box"] == rest["box"]
            and focused["gap"] == rest["gap"],
            f"{mode} focus changed geometry or missing {focused}")
    width, offset = spaces["browser-focus-width"], spaces["focus-gap"]
    require(focused["outline"] == ["solid", css("focus"), f"{width}px", f"{offset}px"],
            f"{mode} computed outline {focused['outline']}")
    after = scan(client, "#application-navigation", focused["sample"])["line"]
    surface, ring = rgba("surface"), rgba("focus")
    # Fractional element origins can move a screenshot crop by one raster row.
    # Measure the full run and the unchanged pixels on both sides.
    rows = [i for i, pixel in enumerate(after) if pixel == ring]
    require(len(rows) == width and rows == list(range(rows[0], rows[0]+width))
            and 0 < rows[0] and rows[-1]+1+offset < len(after)
            and after[rows[-1]+1:rows[-1]+1+offset] == [surface] * offset
            and after[rows[-1]+1+offset] == rgba("field-border")
            and all(before[i] == surface for i in rows)
            and after[rows[0]-1] == after[rows[-1]+1] == after[-1] == before[-1] == surface,
            f"{mode} missing, clipped or covered focus {before} -> {after}")
    submit = scan(client, "#submit-calculation", [0.5, 8, rest["submitWidth"]], rgba("on-" + role))
    require(submit["line"][-1] == rgba(role) and submit["text"] == rgba("on-" + role),
            f"{mode} {role} fill or label ink {submit}")
    return {"mode": mode, "gap": math.fsum((next_left, -left, -button_width)),
            "computed_gap": css_gap, "ring": len(rows),
            "focus_contrast": contrast(after[rows[0]], before[rows[0]], 3),
            "text_contrast": contrast(normal["text"], normal["line"][-1], 4.5),
            role + "_contrast": contrast(submit["text"], submit["line"][-1], 4.5)}


def verify(client: WebDriverClient, origin: str, app: Path | None = None) -> list[dict]:
    tokens = catalog()
    client.navigate(origin)
    results = [verify_mode(client, tokens, mode) for mode in (*MODES, "light")]
    if app:
        with service(app, origin) as url:
            client.navigate(url)
            _wait_for_text(client, "metis-status", "Authorized backend session ready",
                           include=True, timeout_ms=10000)
            results.extend(verify_mode(client, tokens, mode, True) for mode in MODES)
    return results


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", required=True, choices=[engine.value for engine in BrowserEngine])
    parser.add_argument("--driver-url", required=True)
    parser.add_argument("--app", type=Path, help="also measure enabled submission on the real service")
    parser.add_argument("--headless", action="store_true")
    args = parser.parse_args()
    client = WebDriverClient(args.driver_url, 20)
    try:
        client.create_session(BrowserEngine(args.engine).webdriver_name, headless=args.headless)
        client.set_timeouts(10000)
        with StaticServer(OUTPUT) as origin:
            measurements = verify(client, origin, args.app)
            print(json.dumps({"engine": args.engine, "measurements": measurements}))
    finally:
        client.close()


if __name__ == "__main__":
    main()

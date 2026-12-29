"""Measure the shipped workbench's control pixels and computed CSS with WebDriver."""
from __future__ import annotations

import argparse
import json
import math
from pathlib import Path

from control_tokens import MODES, catalog
from browser_component_exchange import service
from browser_runtime import _wait_for_text
from browser_protocol import BrowserRuntimeError, StaticServer, WebDriverClient
from browser_trace import BrowserEngine
from native_capture.images.png import decode_png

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


def sample_png(png: bytes, sample: list, ink=None) -> dict:
    """Sample the driver's element PNG independently of page JavaScript.

    Element captures can be CSS-sized or device-sized. Rounding two crop
    edges outwards adds strictly less than two CSS pixels. Sample each
    logical row at its center and reject any point outside the PNG.
    """
    frame = decode_png(png, screenshot=True)
    width, height = frame.width, frame.height
    fraction, top, css_width = sample
    require(css_width > 0, "empty element")
    scale = round(width / css_width)
    require(scale >= 1 and abs(width - css_width * scale) < 2 * scale,
            f"non-integral screenshot scale {width} for {css_width}")
    x = math.floor(width * fraction)
    line = []
    for row in range(-8, 4):
        y = math.floor((top + row + 0.5) * scale)
        require(0 <= x < width and 0 <= y < height, f"clipped sample {(x, y)} in {width}x{height}")
        start = 4 * (y * width + x)
        line.append(list(frame.rgba[start:start + 4]))

    text = None
    if ink is not None:
        # Search the text area away from borders and corners. Compare only
        # aligned RGBA pixels, never adjacent bytes from different pixels.
        inset = 8 * scale
        expected = bytes(ink)
        offsets = (4 * (y * width + x) for y in range(inset, height - inset)
                   for x in range(inset, width - inset))
        pixels = (frame.rgba[i:i + 4] for i in offsets)
        text = next((list(pixel) for pixel in pixels if pixel == expected), None)
    return {"line": line, "text": text}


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
    try:
        return sample_png(png, sample, ink)
    except (ValueError, BrowserRuntimeError) as error:
        raise BrowserRuntimeError(f"{selector} capture failed: {error}") from error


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


def verify_dialog(client: WebDriverClient) -> None:
    """Both exits return focus and resume the same background status regions."""
    for key in ("Escape", "Enter"):
        client.execute("document.getElementById('open-session-dialog').focus()")
        client.key_press("Enter")
        require(client.execute("""
            const modal = document.querySelector('#session-dialog[open]');
            const background = document.querySelectorAll('#metis-app [role=status]:not(dialog *)');
            return modal && modal.querySelector('#session-dialog-close:focus') !== null &&
                background.length > 0 && Array.from(background).every(
                    node => node.getAttribute('aria-live') === 'off') &&
                document.getElementById('metis-status').getAttribute('aria-live') === 'polite';
        """), f"{key} setup did not isolate background speech")
        client.key_press(key)
        require(client.execute_async("""
            const done = arguments[arguments.length - 1];
            const deadline = performance.now() + 5000;
            function restored() {
                const regions = document.querySelectorAll('#metis-app [role=status]:not(dialog *)');
                if (document.querySelector('#session-dialog:not([open])') &&
                    document.querySelector('#open-session-dialog:focus') &&
                    regions.length > 0 && Array.from(regions).every(
                        node => node.getAttribute('aria-live') === 'polite')) {
                    done(true);
                } else if (performance.now() >= deadline) {
                    done(false);
                } else {
                    requestAnimationFrame(restored);
                }
            }
            restored();
        """, []), f"{key} did not restore focus and announcements")


def verify(client: WebDriverClient, origin: str, app: Path | None = None) -> list[dict]:
    tokens = catalog()
    client.navigate(origin)
    results = [verify_mode(client, tokens, mode) for mode in (*MODES, "light")]
    verify_dialog(client)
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

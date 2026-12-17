# Single-file WASM packaging (initial contract)

The normal Métis browser build stages the generated loader, WASM module,
and application page in separate files. The new pack-offline command embeds
a trusted self-contained shell and one generated wasm-bindgen module in a
single HTML document. The existing build still owns compiler target, Cargo
lock and wasm-bindgen version selection; no second compiler or runtime is
introduced.

Use the locked CLI and the generated starter assets as follows:

    metis build crates/metis-starter/metis.json output/offline-build
    metis pack-offline examples/browser/offline-starter.html       output/offline-build/app/metis_starter.js       output/offline-build/app/metis_starter_bg.wasm output/page.html

The shell supplies exactly one METIS_OFFLINE_MODULE HTML comment at its
normal script position. It must contain all of its own markup and styles,
use no external resource references, and not reuse the two reserved payload
IDs. The generated loader must be a standalone ES module with no external
snippet imports, and correspond to the explicitly supplied WASM binary.
This is trusted build-artifact assembly, not an arbitrary JavaScript
bundler, code sanitizer, or guarantee that unrelated application code is
offline. The starter fixture has a restrictive CSP that disallows network
connections and verifies its own Rust-owned behavior.

The CLI reads bounded inputs (4 MiB each for template and loader, 64 MiB
for WASM), checks the template and version-one binary header, and streams
standard Base64 via the existing Moirai codec into create-new output.
The browser receives the generated module and explicit bytes, so it does
not use the loader's default URL fetch path. Payload nodes are removed
after reading. The optional `--data DATA` argument embeds a separate bounded binary payload
(up to 64 MiB) before module startup. Browser Rust consumers call
`metis_web::take_offline_data(limit)` once to receive those bytes using
Moirai's existing Base64 decoder. The encoded DOM text is cleared on success.
The transport deliberately does not interpret the payload's scientific
format. Its allocation budget applies to decoded bytes; the DOM provider
first copies the encoded string. Only trusted build documents are admitted.

The payload fixture independently creates a 104-byte Iris heatmap-format
packet, packages it, and verifies its SHA-256 digest in actual browser Rust.
It also checks that the data is consumed exactly once. This qualifies the
binary embedding and handoff; the scientific qualification example additionally passes the received bytes
through Iris `HeatmapPacket`, `PlotView` and `Heatmap::render_rgba8`, then
presents the borrowed 6-by-4 frame through `CanvasSurface`. The independent
oracle checks all 24 RGBA pixels and source row 1, column 1, value 1. The
native fixture uses the same rendering function. The candidate deliberately
uses one temporary Iris source for core and wire, and aligns Consus with
the existing workspace source. Replace these test pins with compatible
published providers before merge. This is a fixed scientific integration
fixture, not yet the full interactive plot application.

The offline-wasm workflow builds the starter using the existing CLI,
packs it once, and opens the isolated artifact in Chromium, Firefox and
Safari using the existing WebDriver transport. It requires file: navigation,
the exact Rust-generated greeting, released payload nodes, and no observed
external resources. Local development must respect browser policies that
disable file navigation. The file trace first opens an independent plain HTML control, then the packed page
in a separate isolated directory. WebKit stages both files in Safari's container
temporary directory, the location its sandboxed WebContent process can read;
Chromium and Firefox use the process temporary directory. This distinguishes local-file
admission from loader or WASM failure without replacing file navigation with HTTP.
Browser-runtime qualification remains distinct
from the native assembly tests and from the existing canvas trace.

A reference packaging experiment using the generated canvas_input.js and
canvas_input_bg.wasm from Métis CI run 48786015557 initialized in an in-memory
Chromium document with no network requests and rendered all four expected
Viridis pixels. That experiment used independent Python assembly, not this
compiled Rust command. The local browser policy blocked file: navigation;
no cross-engine file execution or end-to-end scientific export is claimed
on the basis of that experiment.

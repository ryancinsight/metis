# Synthetic interaction tapes

Run from the workspace root on a clean checkout.

```sh
cargo build --locked --release --example presentation
python scripts/browser_tape.py target/release/examples/presentation "$(git rev-parse HEAD)"
python -m unittest scripts.tests.test_browser_tape
```

The native driver writes output/opensdt.tape and output/asterslice.tape.
Use the existing scripts/browser_canvas_input.py invocation with the same
revision and built WebDriver assets to replay both. The branch workflow
checks for both files before launching Chromium. The normal browser matrix
can also record and replay without local software recordings.

The first line is metis-tape/1. Every subsequent line is a JSON pair of
input and observation. The input contains a logical timestamp in integer
milliseconds, source commit, event kind and integer operands. Each drag
is one primary-pointer transaction in the 100 by 80 source raster. Its
four coordinates are the down and up endpoints. WebDriver supplies the
trusted browser events. Overlay sets an 8-bit alpha target reached after
16 ms. Resize changes the output plane without changing source coordinates.
Idle samples a frame. Stop releases the view. Mount creates a fresh view.
Times increase strictly across remount. Each tape represents one window.

The application adapter can supply a different revision at each frame.
Pass a revision lookup to run when checking a multi-revision recording.
A revision marks provenance and never causes checkout or code execution.
The CLI qualifies a single build. The software runner steps a Moirai-backed
presentation session and renders the shared Iris scalar field into a Métis
framebuffer. The browser uses the existing WASM heatmap and a synthetic
Canvas2D output plane. Observations include geometry, a pixel probe, the
viewport label and a 64-bit FNV-1a fingerprint of row-major straight RGBA.
The fingerprint is a regression check. The synthetic label uses SemanticTree
on software and aria-label on the browser. No census service is required
from #729. The fixture does not exercise #728 platform bridges or clinical apps.

Tapes are bounded to 128 frames, 1,024 bytes per record and 65,536 bytes
total. Output is bounded to 400 by 320 pixels. No raster is retained in a
record. The adapter has no text, file, network, or patient-data event.
The release comparison alternates ten pairs of ordinary captures after
warmup. It reports elapsed time and peak process RSS including startup.

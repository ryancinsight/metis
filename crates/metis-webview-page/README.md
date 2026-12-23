# metis-webview-page

The Windows form and permission probe run in Rust on WebAssembly.
Moirai owns the WebView2 message bridge and browser permission requests.
The form sends a JSON object to the native host and reads the decimal audit
identifier without passing it through a JavaScript number.

## Build

Regenerate the packaged module and its JavaScript loader from the workspace
lockfile, then compare both files with an independent build. The generator
uses Rust's size optimization for the final WebAssembly page crate. Compiler
source locations in the module use workspace-relative paths and virtual
Cargo and toolchain roots, independent of the build account.

```sh
python scripts/webview_page.py build
python scripts/webview_page.py check
```

Commit both generated files together. Changes to the dependency lock,
toolchain or build flags can renumber the functions referenced by the
loader even when the page source and loader length stay the same. The
[browser asset job](../../.github/workflows/ci.yml) checks both files
byte for byte. The Windows job separately exercises the packaged form.
If either file differs, compare the most recent failing build under
`output/webview-drift/` with the committed assets. The check reports
the first differing offset, lengths and SHA-256 digests. CI attaches the
pair to the failed job for three days.

The Windows host maps the package at `https://metis.invalid/`. The generated
loader requests `page_bg.wasm` from that package. The native target exposes
the presentation logic tests and has no runtime browser dependency.

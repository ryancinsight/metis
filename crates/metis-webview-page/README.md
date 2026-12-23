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

### Reproducible target identities

[Cargo](https://github.com/rust-lang/cargo/blob/rust-1.97.0/src/cargo/core/compiler/build_runner/compilation_files.rs#L803-L905)
mixes dependency identities into target metadata. Host tools can therefore
change identifiers and function ordering in the same WASM target. The
[page compiler](../../scripts/webview/compiler.rs) sets the target metadata
before compilation in a fresh, private release build. For this single
target and profile, use the locked package name and version, crate name,
crate type and ordered configuration flags. Reject ambiguous package
sources and missing or duplicate Cargo metadata. Leave host tools, build
scripts and Cargo's artifact names intact. Discard the isolated target
directory after generation so these identities cannot enter other builds.

The prebuilt and Cargo-installed versions of wasm-bindgen can record
different revision strings. Omit the optional producers section at
generation. Compare the entire result without rewriting any output.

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

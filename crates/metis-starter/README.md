# metis-starter

The Metis starter application: the page create-tauri-app's vanilla template
produces, a heading, a logo row, a name field and a **Greet** button, with the
greeting computed in Rust.

In the Tauri template, `main.js` wires the form and calls the Rust `greet`
command over IPC. Here the Rust code is compiled to WebAssembly and owns the
page itself: it binds the form, reads the name, and writes the reply. The
page's only authored JavaScript initializes the generated module; its
`wasm-bindgen` start hook transfers startup directly to Rust:

```js
import init from "./metis_starter.js";

await init();
```

```rust
assert_eq!(
    metis_starter::greet("World"),
    "Hello, World! You've been greeted from Rust!"
);
```

The `Greeting` component owns the displayed message and its mount holds the
submit listener. Run `cargo test -p metis-starter --example ownership` from
the workspace to exercise the same lifecycle as the clinical form.

The separate [localized gallery](../../docs/VERIFICATION.md#localized-control-gallery)
uses one Rust component for a software frame and an interactive browser panel.
From the workspace, run `cargo test --locked -p metis-starter --example localized_gallery`
or build the browser example with `python scripts/browser_gallery.py --build`.

## Run it

Install the `metis` command and the WebAssembly prerequisites once:

```bash
cargo install --path crates/metis-cli --locked
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.129 --locked
```

Then, in this directory:

```bash
metis serve
```

`metis serve` builds the page and serves it on `http://127.0.0.1:1420/`, the
port a Tauri development server uses, until interrupted; `--port` selects
another. On Windows and macOS, `metis dev --watch` opens the same page in a native
window and rebuilds after each change; macOS reopens the window on success. `metis build`
only builds. Both read `metis.json` here, whose
`frontend` names the page directory and this package. The build compiles the
package for `wasm32-unknown-unknown`, generates the loader with the
`wasm-bindgen` CLI whose version equals the locked `wasm-bindgen` crate
(`WASM_BINDGEN` overrides `PATH`), and stages the page in `dist/app` with a
file inventory in `dist/inventory.json`. See
[the application manual](../../docs/manual/applications.md) for the browser
check that greets a name and captures the page.

## Installed Apple apps

The same frontend also packages as a native macOS, iPhone or iPad app.
In an Atlas checkout, run `python3 scripts/atlas-metis.py apple run --target macos`
from the Atlas root; use `--target ios-simulator --device ID` for a booted
simulator. `serve` retains the browser option. See the
[Apple application manual](../../docs/manual/apple.md) for prerequisites,
output ownership and the separate device-signing requirements.

`external_links` declares the logo links as exact HTTPS destinations. Native
Apple hosts hand eligible popup links to the system browser and retain this
page; omitted declarations grant no external destinations. The manifest and
anchor values must match, including the WebAssembly website's trailing slash.
This policy lives in Rust and adds no JavaScript behavior. The
[native link contract](../../docs/adr/0057-native-external-links.md) distinguishes
navigation classification from trusted-gesture evidence.

The manifest's `icon` selects `icons/application.icns` for the macOS Dock.
The installed and development apps both use a signed bundle with that artwork.
Regenerate it from the canonical vector with `python3 scripts/apple_icon.py`
at the Metis repository root.

## Assets

The page's stylesheet is adapted from the create-tauri-app template
(MIT OR Apache-2.0); `frontend/styles.css` records the source and the changes.

- `frontend/assets/webassembly.svg`: the WebAssembly logo by Carlos Baraza,
  dedicated to the public domain under CC0 1.0, copied unmodified from
  `dist/icon/web-assembly-icon.svg` at
  [carlosbaraza/web-assembly-logo](https://github.com/carlosbaraza/web-assembly-logo)
  commit `f0f411529c1dafffa233be1bd95b80b79144b675`.
- `frontend/assets/metis-mark.svg`: a copy of
  `examples/browser/assets/metis-mark.svg`, kept here so the starter is a
  self-contained template, as each create-tauri-app template carries its own
  logos. `scripts/tests/test_starter.py` requires the two copies to be
  byte-identical.

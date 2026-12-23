# Scroll a keyed list

From the repository root, run `python3 scripts/browser_list.py --build` with
the locked wasm-bindgen CLI and the wasm32-unknown-unknown Rust target. Serve
the example with `python3 -m http.server 8000 --bind 127.0.0.1 --directory output/browser/list`
and open [the local list](http://127.0.0.1:8000/).

Use the wheel or Page Up and Page Down to scroll. Home and End move to the
bounds. An arrow starts selection at the visible edge, then follows adjacent
keys. The list keeps focus. Scrolling away keeps the selected key, and
removing that key clears selection.

![Chromium showing rows 9000 through 9008 of 10,000 with row 9000 selected](images/keyed-list.png)

The inspected Chromium capture shows a 500-pixel viewport at offset 532,800.
The last row is partially visible. Reproduce it with a running ChromeDriver
and `python3 scripts/browser_list.py --engine chromium --driver-url http://127.0.0.1:9515 --headless --capture list.png`.
The same command checks the [20,000-row sequence](../../scripts/browser_list.py).
The browser test dispatches DOM wheel and keyboard events, so it measures the
adapter and layout independently of OS input hardware.

## Bind a host

1. Create a [viewport](../../crates/metis-frontend/src/list.rs) with its height
   in pixels. Call `replace` with unique keys and positive strides including
   any gap. Use `measure` for individual height changes, `resize` for viewport
   height and `replace` for structural changes. Removing the anchor chooses
   the next surviving key, then the preceding survivor, then the beginning.
2. Route native wheel events over the list and keys while it has focus to
   `Viewport::input`. Clear the background and call `Frame::paint` on a
   [software surface](../../crates/metis-web/examples/keyed_list/software.rs).
   The viewport starts at the framebuffer origin. An outer damage region
   further restricts each row.
3. For [browser delivery](../../crates/metis-web/examples/keyed_list/dom.rs)
   create a `DomList` in an empty block and keep the two listener handles.
   Route wheel and keydown to `DomList::input`. Supply one noninteractive
   block with a unique stable ID and a stable `Rc` per visible key. Decorate
   its child content. The list owns each wrapper's inline style and the only
   scroll offset. Keep content and viewport at or below 8,388,608 CSS pixels
   at unit zoom. Larger projections return an error before changing the DOM.
4. Call `frame` after changes. Its factory creates detached bindings for
   entering keys only. Store subscriptions in those bindings. A failed factory
   drops staged bindings and returns its error. Retry before presenting.
   See the [shared model and callback probe](../../crates/metis-web/examples/keyed_list/scenario.rs)
   and [projection invariant](../../crates/metis-frontend/src/list/design.md).

## Check the result

`cargo nextest run --locked -p metis-web --example keyed_list` compares the
RGBA surface to a full traversal. Both hosts start with 20,000 source key
reads and nine builds. Jumping to pixel 1,065,600 reads no additional source
keys and builds nine rows, keys 18,000 through 18,008. The full extent is
1,183,996 pixels. A 13-pixel wheel step retains all nine bindings. After
each edit, exactly the visible keys receive the next store update. The
example counts source reads separately from lookups in the index and from
the independent test traversal. It does not measure browser heap usage.

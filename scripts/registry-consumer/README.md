# Registry consumer for Métis 0.7 with platform 0.7.1

From the repository root, run the following command after the five
uploads with Python 3.11 or newer and the Rust 1.97.0 toolchain.

```sh
python3 scripts/registry-consumer/check.py
```

The runner checks the five package declarations against the workspace
requirements and creates a new Cargo project outside the checkout. It writes
exact registry versions into the temporary manifest. No workspace lock,
local dependency path or Git revision is inherited. The Cargo home and
target directory are new for each invocation.
It checks registry sources, the five direct library versions, the six
required Moirai versions and each exact platform feature set before
running the application in debug and release. It stops on the first failure.
Use the printed directory for the lock, metadata and archive checksums.
The published QUIC provider also brings its own 0.12 dependencies.

A linear traversal of 20,000 entries predicts the visible keys, offset,
selection, pixel positions and remaining subscriptions after each change.
The application checks every transferred pixel against integer intersections
of the two known bar outlines and the pixel grid. It also compares the
Japanese fallback cells and checks invalid markup, metrics and list updates.

On native targets use the wheel and key events. For a WebAssembly build,
use the portable scroll and key operations. Checking a target establishes
compilation only. The desktop checks validate window configuration without
opening a system window. Installed input, accessibility and window lifetime
remain separate [host checks](../../docs/backlog/v1-release-checklist.md).

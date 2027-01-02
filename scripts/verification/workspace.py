"""Workspace executable ownership and direct dependency contracts."""

import pathlib
import tomllib


def native_build_directory(metadata, host, environment, *, explicit_target):
    """Select the native artifact directory shared by verification and packaging."""
    directory = pathlib.Path(metadata["target_directory"])
    if explicit_target:
        # Windows packaging already selects this host triple explicitly.
        # Cargo and Maturin must use that same identity earlier in the gate;
        # an implicit host build otherwise recompiles into a different tree.
        environment["CARGO_BUILD_TARGET"] = host
        directory /= host
    return directory


REGISTRY_BOUNDARIES = {
    # Native entry logging and test span capture use the canonical tracing
    # crates; no Atlas provider supplies a tracing subscriber implementation.
    ("metis-host", "tracing-subscriber"),
    ("metis-ui-lang", "tracing"),
    ("metis-ui-lang", "tracing-subscriber"),
    ("metis-core", "tracing"),
    ("metis-core", "tracing-subscriber"),
    ("metis-web", "tracing"),
    ("metis-web", "tracing-subscriber"),
    ("metis-cli", "tracing"),
    ("metis-cli", "tracing-subscriber"),
    ("metis-backend", "tracing"),
    # Development-only private WebView protocol tests capture scoped spans.
    ("metis-app", "tracing"),
    ("metis-app", "tracing-subscriber"),
    ("metis-backend", "tracing-subscriber"),
    # PNG admission uses the strict bounded host contract in ADR 0029.
    ("metis-ui-lang", "png"),
    # Independent Rust encoder manufactures small JPEG test inputs.
    ("metis-ui-lang", "jpeg-encoder"),
    # png tolerates a missing zlib trailer after producing all pixels; the
    # inflater separately requires stream end and the exact scanline extent.
    ("metis-ui-lang", "flate2"),
    ("metis-cli", "serde"),
    ("metis-cli", "serde_json"),
    # No Atlas provider supplies Cargo.lock parsing; the prepare stage reads
    # registry provenance pins from the audited lock.
    ("metis-cli", "toml"),
    ("metis-app", "serde"),
    ("metis-app", "serde_json"),
    ("metis-python", "pyo3"),
    # No Atlas provider exposes Unicode extended grapheme segmentation; this
    # pure-Rust dependency is the bounded browser text-policy boundary.
    ("metis-web", "unicode-segmentation"),
    # Development-only measurement instrument for the software rasterizer and
    # the whole-frame repaint; no Atlas provider supplies statistical benchmark
    # sampling, and the crate never enters a shipped artifact.
    ("metis-platform", "criterion"),
    # Optional AppKit / X11 / Wayland event and software presentation providers.
    ("metis-platform", "winit"),
    ("metis-platform", "softbuffer"),
    ("metis-frontend", "criterion"),
    # The layout benches measure relayout and reprojection reuse; same
    # development-only instrument, never in a shipped artifact.
    ("metis-ui-lang", "criterion"),
    # The packaged WebView2 page speaks JSON to the host bridge, like the CLI
    # manifest and the application protocol above.
    ("metis-webview-page", "serde"),
    ("metis-webview-page", "serde_json"),
    # No Atlas provider supplies the wasm-bindgen browser ABI; Rust-owned page
    # and example entry points use exact-pinned interop versions recorded in
    # the audited lock, so a caret range cannot drift the locked graph.
    ("metis-web", "wasm-bindgen"),
    ("metis-starter", "wasm-bindgen"),
    ("metis-webview-page", "wasm-bindgen"),
    ("metis-webview-page", "web-sys"),
}


PUBLISHED_ATLAS_PROVIDERS = {
    "eunomia": {"metis-platform", "metis-ui-lang"},
    # Hermes SIMD dispatches the rasterizer kernels (ADR 0053) and shares
    # Eunomia's scalar identity, so it follows Eunomia to the registry.
    "hermes-simd": {"metis-platform"},
    # Iris is the published first-party color and scientific visualization
    # provider. Only visualization consumers may use this boundary; the
    # platform framebuffer's pixel color is Iris's shared `Rgba8`.
    "iris-viz": {"metis-frontend", "metis-platform", "metis-ui", "metis-ui-lang"},
}


# Restrict fixture providers and test subscribers to development builds.
DEVELOPMENT_BOUNDARIES = {
    ("metis-frontend", "tracing"),
    ("metis-frontend", "tracing-subscriber"),
    ("metis-starter", "tracing"),
    ("metis-starter", "tracing-subscriber"),
    ("metis-platform", "tracing"),
    ("metis-platform", "tracing-subscriber"),
    ("metis-web", "iris-viz"),
    # The mesh viewer example passes Gaia's camera angles as Aequitas
    # quantities, the same registry Aequitas that Gaia links.
    ("metis-ui", "aequitas"),
}


# Keep first-party registry access scoped to the owning member, kind and target.
PROVIDER_EDGES = {
    ("consus-compression", "dev", None): {
        "metis-ui",
    },
    ("consus-raster", None, 'cfg(not(target_arch = "wasm32"))'): {
        "metis-ui-lang",
    },
    ("gaia-mesh", "dev", None): {
        "metis-ui",
    },
    ("hephaestus-wgpu", None, None): {
        "metis-gpu",
    },
    ("moirai-async", None, 'cfg(not(target_arch = "wasm32"))'): {
        "metis-backend", "metis-ipc",
    },
    ("moirai-async", None, None): {
        "metis-app", "metis-platform",
    },
    ("moirai-core", "dev", None): {
        "metis-ui",
    },
    ("moirai-core", None, None): {
        "metis-backend", "metis-cli",
    },
    ("moirai-crypto", "dev", None): {
        "metis-ui", "metis-web",
    },
    ("moirai-crypto", None, 'cfg(target_arch = "wasm32")'): {
        "metis-web",
    },
    ("moirai-crypto", None, None): {
        "metis-backend", "metis-cli", "metis-core",
    },
    ("moirai-executor", "dev", None): {
        "metis-platform", "metis-ui",
    },
    ("moirai-executor", None, 'cfg(not(target_arch = "wasm32"))'): {
        "metis-ipc",
    },
    ("moirai-executor", None, None): {
        "metis-app", "metis-backend", "metis-cli",
    },
    ("moirai-http", None, 'cfg(not(target_arch = "wasm32"))'): {
        "metis-backend", "metis-ipc", "metis-platform",
    },
    ("moirai-http", None, None): {
        "metis-app", "metis-cli",
    },
    ("moirai-pal", None, 'cfg(target_arch = "wasm32")'): {
        "metis-ipc", "metis-starter", "metis-web", "metis-webview-page",
    },
    ("moirai-pal", None, None): {
        "metis-platform",
    },
    ("moirai-quic", None, 'cfg(not(target_arch = "wasm32"))'): {
        "metis-backend", "metis-ipc",
    },
    ("moirai-transport", None, None): {
        "metis-backend", "metis-cli", "metis-platform",
    },
}


def registry_boundary(package, dependency, source, kind=None, *, target=None):
    """Determine whether a direct dependency uses its admitted registry boundary."""
    # Exact dyadic affine setup and integer scan conversion in the portable
    # image renderer. Keep the arithmetic out of unrelated dependency graphs.
    if dependency in ("num-bigint", "num-integer"):
        return (package == "metis-ui-lang" and kind is None and target is None
                and source == "registry+https://github.com/rust-lang/crates.io-index")
    # ADR 0014's UAX #29 segmenter also owns caret boundaries in native
    # fields. Keep this platform edge out of WASM, build and test dependencies.
    if (package, dependency) == ("metis-platform", "unicode-segmentation"):
        return (kind is None and target == 'cfg(not(target_arch = "wasm32"))'
                and source == "registry+https://github.com/rust-lang/crates.io-index")
    if (package, dependency) in DEVELOPMENT_BOUNDARIES:
        return kind == "dev" and source == "registry+https://github.com/rust-lang/crates.io-index"
    if package in PROVIDER_EDGES.get((dependency, kind, target), ()):
        return source == "registry+https://github.com/rust-lang/crates.io-index"
    if dependency in PUBLISHED_ATLAS_PROVIDERS:
        return (source == "registry+https://github.com/rust-lang/crates.io-index"
                and package in PUBLISHED_ATLAS_PROVIDERS[dependency])
    return source.startswith("registry+") and (package, dependency) in REGISTRY_BOUNDARIES


def package_version(lock: pathlib.Path, name: str) -> str:
    """Return the one locked package version required by an external ABI tool."""
    with lock.open("rb") as source:
        packages = [entry for entry in tomllib.load(source).get("package", ())
                    if entry.get("name") == name]
    if len(packages) != 1 or not isinstance(packages[0].get("version"), str):
        raise ValueError(f"Cargo lock must contain exactly one versioned package named {name}")
    return packages[0]["version"]


def application_targets(metadata):
    """Pin executable ownership independently of the application manifest."""
    members = [package for package in metadata["packages"] if package["id"] in metadata["workspace_members"]]
    binaries = sorted((package["name"], target["name"])
                      for package in members for target in package["targets"] if "bin" in target["kind"])
    if binaries != [("metis-app", "metis-app"), ("metis-cli", "metis"), ("metis-host", "metis-host")]:
        raise ValueError(f"Workspace must expose only the application, distribution and Apple host executables: {binaries}")
    for name in ("metis-backend", "metis-frontend"):
        libraries = [package for package in members if package["name"] == name]
        if len(libraries) != 1 or not any("lib" in target["kind"] for target in libraries[0]["targets"]):
            raise ValueError(f"Process role must remain a library: {name}")
    return binaries


def format_neutral_workspace(metadata):
    """Keep medical-format dependencies in RITK rather than the Metis host."""
    members = [package for package in metadata["packages"] if package["id"] in metadata["workspace_members"]]
    violations = []
    for package in members:
        if "dicom" in package["name"].casefold():
            violations.append(package["name"])
        violations.extend(
            f"{package['name']} -> {dependency['name']}"
            for dependency in package.get("dependencies", ())
            if "dicom" in dependency["name"].casefold()
        )
    if violations:
        joined = ", ".join(sorted(set(violations)))
        raise ValueError(f"Metis must remain format-neutral; DICOM belongs in RITK: {joined}")

"""Build or verify the packaged WebView2 loader and Rust WebAssembly module."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import pathlib
import shutil
import subprocess
import tempfile
import tomllib
from collections import Counter

from cargo_overlay import isolated_cargo
from verification import workspace

ROOT = pathlib.Path(__file__).resolve().parents[1]
GENERATED = ROOT / "crates" / "metis-app" / "src" / "frontend" / "webview" / "generated"
CRATE = "metis-webview-page"

def run(command: list[str]) -> None:
    subprocess.run(command, cwd=ROOT, check=True, timeout=300)


def wasm_bindgen(root: pathlib.Path) -> str:
    required = workspace.package_version(root / "Cargo.lock", "wasm-bindgen")
    configured = os.environ.get("WASM_BINDGEN")
    candidates = (
        pathlib.Path(configured) if configured else None,
        root / "output" / "wasm-bindgen-cli" / "bin" / "wasm-bindgen.exe",
        pathlib.Path(shutil.which("wasm-bindgen") or ""),
    )
    for candidate in candidates:
        if not candidate or not candidate.is_file():
            continue
        result = subprocess.run(
            [str(candidate), "--version"],
            cwd=root,
            check=True,
            capture_output=True,
            text=True,
            timeout=30,
        )
        if result.stdout.strip() == f"wasm-bindgen {required}":
            return str(candidate)
        raise SystemExit(
            f"wasm-bindgen {required} is required; found {result.stdout.strip()}"
        )
    raise SystemExit(
        f"wasm-bindgen {required} is required; install it with "
        "cargo install wasm-bindgen-cli --version "
        f"{required} --locked"
    )


def page_compiler(directory: pathlib.Path, environment: dict[str, str], staging: pathlib.Path) -> None:
    """Use a private target tree so page identities never leak into workspace builds."""
    packages = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))["package"]
    counts = Counter(f"{p['name']}@{p['version']}" for p in packages)
    ambiguous = " ".join(key for key, count in counts.items() if count > 1)
    compiler = environment.get("RUSTC") or "rustc"
    wrapper = staging / ("compiler.exe" if os.name == "nt" else "compiler")
    subprocess.run(
        [compiler, "--edition=2024", "-Dwarnings", str(ROOT / "scripts/webview/compiler.rs"),
         "-o", str(wrapper)], cwd=directory, timeout=60, check=True,
        env={**environment, "METIS_AMBIGUOUS_PACKAGES": ambiguous},
    )
    environment.pop("METIS_INNER_WRAPPER", None)
    inner = environment.get("RUSTC_WRAPPER", environment.get("CARGO_BUILD_RUSTC_WRAPPER"))
    if inner:
        environment["METIS_INNER_WRAPPER"] = inner
    environment["RUSTC_WRAPPER"] = str(wrapper)
    environment["CARGO_TARGET_DIR"] = str(staging / "target")
    environment["CARGO_BUILD_BUILD_DIR"] = str(staging / "build")


def source_roots(directory: pathlib.Path, environment: dict[str, str]) -> dict[pathlib.Path, str]:
    compiler = environment.get("RUSTC") or "rustc"
    sysroot = subprocess.run(
        [compiler, "--print", "sysroot"], cwd=directory, env=environment,
        check=True, capture_output=True, text=True, timeout=30,
    ).stdout.strip()
    cargo_home = pathlib.Path(environment.get("CARGO_HOME") or pathlib.Path.home() / ".cargo")
    # Cargo can preserve a symlink or short Windows name in dependency paths.
    # Match both the spelling supplied to it and the resolved location.
    locations = {ROOT: ".", directory / cargo_home: "/cargo", pathlib.Path(sysroot): "/rust"}
    return {**{path.resolve(): name for path, name in locations.items()}, **locations}


def compile_page(directory: pathlib.Path, environment: dict[str, str], roots: dict[pathlib.Path, str]) -> None:
    command = ["cargo", "rustc", "--locked", "-p", CRATE, "--target", "wasm32-unknown-unknown",
               "--release", "--crate-type", "cdylib", "--manifest-path", str(ROOT / "Cargo.toml")]
    flags = [f"--remap-path-prefix={path}={name}" for path, name in roots.items()]
    if "CARGO_ENCODED_RUSTFLAGS" in environment or "RUSTFLAGS" in environment:
        if "CARGO_ENCODED_RUSTFLAGS" in environment:
            inherited = environment["CARGO_ENCODED_RUSTFLAGS"].split(chr(31))
        else:
            inherited = environment["RUSTFLAGS"].split()
        environment["CARGO_ENCODED_RUSTFLAGS"] = chr(31).join([*filter(None, inherited), *flags])
    else:
        # Target flags take precedence over build.rustflags. Let Cargo evaluate
        # target triples and cfg expressions before extending the active layer.
        marker = "metis_build_rustflags"
        build_flags = "build.rustflags=" + json.dumps([*flags, f"--cfg={marker}"], ensure_ascii=False)
        with tempfile.TemporaryDirectory() as temporary:
            snapshot = pathlib.Path(temporary) / "compiler.cfg"
            subprocess.run(
                [*command, "--config", build_flags, "--", f"--print=cfg={snapshot}"],
                cwd=directory, env=environment, check=True, timeout=300,
            )
            if marker in snapshot.read_text(encoding="utf-8").splitlines():
                command.extend(["--config", build_flags])
            else:
                target_flags = "target.wasm32-unknown-unknown.rustflags=" + json.dumps(flags, ensure_ascii=False)
                command.extend(["--config", target_flags])
    subprocess.run([*command, "--", "-C", "opt-level=z"], cwd=directory, env=environment, check=True, timeout=300)


def compare_pair(assets: dict[str, bytes], generated: pathlib.Path, evidence: pathlib.Path) -> None:
    """Preserve the validated pair on drift without modifying either shipped file."""
    differences = []
    for name, content in assets.items():
        path = generated / name
        if not path.is_file():
            differences.append(f"{name} is missing")
            continue
        expected = path.read_bytes()
        if expected != content:
            offset = next((i for i, (a, b) in enumerate(zip(expected, content)) if a != b),
                          min(len(expected), len(content)))
            differences.append(
                f"{name} differs from a clean regeneration at byte {offset}: "
                f"committed {len(expected)} bytes ({hashlib.sha256(expected).hexdigest()}), "
                f"built {len(content)} bytes ({hashlib.sha256(content).hexdigest()})"
            )
    if differences:
        evidence.mkdir(parents=True, exist_ok=True)
        for name, content in assets.items():
            (evidence / name).write_bytes(content)
        raise SystemExit("\n".join(differences))


def build(*, check: bool) -> None:
    # Only the packaged module requests cdylib. The native workspace verifies the rlib.
    bindgen = wasm_bindgen(ROOT)
    with tempfile.TemporaryDirectory() as staging:
        working = pathlib.Path(staging).resolve()
        with isolated_cargo(ROOT) as (directory, environment):
            page_compiler(directory, environment, working)
            roots = source_roots(directory, environment)
            roots[working] = "/build"
            compile_page(directory, environment, roots)
        module = working / "target/wasm32-unknown-unknown/release/metis_webview_page.wasm"
        # Release binaries may append a Git revision to the producers
        # custom section. A locked Cargo install of the same CLI omits it.
        # Select the same output at generation time and compare every byte.
        run([bindgen, str(module), "--target", "web", "--remove-producers-section",
             "--out-name", "page", "--out-dir", staging])
        wasm = (working / "page_bg.wasm").read_bytes()
        if not wasm.startswith(b"\0asm\x01\0\0\0"):
            raise SystemExit("wasm-bindgen emitted an invalid WebAssembly header")
        for root in roots:
            if any(prefix.encode() in wasm for prefix in (str(root), root.as_posix())):
                raise SystemExit("the packaged WebAssembly contains a local compiler source path")
        glue = (working / "page.js").read_text(encoding="utf-8")
        # The generated initializer resolves page_bg.wasm relative to the loader.
        assets = {"page.js": (glue + "\nawait __wbg_init();\n").encode(), "page_bg.wasm": wasm}
        if check:
            compare_pair(assets, GENERATED, ROOT / "output" / "webview-drift")
        else:
            for name, content in assets.items():
                (GENERATED / name).write_bytes(content)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=("build", "check"))
    arguments = parser.parse_args()
    build(check=arguments.command == "check")


if __name__ == "__main__":
    main()

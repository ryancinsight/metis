"""Qualify the archive and isolated registry consumers for Métis #700."""

import hashlib
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text("utf8"))["workspace"]["package"]["version"]
SMOKE = """use metis_platform::{Color, Framebuffer, typeface::{GlyphWeight, TextSize, TextStyle, draw_text}};

fn main() {
    let mut fb = Framebuffer::new(256, 64).unwrap();
    for (text, weight) in [("Métis", GlyphWeight::Regular), ("日本語", GlyphWeight::Bold)] {
        fb.clear(Color::WHITE);
        let white = fb.pixels()[0];
        let style = TextStyle::new(Color::BLACK, TextSize::new(24.0).unwrap()).with_weight(weight);
        draw_text(&mut fb, 4, 4, text, style);
        let ink = fb.pixels().iter().filter(|&&pixel| pixel != white).count();
        assert!(ink > 0 && ink < fb.pixels().len(), "empty or saturated text run");
        println!("{weight:?} changed {ink} pixels");
    }
}
"""


def cargo(directory, *args):
    subprocess.run(["cargo", "+1.97.0", *args], cwd=directory, check=True)


def audit(directory):
    lock = tomllib.loads((directory / "Cargo.lock").read_text("utf8"))
    for package in lock["package"]:
        name, version = package["name"], package["version"]
        if name != "registry-check" and package.get("source") != "registry+https://github.com/rust-lang/crates.io-index":
            raise ValueError(f"unexpected source for {name}")
        if name.startswith(("mnemosyne-", "metis-", "eunomia", "owned_ttf_parser")):
            print(name, version, package["checksum"], flush=True)
        if name == "owned_ttf_parser" and version == "0.25.1":
            raise ValueError("yanked desktop parser")
        if name == "mnemosyne-backend" and version in {"0.6.0", "0.6.1"}:
            raise ValueError("missing backend compatibility release")


def consumer(directory, mode):
    directory.mkdir()
    (directory / "src").mkdir()
    deps = {
        "default": f'metis-platform = "={VERSION}"',
        "desktop": f'metis-platform = {{ version = "={VERSION}", features = ["desktop"] }}',
        "arenas": "\n".join(
            f'arena{i} = {{ package = "mnemosyne-arena", version = "={v}" }}'
            for i, v in enumerate(("0.7.2", "0.8.0", "0.9.0"))
        ),
        "pair": f'metis-frontend = "={VERSION}"\nmetis-starter = "={VERSION}"',
    }[mode]
    (directory / "Cargo.toml").write_text(
        '[package]\nname = "registry-check"\nversion = "0.0.0"\nedition = "2024"\n[dependencies]\n'
        + deps + "\n", encoding="utf8")
    (directory / "src/main.rs").write_text("fn main() {}\n" if mode in {"pair", "arenas"} else SMOKE, encoding="utf8")
    cargo(directory, "generate-lockfile")
    audit(directory)
    cargo(directory, "tree", "--locked", "-e", "features")
    cargo(directory, "check", "--locked")
    if mode in {"default", "desktop"}:
        cargo(directory, "run", "--locked", "--release")


def published_tests(directory):
    lock = tomllib.loads((directory / "Cargo.lock").read_text("utf8"))
    entry, = [p for p in lock["package"] if p["name"] == "metis-platform"]
    cache = Path(os.environ["CARGO_HOME"]) / "registry/cache"
    archive, = cache.glob(f"*/metis-platform-{VERSION}.crate")
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    if digest != entry["checksum"]:
        raise ValueError("registry archive checksum mismatch")
    print("Testing published archive", digest, flush=True)
    with tarfile.open(archive) as source:
        source.extractall(directory.parent, filter="data")
    cargo(directory.parent / archive.stem, "test", "--locked", "--lib", "--tests")


def package(directory, candidate):
    if candidate:
        cargo(ROOT, "test", "--locked", "-p", "metis-platform", "--lib", "--tests")
    selected = ["-p", "metis-core"] if candidate else []
    cargo(ROOT, "package", "--locked", *selected, "-p", "metis-platform")
    archive = ROOT / "target/package" / f"metis-platform-{VERSION}.crate"
    print(archive.name, hashlib.sha256(archive.read_bytes()).hexdigest(), flush=True)
    with tarfile.open(archive) as source:
        source.extractall(directory, filter="data")
    extracted = directory / archive.stem
    manifest = tomllib.loads((extracted / "Cargo.toml").read_text("utf8"))
    if "derive" not in manifest["dependencies"]["eunomia"]["features"]:
        raise ValueError("normalized manifest lost derive")
    if not candidate:
        cargo(extracted, "test", "--locked", "--lib", "--tests")
        cargo(extracted, "check", "--locked", "--features", "desktop")


if __name__ == "__main__":
    mode, = sys.argv[1:]
    with tempfile.TemporaryDirectory(dir=os.environ.get("RUNNER_TEMP")) as tmp:
        work = Path(tmp).resolve()
        if work.is_relative_to(ROOT):
            raise ValueError("consumer must be outside the checkout")
        os.environ["CARGO_HOME"] = str(work / "cargo-home")
        os.environ.pop("CARGO_TARGET_DIR", None)
        if mode in {"candidate", "package"}:
            package(work, mode == "candidate")
        else:
            consumer(work / mode, mode)
            if mode == "default":
                published_tests(work / mode)

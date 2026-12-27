"""Exercise the published library cohort with a new, isolated Cargo home."""
from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess
import tempfile
import tomllib

SOURCE = Path(__file__).resolve().parent
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
LIBRARIES = {
    "metis-core": "0.7.0", "metis-ipc": "0.7.0", "metis-platform": "0.7.1",
    "metis-ui-lang": "0.7.0", "metis-frontend": "0.7.0",
}
PROVIDERS = {
    "moirai-async-macros": "0.13.0", "moirai-crypto": "0.13.0",
    "moirai-async": "0.14.0", "moirai-transport": "0.14.0",
    "moirai-tls": "0.14.0", "moirai-http": "0.14.0",
}
MODES = [
    ([], {"default", "webview2"}),
    (["--no-default-features", "--features", "desktop"], {"desktop"}),
    (["--features", "desktop"], {"default", "desktop", "webview2"}),
]


def manifest():
    """Build a registry-only consumer from the five reviewed workspace edges."""
    root = SOURCE.parents[1]
    workspace = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]
    lines = [
        "[workspace]", "[package]", 'name = "keyed-consumer"', "publish = false",
        'version = "0.1.0"',
    ]
    for field in ("edition", "rust-version"):
        lines.append(f"{field} = {json.dumps(workspace['package'][field])}")
    lines.extend([
        "[dependencies]",
        'tracing = { version = "0.1", default-features = false, features = ["std"] }',
        'tracing-subscriber = { version = "0.3", default-features = false, features = ["fmt"] }',
    ])
    for name in sorted(LIBRARIES):
        edge = workspace["dependencies"][name]
        path = root / edge["path"] / "Cargo.toml"
        package = tomllib.loads(path.read_text())["package"]
        if (package["name"], package["version"], edge["version"]) != (name, LIBRARIES[name], LIBRARIES[name]):
            raise ValueError(f"inconsistent release identity for {name}")
        version = f'"={LIBRARIES[name]}"'
        if name == "metis-platform":
            lines.append(f"{name} = {{ version = {version}, default-features = false }}")
        else:
            lines.append(f"{name} = {version}")
    lines.extend([
        "[features]", 'default = ["metis-platform/default"]',
        'desktop = ["metis-platform/desktop"]',
    ])
    return "\n".join(lines) + "\n"


def verify_graph(meta, expected):
    nodes = {node["id"]: node for node in meta["resolve"]["nodes"]}
    direct = {dep["pkg"] for dep in nodes[meta["resolve"]["root"]]["deps"]}
    libraries = set()
    providers = set()
    for p in meta["packages"]:
        if p["id"] == meta["resolve"]["root"]:
            continue
        name, version = p["name"], p["version"]
        if p["source"] != REGISTRY:
            raise ValueError(f"non-registry package {p['id']}")
        if name in LIBRARIES:
            if version != LIBRARIES[name] or p["id"] not in direct:
                raise ValueError(f"unexpected library {p['id']}")
            libraries.add(name)
        if name == "metis-platform":
            actual = set(nodes[p["id"]]["features"])
            if actual != expected:
                raise ValueError(f"expected {expected}, resolved {actual}")
        # The published QUIC provider has a separate 0.12 dependency tree.
        if PROVIDERS.get(name) == version and p["id"] in nodes:
            providers.add(name)
    if libraries != LIBRARIES.keys() or providers != PROVIDERS.keys():
        raise ValueError(f"incomplete release graph {libraries}, {providers}")


def verify_lock(client, home):
    packages = tomllib.loads((client / "Cargo.lock").read_text())["package"]
    for p in packages:
        if p["name"] == "keyed-consumer" and "source" not in p:
            continue
        if p.get("source") != REGISTRY or not p.get("checksum"):
            raise ValueError(f"missing registry identity for {p['name']}")
        if p["name"] in LIBRARIES:
            name = f"{p['name']}-{p['version']}.crate"
            archive, = (home / "registry/cache").glob(f"index.crates.io-*/{name}")
            if hashlib.sha256(archive.read_bytes()).hexdigest() != p["checksum"]:
                raise ValueError(f"archive mismatch for {name}")
            print(name, p["checksum"], flush=True)


def main():
    client = Path(tempfile.mkdtemp(prefix="metis-registry-")).resolve()
    print(f"Consumer and evidence in {client}", flush=True)
    shutil.copytree(SOURCE / "src", client / "src")
    (client / "Cargo.toml").write_text(manifest())
    home = client / "cargo-home"
    env = {k: v for k, v in os.environ.items() if not k.startswith("CARGO_")}
    env.update(CARGO_HOME=str(home), CARGO_TARGET_DIR=str(client / "target"),
               CARGO_INCREMENTAL="0", CARGO_PROFILE_DEV_DEBUG="0")

    def cargo(*args, capture=False):
        return subprocess.run(["cargo", "+1.97.0", *args], cwd=client, env=env,
                              stdout=subprocess.PIPE if capture else None,
                              check=True, timeout=600).stdout

    host = cargo("-vV", capture=True).decode().split("host: ")[1].splitlines()[0]
    cargo("generate-lockfile")
    for flags, expected in MODES:
        info = cargo("metadata", "--format-version", "1", "--locked",
                     "--filter-platform", host, *flags, capture=True)
        verify_graph(json.loads(info), expected)
        (client / ("-".join(sorted(expected)) + ".json")).write_bytes(info)
        for profile in ("dev", "release"):
            cargo("build", "--locked", "--profile", profile, *flags)
            directory = "debug" if profile == "dev" else "release"
            binary = "keyed-consumer.exe" if os.name == "nt" else "keyed-consumer"
            subprocess.run([client / "target" / directory / binary], cwd=client,
                           env=env, check=True, timeout=60)
    verify_lock(client, home)


if __name__ == "__main__":
    main()

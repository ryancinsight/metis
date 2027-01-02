"""Value and ambiguity contracts for the authoritative workspace lock."""

import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))
from verification import workspace
import browser


class WorkspaceLockTests(unittest.TestCase):
    def test_version_comes_from_the_named_package(self):
        with tempfile.TemporaryDirectory() as temporary:
            lock = pathlib.Path(temporary) / "Cargo.lock"
            for version in ("0.2.128", "0.2.129"):
                lock.write_text('version = 4\n[[package]]\nname = "other"\nversion = "1.0.151"\n'
                                f'[[package]]\nname = "wasm-bindgen"\nversion = "{version}"\n')
                self.assertEqual(workspace.package_version(lock, "wasm-bindgen"), version)
                self.assertEqual(workspace.package_version(lock, "other"), "1.0.151")

    def test_missing_unversioned_and_duplicate_packages_are_rejected(self):
        entry = '[[package]]\nname = "wasm-bindgen"\nversion = "0.2.129"\n'
        with tempfile.TemporaryDirectory() as temporary:
            lock = pathlib.Path(temporary) / "Cargo.lock"
            for body in ('version = 4\n', '[[package]]\nname = "wasm-bindgen"\n', entry + entry):
                lock.write_text(body)
                with self.subTest(body=body), self.assertRaisesRegex(ValueError, "exactly one versioned package"):
                    workspace.package_version(lock, "wasm-bindgen")

    def test_installed_loader_matches_the_real_workspace_lock(self):
        tool = browser.wasm_bindgen()
        actual = subprocess.check_output([tool, "--version"], text=True, timeout=30).strip()
        expected = workspace.package_version(SCRIPTS.parent / "Cargo.lock", "wasm-bindgen")
        self.assertEqual(actual, f"wasm-bindgen {expected}")


class AffineBoundaryTests(unittest.TestCase):
    def test_exact_arithmetic_belongs_to_the_portable_image_renderer(self):
        source = "registry+https://github.com/rust-lang/crates.io-index"
        admits = workspace.registry_boundary
        for name in ("num-bigint", "num-integer"):
            with self.subTest(dependency=name):
                self.assertTrue(admits("metis-ui-lang", name, source))
                self.assertFalse(admits("metis-platform", name, source))
                self.assertFalse(admits("metis-ui-lang", name, source, kind="build"))
                self.assertFalse(admits("metis-ui-lang", name, source, kind="dev"))
                self.assertFalse(admits("metis-ui-lang", name, source, target="cfg(unix)"))
                self.assertFalse(admits("metis-ui-lang", name, "registry+https://example.invalid"))


class RegistryEdgeTests(unittest.TestCase):
    def test_raster_and_pal_registry_edges_are_scoped(self):
        admits = workspace.registry_boundary
        registry = "registry+https://github.com/rust-lang/crates.io-index"
        for owner, provider, target in (
            ("metis-ui-lang", "consus-raster", 'cfg(not(target_arch = "wasm32"))'),
            ("metis-web", "moirai-pal", 'cfg(target_arch = "wasm32")'),
        ):
            self.assertTrue(admits(owner, provider, registry, target=target))
            self.assertFalse(admits(owner, provider, registry))
            self.assertFalse(admits(owner, provider, registry, "dev", target=target))
            self.assertFalse(admits("metis-core", provider, registry, target=target))
            self.assertFalse(admits(owner, provider, "registry+https://example.invalid", target=target))

    def test_gaia_is_only_a_registry_example_dependency(self):
        admits = workspace.registry_boundary
        crates_io = "registry+https://github.com/rust-lang/crates.io-index"
        self.assertTrue(admits("metis-ui", "gaia-mesh", crates_io, "dev"))
        self.assertFalse(admits("metis-ui", "gaia-mesh", crates_io))
        self.assertFalse(admits("metis-core", "gaia-mesh", crates_io))
        self.assertFalse(admits("metis-ui", "gaia-mesh", "registry+https://example.invalid/index"))


class WindowsInstallerTests(unittest.TestCase):
    def test_windows_jobs_pin_a_checksum_installer_with_native_zip_extraction(self):
        workflows = SCRIPTS.parent / ".github" / "workflows"
        pin = "taiki-e/install-action@062d82859d20a0f57c83c675991076a8024f2d02"
        for name, anchor, tool in (
            ("native-transport.yml", "name: Metis QUIC", "nextest@0.9.143"),
            ("ci.yml", "name: Install pinned gate tools", "cargo-nextest@0.9.143"),
        ):
            with self.subTest(workflow=name):
                job = (workflows / name).read_text(encoding="utf-8").split(anchor, 1)[1]
                step = job.split("uses: taiki-e/install-action@", 1)[1].split("\n      - ", 1)[0]
                self.assertEqual(step.split()[0], pin.split("@")[1])
                self.assertIn(tool, step)
                self.assertIn("checksum: true", step)


if __name__ == "__main__":
    unittest.main()

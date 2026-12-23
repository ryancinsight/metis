"""Exercise gate bootstrap failures without invoking a Rust toolchain."""
import json
import os
import pathlib
import re
import runpy
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
import zipfile


SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))


class NeutralWorkspaceTests(unittest.TestCase):
    """Keep the standalone gate independent of an Atlas parent overlay."""

    def test_neutral_workspace_hides_ancestor_cargo_configuration(self):
        module = runpy.run_path(str(SCRIPTS / "verify.py"))
        physical = module["PHYSICAL_ROOT"]
        has_configuration = any(
            (directory / ".cargo" / name).is_file()
            for directory in (physical, *physical.parents)
            for name in ("config", "config.toml")
        )

        with module["neutral_workspace"]() as root:
            self.assertTrue((root / "Cargo.toml").is_file())
            if os.name == "nt" and has_configuration:
                self.assertNotEqual(root.drive, physical.drive)
                self.assertFalse((root / ".cargo" / "config.toml").is_file())
            else:
                self.assertEqual(root, physical)


class ReleaseTestBudgetTests(unittest.TestCase):
    """Keep release test compilation out of the execution budget."""

    def test_release_test_binaries_build_before_the_timed_run(self):
        source = (SCRIPTS / "verify.py").read_text(encoding="utf-8")
        build = source.index('cargo("release-test-build", ["nextest", "run", "--workspace", "--release", '
                             '"--profile", "ci", "--no-run"],\n              seconds=720)')
        run = source.index('cargo("release-tests", ["nextest", "run", "--workspace", "--release", '
                           '"--profile", "ci"])\n')
        self.assertLess(build, run)


class FormatNeutralWorkspaceTests(unittest.TestCase):
    """Keep DICOM parsing and medical display in the RITK boundary."""

    @classmethod
    def setUpClass(cls):
        cls.verify = runpy.run_path(str(SCRIPTS / "verify.py"))

    def test_format_neutral_workspace_accepts_host_packages(self):
        metadata = {
            "packages": [
                {"id": "core", "name": "metis-core", "dependencies": []},
                {"id": "web", "name": "metis-web", "dependencies": [{"name": "moirai-http"}]},
            ],
            "workspace_members": ["core", "web"],
        }
        self.verify["workspace"].format_neutral_workspace(metadata)

    def test_format_neutral_workspace_rejects_dicom_dependency(self):
        metadata = {
            "packages": [
                {"id": "host", "name": "metis-platform", "dependencies": [{"name": "ritk-dicom"}]},
            ],
            "workspace_members": ["host"],
        }
        with self.assertRaisesRegex(ValueError, "DICOM belongs in RITK"):
            self.verify["workspace"].format_neutral_workspace(metadata)

    def test_system_appearance_is_desktop_host_only(self):
        admits = self.verify["workspace"].registry_boundary
        source = "registry+https://github.com/rust-lang/crates.io-index"
        desktop = 'cfg(any(windows, target_os = "macos", target_os = "linux"))'
        self.assertTrue(admits("metis-app", "mundy", source, target=desktop))
        self.assertFalse(admits("metis-frontend", "mundy", source, target=desktop))
        self.assertFalse(admits("metis-app", "mundy", source))
        self.assertFalse(admits("metis-app", "mundy", source, "build", target=desktop))

    def test_registry_boundary_allows_only_the_owned_grapheme_policy_dependency(self):
        boundaries = self.verify["workspace"].REGISTRY_BOUNDARIES
        self.assertIn(("metis-web", "unicode-segmentation"), boundaries)
        self.assertNotIn(("metis-core", "unicode-segmentation"), boundaries)

    def test_native_grapheme_policy_is_a_non_wasm_platform_dependency(self):
        admits = self.verify["workspace"].registry_boundary
        source = "registry+https://github.com/rust-lang/crates.io-index"
        target = 'cfg(not(target_arch = "wasm32"))'
        name = "unicode-segmentation"
        self.assertTrue(admits("metis-platform", name, source, target=target))
        for owner in ("metis-core", "metis-host"):
            self.assertFalse(admits(owner, name, source, target=target))
        for other in (None, 'cfg(target_arch = "wasm32")'):
            self.assertFalse(admits("metis-platform", name, source, target=other))
        for kind in ("dev", "build"):
            self.assertFalse(admits("metis-platform", name, source, kind=kind, target=target))
        self.assertFalse(admits("metis-platform", name, "registry+https://example.invalid", target=target))

    def test_accessibility_is_a_desktop_only_platform_dependency(self):
        admits = self.verify["workspace"].registry_boundary
        target = 'cfg(any(target_os = "macos", target_os = "linux"))'
        registry = "registry+https://github.com/rust-lang/crates.io-index"
        for name in ("accesskit", "accesskit_winit"):
            self.assertTrue(admits("metis-platform", name, registry, target=target))
            self.assertFalse(admits("metis-platform", name, registry))
            self.assertFalse(admits("metis-platform", name, registry, target="cfg(windows)"))
            self.assertFalse(admits("metis-platform", name, registry, "build", target=target))
            self.assertFalse(admits("metis-platform", name, "registry+https://example.invalid", target=target))
            self.assertFalse(admits("metis-web", name, registry, target=target))

    def test_native_ime_can_read_only_the_macos_development_input_context(self):
        admits = self.verify["workspace"].registry_boundary
        registry = "registry+https://github.com/rust-lang/crates.io-index"
        mac = 'cfg(target_os = "macos")'
        for name in ("objc2-app-kit", "objc2-foundation"):
            self.assertTrue(admits("metis-platform", name, registry, "dev", target=mac))
            for kind in (None, "build"):
                self.assertFalse(admits("metis-platform", name, registry, kind, target=mac))
            for target in (None, "cfg(windows)", 'cfg(target_os = "linux")'):
                self.assertFalse(admits("metis-platform", name, registry, "dev", target=target))
            self.assertFalse(admits("metis-app", name, registry, "dev", target=mac))
            self.assertFalse(admits("metis-platform", name, "registry+https://example.invalid", "dev", target=mac))

    def test_native_driver_tracing_is_development_only(self):
        admits = self.verify["workspace"].registry_boundary
        crates_io = "registry+https://github.com/rust-lang/crates.io-index"
        for package in ("metis-platform", "metis-starter", "metis-frontend"):
            for name in ("tracing", "tracing-subscriber"):
                self.assertTrue(admits(package, name, crates_io, kind="dev"))
                for kind in (None, "build"):
                    self.assertFalse(admits(package, name, crates_io, kind=kind))
                self.assertFalse(admits(package, name, "registry+https://example.invalid", kind="dev"))

    def test_rust_browser_entries_own_only_the_wasm_start_abi_dependency(self):
        admits = self.verify["workspace"].registry_boundary
        crates_io = "registry+https://github.com/rust-lang/crates.io-index"
        for owner in ("metis-starter", "metis-web"):
            with self.subTest(owner=owner):
                self.assertTrue(admits(owner, "wasm-bindgen", crates_io))
                self.assertFalse(admits(owner, "web-sys", crates_io))
                self.assertFalse(
                    admits(
                        owner,
                        "wasm-bindgen",
                        "git+https://example.invalid/wasm-bindgen",
                    )
                )
        self.assertFalse(admits("metis-core", "wasm-bindgen", crates_io))

    def test_published_eunomia_is_admitted_only_for_the_layout_owners(self):
        admits = self.verify["workspace"].registry_boundary
        crates_io = "registry+https://github.com/rust-lang/crates.io-index"
        for owner in ("metis-platform", "metis-ui-lang"):
            with self.subTest(owner=owner):
                self.assertTrue(admits(owner, "eunomia", crates_io))
                self.assertFalse(admits(owner, "eunomia", "registry+https://example.invalid/index"))
        self.assertFalse(admits("metis-core", "eunomia", crates_io))

    def test_published_hermes_simd_is_admitted_only_for_the_rasterizer_owner(self):
        admits = self.verify["workspace"].registry_boundary
        crates_io = "registry+https://github.com/rust-lang/crates.io-index"
        self.assertTrue(admits("metis-platform", "hermes-simd", crates_io))
        self.assertFalse(admits("metis-platform", "hermes-simd", "registry+https://example.invalid/index"))
        for owner in ("metis-core", "metis-ui-lang", "metis-frontend"):
            with self.subTest(owner=owner):
                self.assertFalse(admits(owner, "hermes-simd", crates_io))

    def test_published_iris_is_admitted_only_for_visualization_consumers(self):
        admits = self.verify["workspace"].registry_boundary
        crates_io = "registry+https://github.com/rust-lang/crates.io-index"
        for owner in ("metis-frontend", "metis-platform", "metis-ui", "metis-ui-lang"):
            with self.subTest(owner=owner):
                self.assertTrue(admits(owner, "iris-viz", crates_io))
                self.assertFalse(admits(owner, "iris-viz", "registry+https://example.invalid/index"))
        for owner in ("metis-core", "metis-backend", "metis-web", "metis-ipc"):
            with self.subTest(owner=owner):
                self.assertFalse(admits(owner, "iris-viz", crates_io))
        self.assertFalse(admits("metis-ui", "unrelated-viz", crates_io))

    def test_iris_browser_fixture_admits_only_registry_dev_dependency(self):
        admits = self.verify["workspace"].registry_boundary
        crates_io = "registry+https://github.com/rust-lang/crates.io-index"
        self.assertTrue(admits("metis-web", "iris-viz", crates_io, "dev"))
        self.assertFalse(admits("metis-web", "iris-viz", crates_io))
        self.assertFalse(admits("metis-web", "iris-viz", crates_io, "build"))
        self.assertFalse(admits("metis-web", "iris-viz", "registry+https://example.invalid/index", "dev"))

    def test_gaia_requires_its_first_party_git_source(self):
        admits = self.verify["workspace"].registry_boundary
        crates_io = "registry+https://github.com/rust-lang/crates.io-index"
        self.assertFalse(admits("metis-ui", "gaia-mesh", crates_io))
        self.assertFalse(admits("metis-core", "gaia-mesh", crates_io))
        self.assertFalse(admits("metis-ui", "gaia-mesh", "registry+https://example.invalid/index"))


class BootstrapEvidenceTests(unittest.TestCase):
    """A failed new invocation must never retain an earlier green report."""

    def setUp(self):
        fixture = tempfile.TemporaryDirectory(prefix="metis-gate-test-")
        self.addCleanup(fixture.cleanup)
        self.root = pathlib.Path(fixture.name)
        scripts = self.root / "scripts"
        scripts.mkdir()
        for name in ("verify.py", "visual.py"):
            shutil.copyfile(SCRIPTS / name, scripts / name)
        shutil.copytree(SCRIPTS / "verification", scripts / "verification")
        (self.root / "Cargo.lock").write_text("version = 4\n", encoding="utf-8")
        (self.root / "rust-toolchain.toml").write_text(
            '[toolchain]\nchannel = "1.97.0"\n', encoding="utf-8"
        )
        output = self.root / "output"
        output.mkdir()
        self.report = output / "verification.json"
        self.previous = json.dumps({
            "schema": 1,
            "status": "passed",
            "stages": {"tests": "passed"},
            "revision": "previous-revision",
            "lock_sha256": "previous-lock",
            "visual": {"status": "passed"},
        }).encode("utf-8")
        self.report.write_bytes(self.previous)

    def invoke(self, *arguments):
        environment = os.environ.copy()
        environment["RUSTC"] = "deliberate-bootstrap-override"
        environment["PYTHONPATH"] = ""
        # A regression reaching tool execution cannot discover the host toolchain.
        environment["PATH"] = str(self.root / "unavailable-tools")
        return subprocess.run(
            [sys.executable, "-S", str(self.root / "scripts" / "verify.py"), *arguments],
            cwd=self.root,
            env=environment,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=10,
            check=False,
        )

    def assert_failed_report(self, result, diagnostic):
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn(diagnostic, result.stdout + result.stderr)
        report = json.loads(self.report.read_text(encoding="utf-8"))
        self.assertEqual(set(report), {"schema", "status", "stages", "commands", "error"})
        self.assertEqual(report["schema"], 1)
        self.assertEqual(report["status"], "failed")
        self.assertEqual(report["stages"], {})
        self.assertEqual(report["commands"], {})
        self.assertIn(report["error"], result.stdout + result.stderr)
        self.assertNotEqual(report["error"], "")

    def test_compiler_override_replaces_prior_success(self):
        result = self.invoke()
        self.assert_failed_report(result, "Unset RUSTC/RUSTDOC overrides")
        self.assertIn(
            "Unset RUSTC/RUSTDOC overrides",
            json.loads(self.report.read_text(encoding="utf-8"))["error"],
        )

    def test_malformed_toolchain_replaces_prior_success(self):
        (self.root / "rust-toolchain.toml").write_text("[toolchain\n", encoding="utf-8")
        self.assert_failed_report(self.invoke(), "TOMLDecodeError")

    def test_missing_visual_module_replaces_prior_success(self):
        (self.root / "scripts" / "visual.py").unlink()
        self.assert_failed_report(self.invoke(), "No module named 'visual'")

    def test_help_preserves_prior_report(self):
        result = self.invoke("--help")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("--update-snapshots", result.stdout)
        self.assertEqual(result.stderr, "")
        self.assertEqual(self.report.read_bytes(), self.previous)

    def outside_sentinel(self):
        outside = tempfile.TemporaryDirectory(prefix="metis-outside-test-")
        self.addCleanup(outside.cleanup)
        path = pathlib.Path(outside.name) / "verification.json"
        path.write_bytes(b"Unique outside work must survive a rejected gate invocation.\n")
        return path

    def assert_rejected_alias(self, sentinel):
        original = sentinel.read_bytes()
        result = self.invoke()
        self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("Unsafe", result.stdout + result.stderr)
        self.assertEqual(sentinel.read_bytes(), original)

    def test_report_hardlink_preserves_outside_file(self):
        sentinel = self.outside_sentinel()
        self.report.unlink()
        os.link(sentinel, self.report)
        self.assertEqual(self.report.stat().st_nlink, 2)
        self.assert_rejected_alias(sentinel)

    def test_output_directory_link_preserves_outside_file(self):
        sentinel = self.outside_sentinel()
        output = self.report.parent
        self.report.unlink()
        output.rmdir()
        if os.name == "nt":
            # Junction creation needs no administrator symlink privilege. The
            # native command avoids starting a second PowerShell host, which
            # can exceed the bounded fixture timeout on hosted Windows runners.
            shell = os.environ.get("COMSPEC") or shutil.which("cmd.exe")
            self.assertIsNotNone(shell, "Windows cmd creates the real junction fixture")
            result = subprocess.run(
                [shell, "/d", "/c", "mklink", "/J", str(output), str(sentinel.parent)],
                capture_output=True,
                text=True,
                timeout=10,
                check=False,
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.addCleanup(output.rmdir)
        else:
            output.symlink_to(sentinel.parent, target_is_directory=True)
            self.addCleanup(output.unlink)
        self.assertEqual(output.resolve(), sentinel.parent.resolve())
        self.assert_rejected_alias(sentinel)

class WorkflowContractTests(unittest.TestCase):
    """Keep the hosted workflow aligned with the committed local gate."""

    @classmethod
    def setUpClass(cls):
        cls.workflow = SCRIPTS.parent / ".github" / "workflows" / "ci.yml"
        cls.source = cls.workflow.read_text(encoding="utf-8")

    def test_one_pinned_pipeline_covers_supported_targets(self):
        required = (
            "pull_request:",
            "merge_group:",
            "schedule:",
            "workflow_dispatch:",
            "push:",
            "branches: [main]",
            "permissions:\n  contents: read",
            "concurrency:",
            "cancel-in-progress:",
            "python scripts/verify.py --install",
            "taiki-e/install-action@062d82859d20a0f57c83c675991076a8024f2d02",
            "cargo-nextest@0.9.143",
            "cargo-deny@0.20.2",
            "wasm-bindgen@0.2.129",
            "checksum: true",
            "cargo fetch --locked --manifest-path Cargo.toml",
            "cargo-deny fetch db",
            "output/verification.json",
            "output/build-links.json",
            "if-no-files-found: ignore",
            "workflow-lint:",
            "lockfile:",
            "adr-index:",
            "semver:",
            "semver-gate.yml",
            "fuzz:",
            "cargo fuzz list",
            'cargo fuzz run --target x86_64-unknown-linux-gnu "$target" "corpus/$target" "seeds/$target"',
            "protocol) budget=300",
            "*) budget=30",
            '-max_total_time="$budget" -rss_limit_mb=2048 -timeout=25',
        )
        for fragment in required:
            with self.subTest(fragment=fragment):
                self.assertIn(fragment, self.source)

    def test_gate_tools_use_release_binaries_with_checksums(self):
        self.assertNotIn("cargo install cargo-nextest", self.source)
        self.assertNotIn("cargo install cargo-deny", self.source)
        self.assertNotIn("cargo install wasm-bindgen-cli", self.source)
        self.assertIn("checksum: true", self.source)

    def test_external_actions_and_guards_are_revision_pinned(self):
        references = re.findall(r"^\s*(?:-\s+)?uses:\s+([^@\s]+)@([^\s#]+)", self.source, re.MULTILINE)
        self.assertGreaterEqual(len(references), 4)
        for action, revision in references:
            with self.subTest(action=action):
                self.assertRegex(revision, r"\A[0-9a-f]{40}\Z")
        atlas = "848e6649c52e8226a9abf7bc336f8cbf0e39ba08"
        for guard in ("workflow-lint.yml", "lockfile-guard.yml", "adr-index-guard.yml"):
            with self.subTest(guard=guard):
                self.assertIn(f"ryancinsight/atlas/.github/workflows/{guard}@{atlas}", self.source)

    def test_artifact_budget_runs_inside_the_pipeline_where_it_has_a_base(self):
        job = self.source.split("\n  artifact-budget:\n", 1)[1].split("\n  fuzz:\n", 1)[0]
        self.assertIn(
            "    if: >-\n"
            "      github.event_name == 'push' ||\n"
            "      (github.event_name == 'pull_request' && github.event.pull_request.draft == false)\n",
            job,
        )
        self.assertIn("uses: ryancinsight/atlas/.github/workflows/artifact-budget.yml@", job)
        self.assertFalse((self.workflow.parent / "artifact-budget.yml").exists())

    def test_draft_pull_requests_and_unsupported_hosts_are_excluded(self):
        draft_guard = "if: github.event_name != 'pull_request' || github.event.pull_request.draft == false"
        guarded_jobs = ("apple", "workflow-lint", "lockfile", "adr-index", "conformance", "native-transport")
        self.assertEqual(self.source.count(draft_guard), len(guarded_jobs))
        for job in guarded_jobs:
            block = re.search(rf"^  {re.escape(job)}:\n.*?(?=^  [\w-]+:|\Z)", self.source, re.MULTILINE | re.DOTALL)
            self.assertIsNotNone(block, job)
            self.assertIn(draft_guard, block.group(), job)
        verify = self.source.split("\n  verify:\n", 1)[1].split("\n  apple:\n", 1)[0]
        self.assertIn("github.event_name != 'schedule'", verify)
        self.assertIn("github.event_name == 'merge_group'", verify)
        self.assertIn("needs.changes.outputs.code == 'true'", verify)
        self.assertIn("merge_group:", self.source)
        self.assertIn("github.event_name == 'pull_request' && github.event.pull_request.draft == false", self.source)
        self.assertNotIn("pull_request_target", self.source)
        self.assertIn("runs-on: windows-latest", self.source)

    def test_scheduled_fuzz_campaign_is_pinned_and_bounded(self):
        fuzz = self.source.split("\n  fuzz:\n", 1)[1].split("\n  browser-assets:\n", 1)[0]
        for fragment in (
            "name: LibFuzzer parser campaign",
            "github.event_name == 'schedule' ||",
            "github.event_name == 'workflow_dispatch' ||",
            "timeout-minutes: 30",
            "protocol) budget=300",
            "*) budget=30",
            "-rss_limit_mb=2048",
            "-timeout=25",
            "RUSTUP_TOOLCHAIN: nightly-2026-08-01",
            "toolchain: nightly-2026-08-01",
            "targets: x86_64-unknown-linux-gnu",
            "tool: cargo-fuzz@0.13.2",
            "checksum: true",
            "actions/upload-artifact@ea165f8d65b6e75b540449e92b4886f43607fa02",
            "metis-fuzz-artifacts-${{ github.run_id }}",
        ):
            with self.subTest(fragment=fragment):
                self.assertIn(fragment, fuzz)
        self.assertIn("working-directory: fuzz", fuzz)
        self.assertIn("cargo metadata --locked --format-version 1 --no-deps", fuzz)
        self.assertIn("-print_final_stats=1", fuzz)
        self.assertIn("if: failure()", fuzz)

    def test_browser_runtime_runs_authenticated_fragment_matrix(self):
        for fragment in (
            "Setup Rust for HTTP boundary",
            "Build HTTP fragment service",
            "Run authenticated fragment trace",
            "scripts/browser_static_server.py",
            "--directory output/browser",
            "--port-file \"$static_port_file\"",
            "--scenario fragment",
            "--url \"$origin/http-health.html\"",
            "target/debug/metis-app",
            "--metis-http-service \"$origin\" 8766",
            "http://127.0.0.1:8766/health",
            "output/browser/runtime/$ENGINE-fragment.json",
            "matrix.engine == 'webkit'",
        ):
            with self.subTest(fragment=fragment):
                self.assertIn(fragment, self.source)
        self.assertIn("needs: browser-assets", self.source)
        self.assertIn("--text-geometry-probe", self.source)
        self.assertIn("name: metis-browser-runtime-${{ matrix.engine }}-${{ github.run_id }}", self.source)
        self.assertIn("path: output/browser/runtime", self.source)
        self.assertIn("--asset-probe", self.source)
        for fragment in (
            "name: Cross-engine text geometry",
            "needs: browser-runtime",
            "pattern: metis-browser-runtime-*-${{ github.run_id }}",
            "scripts/browser_text_cross_engine.py",
            "--trace chromium=output/browser/runtime/chromium-workbench.json",
            "--trace firefox=output/browser/runtime/firefox-workbench.json",
            "--trace webkit=output/browser/runtime/webkit-workbench.json",
            "metis-browser-text-cross-engine-${{ github.run_id }}",
        ):
            with self.subTest(fragment=fragment):
                self.assertIn(fragment, self.source)


class ReleaseWorkflowContractTests(unittest.TestCase):
    """Keep registry publication tokenless and limited to its named triggers."""

    @classmethod
    def setUpClass(cls):
        cls.workflow = SCRIPTS.parent / ".github" / "workflows" / "rust-release.yml"
        cls.source = cls.workflow.read_text(encoding="utf-8")

    def test_release_caller_uses_atlas_oidc_workflows(self):
        required = (
            "release:\n    types: [published]",
            "workflow_dispatch:",
            "release-gate: true",
            "needs: identify",
            "package: ${{ needs.identify.outputs.package }}",
            "metis-ui|metis-backend|metis-core|metis-frontend|metis-ipc|metis-platform|metis-ui-lang|metis-app|metis-web|metis-python",
            "id-token: write",
            "ryancinsight/atlas/.github/workflows/semver-gate.yml@50802ef4c975bdb1e668b94a700d8310f0348e9c",
            "ryancinsight/atlas/.github/workflows/crates-publish.yml@848e6649c52e8226a9abf7bc336f8cbf0e39ba08",
            "ryancinsight/atlas/.github/workflows/crates-publish-pending.yml@50802ef4c975bdb1e668b94a700d8310f0348e9c",
        )
        for fragment in required:
            with self.subTest(fragment=fragment):
                self.assertIn(fragment, self.source)

    def test_facade_publishes_as_metis_ui_with_library_metis(self):
        manifest = tomllib.loads((SCRIPTS.parent / "Cargo.toml").read_text(encoding="utf-8"))
        self.assertEqual(manifest["package"]["name"], "metis-ui")
        self.assertEqual(manifest["lib"]["name"], "metis")

    def test_caller_has_no_registry_secret_and_publishes_only_from_named_jobs(self):
        self.assertNotIn("secrets:", self.source)
        self.assertNotIn("CARGO_REGISTRY_TOKEN", self.source)
        for forbidden in ("private_key", "signing-key", "GPG", "SSH_PRIVATE_KEY"):
            with self.subTest(forbidden=forbidden):
                self.assertNotIn(forbidden, self.source)
        # Version-change publishing (ADR 0068) is the one push trigger: default
        # branch only, and only the publish-pending job runs on push/schedule.
        triggers = self.source.split("\non:\n", 1)[1].split("\npermissions:\n", 1)[0]
        self.assertEqual(triggers.count("push:"), 1)
        self.assertIn("  push:\n    branches: [main]\n", triggers)
        self.assertIn("  schedule:\n    - cron:", triggers)
        self.assertIn(
            "publish-pending:\n    name: Publish pending versions\n    if: github.event_name == 'push' || github.event_name == 'schedule'",
            self.source,
        )
        self.assertEqual(self.source.count("contents: write"), 1)
        self.assertIn(
            "validate:\n    needs: [identify, semver]\n    if: github.event_name == 'workflow_dispatch'",
            self.source,
        )
        self.assertIn(
            "publish:\n    needs: [identify, semver]\n    if: github.event_name == 'release' && startsWith(github.event.release.tag_name, 'crate-')",
            self.source,
        )
        dispatch_block = self.source.split("  validate:\n", 1)[1].split("  publish:\n", 1)[0]
        # GitHub checks the called workflow's nested publish job against this grant
        # before any `if:` runs, so validate must grant id-token: write; that job
        # runs only on release events, and validate runs only on dispatch.
        self.assertIn("    permissions:\n      contents: read\n      id-token: write\n", dispatch_block)
        references = re.findall(
            r"^\s*(?:-\s+)?uses:\s+([^@\s]+)@([^\s#]+)",
            self.source,
            re.MULTILINE,
        )
        self.assertEqual(len(references), 4)
        for action, revision in references:
            with self.subTest(action=action):
                self.assertRegex(revision, r"\A[0-9a-f]{40}\Z")
        self.assertNotIn("metis-cli", self.source)




if __name__ == "__main__":
    unittest.main()

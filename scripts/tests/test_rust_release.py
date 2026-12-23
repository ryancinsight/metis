"""Check the named Rust release and API comparison contracts."""
import pathlib
import re
import tomllib
import unittest


SCRIPTS = pathlib.Path(__file__).resolve().parents[1]


class ReleaseWorkflowContractTests(unittest.TestCase):
    """Keep registry publication tokenless and limited to its named triggers."""

    @classmethod
    def setUpClass(cls):
        cls.workflow = SCRIPTS.parent / ".github" / "workflows" / "rust-release.yml"
        cls.source = cls.workflow.read_text(encoding="utf-8")

    def test_api_checks_use_each_revision_lock_and_pin_the_same_tooling(self):
        for workflow in ("ci.yml", "rust-release.yml"):
            with self.subTest(workflow=workflow):
                source = self.workflow.with_name(workflow).read_text(encoding="utf-8")
                job = source.split("\n  semver:\n", 1)[1].split("\n\n", 1)[0]
                tool = re.search(r"semver-gate\.yml@([a-f0-9]{40})$", job, re.M)
                self.assertIsNotNone(tool)
                self.assertIn(f"atlas-ref: {tool.group(1)}", job)
                self.assertIn('rust-toolchain: "1.97.0"', job)
                if workflow == "rust-release.yml":
                    self.assertIn("baseline-source: locked-registry", job)
                    self.assertIn("release-gate: true", job)

    def test_release_caller_uses_atlas_oidc_workflows(self):
        required = (
            "release:\n    types: [published]",
            "workflow_dispatch:",
            "release-gate: true",
            "needs: identify",
            "package: ${{ needs.identify.outputs.package }}",
            "metis-ui|metis-backend|metis-core|metis-frontend|metis-ipc|metis-platform|metis-ui-lang|metis-app|metis-web|metis-python",
            "id-token: write",
            "ryancinsight/atlas/.github/workflows/semver-gate.yml@8a47e50309b770b7e7a89c81fafc1d13039df568",
            "atlas-ref: 8a47e50309b770b7e7a89c81fafc1d13039df568",
            "baseline-source: locked-registry",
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

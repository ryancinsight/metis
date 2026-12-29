"""Publish a complete snapshot before each potentially blocking desktop operation."""

from __future__ import annotations

from contextlib import contextmanager
import json
from pathlib import Path
from tempfile import NamedTemporaryFile
from typing import Any, Iterator


UNICODE_FIXTURES = {
    "cjk-direct": "東京",
    "combining": "e\u0301",
    "emoji": "👩‍🔬",
    "mixed-direction": "ABC אבג 123",
}


class CaptureTrace:
    """The last on-disk snapshot is non-passing until every required edit returns."""

    def __init__(
        self, manifest: Path, revision: str, command: list[str], layout: str | None,
    ) -> None:
        self.manifest = manifest
        self.layout = layout
        self.command = command
        self.revision = revision
        self.methods: list[dict[str, str]] = []
        self.journey: dict[str, Any] = (
            {"status": "not_requested"} if layout is None
            else {"status": "not_started", "requested_layout": layout}
        )
        self.fixtures: dict[str, dict[str, Any]] = {}

    def _publish(self, status: str, **details: str) -> dict[str, Any]:
        snapshot = {
            "schema": 1,
            "source_revision": self.revision,
            "command": self.command,
            "host_input_methods": self.methods,
            "ime_journey": self.journey,
            "unicode_fixtures": self.fixtures,
            "status": status,
            **details,
        }
        # Close before rename on Windows. Use the same directory so the
        # replacement is atomic even when TEMP lives on a different drive.
        stream = NamedTemporaryFile(
            dir=self.manifest.parent, mode="w", encoding="utf-8", delete=False
        )
        temporary = Path(stream.name)
        try:
            with stream:
                json.dump(snapshot, stream, ensure_ascii=False, indent=2, sort_keys=True)
                stream.write("\n")
            temporary.replace(self.manifest)
        finally:
            temporary.unlink(missing_ok=True)
        return snapshot

    @contextmanager
    def stage(self, name: str) -> Iterator[None]:
        self._publish("in_progress", stage=name)
        try:
            yield
        except Exception as error:
            self._publish("blocked", stage=name, reason=str(error))
            raise

    def finish(self) -> dict[str, Any]:
        status = self.journey["status"]
        expected = {"not_requested"} if self.layout is None else {"passed", "blocked"}
        if (status not in expected or self.fixtures.keys() != UNICODE_FIXTURES.keys()
                or any(item["checks"] != {"value_exact": True, "pixels_changed": True}
                       for item in self.fixtures.values())):
            raise RuntimeError("Cannot finalize an incomplete input capture")
        return self._publish("unicode_only" if self.layout is None else status)

"""Source identities for software rendering evidence."""
import hashlib
import json
import pathlib
import re


class VisualError(ValueError):
    """Capture validation failed; report_path identifies collected review evidence."""
    def __init__(self, message, report_path=None):
        super().__init__(message)
        self.report_path = report_path


def _require(condition, message):
    if not condition:
        raise VisualError(message)


def source_digest(path):
    """Preserve every font byte. Normalize line endings only in text sources."""
    content = path.read_bytes()
    if path.suffix.lower() == ".ttf":
        return hashlib.sha256(content).hexdigest()
    return hashlib.sha256(content.replace(b"\r\n", b"\n").replace(b"\r", b"\n")).hexdigest()


def _fixture(root, provenance):
    _require(isinstance(provenance, dict) and isinstance(provenance.get("sources"), dict)
             and isinstance(provenance.get("host"), str) and provenance["host"], "Missing source provenance")
    _require(re.fullmatch(r"[0-9a-f]{64}", provenance.get("lock_sha256", "")) is not None,
             "Malformed lock provenance")
    _require(source_digest(root / "Cargo.lock") == provenance["lock_sha256"],
             "Stale lock provenance")
    selected = {}
    sources = provenance["sources"]
    for path_text, digest in sources.items():
        path = pathlib.Path(path_text).resolve()
        _require(isinstance(digest, str) and re.fullmatch(r"[0-9a-f]{64}", digest) is not None,
                 "Malformed source digest")
        _require(path.is_file() and source_digest(path) == digest,
                 f"Stale source provenance: {path}")
    roots = (root / "examples" / "presentation", root / "crates" / "metis-frontend" / "src",
             root / "crates" / "metis-platform" / "src", root / "crates" / "metis-ui-lang" / "src")
    paths = {root / "examples" / "presentation.rs", root / "examples" / "image.rs"}
    paths.update(path for directory in roots for path in directory.rglob("*.rs"))
    # The embedded typefaces decide every text pixel.
    paths.update((root / "crates" / "metis-platform" / "fonts").rglob("*.ttf"))
    for path in paths:
        digest = sources.get(str(path.resolve()))
        _require(digest is not None, f"Missing fixture source provenance: {path}")
        selected[path.relative_to(root).as_posix()] = digest
    encoded = json.dumps({"sources": selected, "lock_sha256": provenance["lock_sha256"]}, sort_keys=True).encode()
    return hashlib.sha256(encoded).hexdigest()

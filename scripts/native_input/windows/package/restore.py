"""Reassemble the signed-in verification kit from its exact Actions build."""
import hashlib
import io
import json
import pathlib
import sys
import zipfile

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[3]
RECEIPT = "4156aa85d9f7681349cbe63646c36d8e22787b97f9c39e9d199b73cf3cdb5fee"


def restore(artifact: pathlib.Path, destination: pathlib.Path) -> None:
    manifest = (HERE / "receipt.json").read_bytes()
    if hashlib.sha256(manifest).hexdigest() != RECEIPT:
        raise SystemExit("Unexpected kit receipt")
    receipt = json.loads(manifest)
    archive = artifact.read_bytes()
    if hashlib.sha256(archive).hexdigest() != receipt["source_artifact_sha256"]:
        raise SystemExit("Unexpected Actions artifact digest")
    contents = {"receipt.json": manifest}
    with zipfile.ZipFile(io.BytesIO(archive)) as build:
        report = json.loads(build.read("verification.json"))
        if (report["revision"] != receipt["revision"] or report["status"] != "passed"
                or report["lock_sha256"] != receipt["cargo_lock_sha256"]
                or report["stages"]["distribution"] != "passed"):
            raise SystemExit("Wrong Windows distribution verification")
        for name, digest in receipt["sha256"].items():
            if name.startswith("app/"):
                data = build.read("distribution/latest/package/" + name)
            else:
                base = HERE if name in ("verify.py", "README.txt") else ROOT
                data = (base / name).read_bytes()
            if hashlib.sha256(data).hexdigest() != digest:
                raise SystemExit(f"Kit mismatch in {name}")
            contents[name] = data
    destination.mkdir(parents=True)
    for name, data in contents.items():
        path = destination / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)


if __name__ == "__main__":
    restore(pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]))

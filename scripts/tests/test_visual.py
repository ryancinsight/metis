"""Independent codec fixtures and end-to-end visual evidence failure tests."""
import csv
import hashlib
import io
import json
import os
import pathlib
import struct
import shutil
import subprocess
import sys
import tempfile
import unittest
import zlib

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
import visual
from verification.visual_sources import source_digest


def png_fixture(width, height, pixels, *, filters=None, idat_parts=1, extra=(), header=None,
                level=1, trailing=b""):
    """PNG written chunk by chunk here, independent of the production encoder.

    `filters` gives each row's filter byte (the row bytes are stored as given,
    so a nonzero byte marks a filtered row); `idat_parts` splits the image data
    across several IDAT chunks; `extra` inserts chunks after the header.
    """
    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    rgba = bytearray(len(pixels))
    rgba[0::4], rgba[1::4], rgba[2::4], rgba[3::4] = pixels[2::4], pixels[1::4], pixels[0::4], pixels[3::4]
    stride = width * 4
    rows = [bytes((filters[row] if filters else 0,)) + bytes(rgba[row * stride:(row + 1) * stride])
            for row in range(height)]
    compressed = zlib.compress(b"".join(rows), level)
    step = -(-len(compressed) // idat_parts)
    parts = [compressed[index:index + step] for index in range(0, len(compressed), step)]
    ihdr = header if header is not None else struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + b"".join(chunk(*item) for item in extra)
            + b"".join(chunk(b"IDAT", part) for part in parts) + chunk(b"IEND", b"") + trailing)


def bmp_fixture(width, height, pixels):
    image_size = width * height * 4
    header = struct.pack("<2sIII IiiHHII16s", b"BM", 54 + image_size, 0, 54,
                         40, width, height, 1, 32, 0, image_size, bytes(16))
    stride = width * 4
    return header + b"".join(pixels[row * stride:(row + 1) * stride] for row in reversed(range(height)))


def solid_png(color="#000000", first_length=800):
    """800x600 black fixture whose first row starts with `first_length` pixels of `color`."""
    red, green, blue = bytes.fromhex(color[1:])
    pixels = bytearray(bytes((0, 0, 0, 255)) * (800 * 600))
    pixels[:first_length * 4] = bytes((blue, green, red, 255)) * first_length
    return png_fixture(800, 600, bytes(pixels))


def semantics_fixture(name):
    state = {"form": "idle", "form-menu": "idle", "form-menu-dark": "idle", "form-focus": "idle",
             "form-success": "success", "form-edited": "idle",
             "form-rejected": "rejected", "form-corrected": "success",
             "form-disconnected": "disconnected", "form-recovered": "success"}[name]
    observation = {"state": state}
    if state == "success":
        observation.update(rate_ml_hr="0.36", drug_rate_mg_hr="0.72", audit_sequence_id="2")
    elif state != "idle":
        observation["error_code"] = "12289" if state == "rejected" else "16386"
    labels = {key: key for key in ("status-badge", "label-patient", "label-weight", "label-conc",
                                   "label-dose", "output-rate", "output-status", "output-signature")}
    return {"meta": {"schema": "1", "scenario": name, "target": "software", "width": "800",
                     "height": "600", "scale": "1.000x", "font": "atkinson-hyperlegible"},
            "input": {"patient_id": 'patient, "quoted"', "weight_kg": "60", "concentration_mg_ml": "2", "target_dose_mcg_kg_min": "0.2"},
            "observed": observation.copy(), "expected": observation.copy(), "label": labels,
            "text": {str(i): text for i, text in enumerate(labels.values())},
            "geometry": {str(i): f"0 {i * 20} 14 90 18" for i in range(len(labels))},
            "action": {"0": 'set patient, "quoted"\nsubmit'}}


def encode_semantics(values):
    stream = io.StringIO(newline="")
    writer = csv.writer(stream)
    writer.writerow(["category", "key", "value"])
    for category, fields in values.items():
        writer.writerows((category, key, value) for key, value in fields.items())
    return stream.getvalue().encode()


class CodecTests(unittest.TestCase):
    def setUp(self):
        self.pixels = bytes((0, 0, 255, 255, 0, 255, 0, 128, 255, 0, 0, 255, 0, 0, 0, 255))
        self.image = (2, 2, self.pixels)

    def test_independent_bitmap_and_png_values(self):
        self.assertEqual(visual.decode_bitmap(bmp_fixture(2, 2, self.pixels)), self.image)
        self.assertEqual(visual.decode_png(png_fixture(2, 2, self.pixels)), self.image)
        self.assertEqual(visual.decode_png(png_fixture(2, 2, self.pixels, idat_parts=3)), self.image)
        self.assertEqual(visual.decode_png(visual.encode_png(self.image)), self.image)

    def test_bitmap_header_and_truncation_are_rejected_before_pixels(self):
        valid = bmp_fixture(2, 2, self.pixels)
        altered = bytearray(valid)
        struct.pack_into("<i", altered, 18, 801)
        for malformed in (b"", valid[:53], valid[:-1], valid + b"x", bytes(altered), b"xx" + valid[2:]):
            with self.subTest(length=len(malformed)), self.assertRaises(visual.VisualError):
                visual.decode_bitmap(malformed)

    def test_png_admits_only_the_writer_encoding(self):
        valid = png_fixture(2, 2, self.pixels)
        corrupt_crc = bytearray(valid)
        corrupt_crc[29] ^= 1
        header = struct.pack(">IIBBBBB", 2, 2, 8, 6, 0, 0, 0)
        malformed = {
            "empty": b"",
            "signature": b"\x89PNG\r\n\x1a\x0b" + valid[8:],
            "truncated": valid[:-1],
            "trailing": png_fixture(2, 2, self.pixels, trailing=b"x"),
            "crc": bytes(corrupt_crc),
            "ancillary": png_fixture(2, 2, self.pixels, extra=((b"tEXt", b"k\x00v"),)),
            "filtered": png_fixture(2, 2, self.pixels, filters=(0, 1)),
            "interlaced": png_fixture(2, 2, self.pixels, header=header[:-1] + b"\x01"),
            "depth": png_fixture(2, 2, self.pixels, header=header[:8] + b"\x10" + header[9:]),
            "rgb": png_fixture(2, 2, self.pixels, header=header[:9] + b"\x02" + header[10:]),
            "width": png_fixture(2, 2, self.pixels, header=struct.pack(">II", 801, 2) + header[8:]),
            "short data": png_fixture(2, 2, self.pixels, header=struct.pack(">II", 2, 3) + header[8:]),
            "long data": png_fixture(2, 2, self.pixels, header=struct.pack(">II", 2, 1) + header[8:]),
            "oversized": b"x" * (visual.MAX_BYTES + 1),
        }
        for name, content in malformed.items():
            with self.subTest(name), self.assertRaises(visual.VisualError):
                visual.decode_png(content)

    def test_difference_has_exact_count_bounds_and_colors(self):
        actual = bytearray(self.pixels)
        actual[4:8] = bytes((0, 0, 0, 255))
        actual[8:12] = bytes((0, 0, 0, 255))
        stats, image = visual.difference(self.image, (2, 2, bytes(actual)))
        self.assertEqual(stats, {"changed_pixels": 2, "bounds": [0, 0, 2, 2]})
        self.assertEqual(image[2], bytes((0, 0, 0, 255, 0, 0, 255, 255, 0, 0, 255, 255, 0, 0, 0, 255)))
        unchanged, _ = visual.difference(self.image, self.image)
        self.assertEqual(unchanged, {"changed_pixels": 0, "bounds": None})
        with self.assertRaises(visual.VisualError):
            visual.difference(self.image, (2, 2, b""))

    def test_semantics_quotes_duplicate_fields_missing_labels_and_geometry(self):
        values = semantics_fixture("form")
        encoded = encode_semantics(values)
        self.assertEqual(visual.read_semantics(encoded, "form"), values)
        with self.assertRaises(visual.VisualError):
            visual.read_semantics(encoded + b"observed,state,idle\r\n", "form")
        for category, key, replacement in (("geometry", "0", "799 0 14 90 18"), ("meta", "width", "801"),
                                            ("input", "weight_kg", "NaN"), ("label", "output-rate", None)):
            changed = semantics_fixture("form")
            if replacement is None:
                del changed[category][key]
            else:
                changed[category][key] = replacement
            with self.subTest(category=category), self.assertRaises(visual.VisualError):
                visual.read_semantics(encode_semantics(changed), "form")

    def test_oracle_preserves_numeric_bound_and_rejects_fake_integer(self):
        values = semantics_fixture("form-success")
        values["observed"]["rate_ml_hr"] = repr(0.36 + sys.float_info.epsilon * 0.36)
        self.assertEqual(visual._oracle(values), [])
        values["observed"]["rate_ml_hr"] = "0.40"
        self.assertEqual(visual._oracle(values)[0]["path"], "observed.rate_ml_hr")
        for field, invalid in (("audit_sequence_id", "garbage"), ("audit_sequence_id", "0"),
                               ("audit_sequence_id", str(2**64))):
            values = semantics_fixture("form-success")
            values["observed"][field] = values["expected"][field] = invalid
            with self.assertRaises(visual.VisualError):
                visual._oracle(values)
        values = semantics_fixture("form-rejected")
        values["observed"]["error_code"] = values["expected"]["error_code"] = "65536"
        with self.assertRaises(visual.VisualError):
            visual._oracle(values)


class EvidenceTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = pathlib.Path(self.temp.name).resolve()
        self.output = self.root / "output"
        self.asset_pixels = bytes((0, 0, 255, 255, 0, 255, 0, 128,
                                  255, 0, 0, 255, 0, 0, 0, 255))
        (self.root / "docs/manual/images").mkdir(parents=True)
        self.sources = {}
        fonts = ("AtkinsonHyperlegible-Regular.ttf", "AtkinsonHyperlegible-Bold.ttf",
                 "mplus/MPLUS1p-Regular.ttf", "mplus/MPLUS1p-Bold.ttf")
        for relative in ("examples/presentation.rs", "examples/presentation/capture.rs", "examples/image.rs",
                         "crates/metis-frontend/src/presentation.rs", *(f"crates/metis-platform/fonts/{f}" for f in fonts)):
            path = self.root / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            if path.suffix == ".ttf":
                path.write_bytes((pathlib.Path(__file__).resolve().parents[2] / relative).read_bytes())
            else:
                path.write_text(f"// Fixture source: {relative}\n", encoding="utf-8")
            self.sources[str(path.resolve())] = source_digest(path)
        self.lock = b"# Independent comparison fixture lock\n"
        (self.root / "Cargo.lock").write_bytes(self.lock)
        self.provenance = {"sources": self.sources, "host": "independent-fixture",
                           "lock_sha256": hashlib.sha256(self.lock).hexdigest()}

    def produce(self):
        self.provenance["run_nonce"] = visual.begin_run(self.output)
        black = bytes((0, 0, 0, 255)) * (800 * 600)
        for name in visual.CAPTURES:
            (self.output / f"{name}.png").write_bytes(solid_png())
            (self.output / f"{name}.bmp").write_bytes(bmp_fixture(800, 600, black))
            (self.output / f"{name}.csv").write_bytes(encode_semantics(semantics_fixture(name)))
        for name in visual.PROBES:
            (self.output / f"{name}.png").write_bytes(solid_png("#ff0000", 1))
            (self.output / f"{name}.bmp").write_bytes(bmp_fixture(800, 600, bytes((0, 0, 255, 255)) + black[4:]))
        (self.output / "image-placement.png").write_bytes(png_fixture(2, 2, self.asset_pixels))
        (self.output / "form-transition.png").write_bytes(png_fixture(2, 2, self.asset_pixels))

    def report_failure(self, update=False):
        with self.assertRaises(visual.VisualError) as failure:
            visual.compare(self.root, self.output, self.provenance, update)
        self.assertEqual(failure.exception.report_path, self.output / "visual/latest/report.json")
        return json.loads(failure.exception.report_path.read_text(encoding="utf-8"))

    def test_baseline_acceptance_and_collection_of_every_failure(self):
        self.produce()
        first = visual.compare(self.root, self.output, self.provenance, update=True)
        self.assertEqual(first["status"], "passed")
        self.assertEqual(set(first["captures"]), set(visual.CAPTURES))
        self.assertEqual(first["assets"]["image-placement"]["status"], "passed")
        self.assertEqual(first["probes"]["probe-label"]["pixels"], {"changed_pixels": 1, "bounds": [0, 0, 1, 1]})
        baseline_path = self.root / "docs/manual/images/captures.json"
        baseline = baseline_path.read_bytes()
        baseline_value = json.loads(baseline)
        self.assertEqual(baseline_value["schema"], 2)
        self.assertNotIn("fixture_sha256", baseline_value)
        self.produce()
        second = visual.compare(self.root, self.output, self.provenance)
        self.assertEqual(second["status"], "passed")
        self.assertEqual(second["fixture_sha256"], first["fixture_sha256"])
        self.assertEqual(baseline_path.read_bytes(), baseline)
        # Recompare the same capture run after corruption: no begin_run call may
        # be needed to invalidate the second comparison's old success manifest.
        (self.output / "form.png").unlink()
        (self.output / "form-menu.csv").write_bytes(b"invalid semantic capture")
        (self.output / "form-menu-dark.png").write_bytes(solid_png("#ffffff", 1))
        (self.output / "form-focus.png").write_bytes(png_fixture(2, 2, bytes(16)))
        (self.output / "form-success.bmp").write_bytes(b"BM")
        wrong_pixels = bytearray((self.output / "form-edited.bmp").read_bytes())
        wrong_pixels[54] = 255
        (self.output / "form-edited.bmp").write_bytes(wrong_pixels)
        values = semantics_fixture("form-rejected")
        values["observed"]["error_code"] = "16386"
        (self.output / "form-rejected.csv").write_bytes(encode_semantics(values))
        values = semantics_fixture("form-corrected")
        values["geometry"]["0"] = "799 0 14 90 18"
        (self.output / "form-corrected.csv").write_bytes(encode_semantics(values))
        (self.output / "form-disconnected.png").write_bytes(b"x" * (visual.MAX_BYTES + 1))
        values = semantics_fixture("form-recovered")
        values["action"]["0"] = "different input trace"
        (self.output / "form-recovered.csv").write_bytes(encode_semantics(values))
        failed = self.report_failure()
        self.assertEqual([item["status"] for item in failed["captures"].values()], ["failed"] * len(visual.CAPTURES))
        self.assertIn("BMP and PNG pixels disagree", failed["captures"]["form-edited"]["errors"])
        self.assertIn("Capture viewport differs", failed["captures"]["form-focus"]["errors"])
        self.assertEqual(failed["captures"]["form-rejected"]["semantic_diff"][0]["path"], "observed.error_code")
        self.assertTrue(any(item["path"] == "action.0" for item in failed["captures"]["form-recovered"]["semantic_diff"]))
        self.assertEqual(baseline_path.read_bytes(), baseline)
        self.assertFalse((self.output / "visual/latest/manifest.json").exists())

    def test_source_only_change_keeps_baseline_and_pixel_change_fails(self):
        self.produce()
        first = visual.compare(self.root, self.output, self.provenance, update=True)
        baseline_path = self.root / "docs/manual/images/captures.json"
        baseline = baseline_path.read_bytes()

        source = self.root / "examples/presentation/capture.rs"
        source.write_text("// Changed trace\n", encoding="utf-8")
        self.provenance["sources"][str(source.resolve())] = source_digest(source)
        # Compare the unchanged capture run against the new source provenance.
        second = visual.compare(self.root, self.output, self.provenance)
        self.assertEqual(second["status"], "passed")
        self.assertNotEqual(second["fixture_sha256"], first["fixture_sha256"])
        self.assertEqual(second["provenance"]["sources"][str(source.resolve())],
                         source_digest(source))
        self.assertEqual(baseline_path.read_bytes(), baseline)

        (self.output / "form.png").write_bytes(solid_png("#ff0000", 1))
        black = bytes((0, 0, 0, 255)) * (800 * 600)
        red_pixel = bytes((0, 0, 255, 255)) + black[4:]
        (self.output / "form.bmp").write_bytes(bmp_fixture(800, 600, red_pixel))
        failed = self.report_failure()
        self.assertIn("Golden PNG pixels differ", failed["captures"]["form"]["errors"])
        self.assertEqual(failed["captures"]["form"]["pixels"],
                         {"changed_pixels": 1, "bounds": [0, 0, 1, 1]})
        self.assertEqual(baseline_path.read_bytes(), baseline)

    def test_unavailable_baseline_does_not_report_hash_corruption(self):
        self.produce()
        visual.compare(self.root, self.output, self.provenance, update=True)
        source = pathlib.Path(next(iter(self.sources)))
        source.write_bytes(b"// Changed source\n")
        failed = self.report_failure()
        self.assertEqual(failed["errors"], [f"Stale source provenance: {source}"])
        self.assertEqual([item["errors"] for item in failed["captures"].values()], [[]] * len(visual.CAPTURES))
        self.assertFalse((self.output / "visual/latest/manifest.json").exists())

    def test_corrupt_baseline_hash_fails_with_equal_pixels(self):
        self.produce()
        visual.compare(self.root, self.output, self.provenance, update=True)
        baseline_path = self.root / "docs/manual/images/captures.json"
        baseline = json.loads(baseline_path.read_bytes())
        baseline["captures"]["form"]["image_sha256"] = "0" * 64
        baseline_path.write_bytes(json.dumps(baseline).encode())
        failed = self.report_failure()
        self.assertEqual(failed["errors"], [])
        self.assertEqual(failed["captures"]["form"]["errors"],
                         ["Golden PNG hash differs from its semantic baseline"])
        self.assertEqual(failed["captures"]["form"]["pixels"],
                         {"changed_pixels": 0, "bounds": None})
        self.assertFalse((self.output / "visual/latest/manifest.json").exists())

    def test_asset_golden_mismatch_is_reported(self):
        self.produce()
        visual.compare(self.root, self.output, self.provenance, update=True)
        (self.output / "image-placement.png").write_bytes(png_fixture(2, 2, bytes(16)))
        failed = self.report_failure()
        self.assertEqual(failed["assets"]["image-placement"]["status"], "failed")
        self.assertIn("Golden PNG pixels differ", failed["assets"]["image-placement"]["errors"])
        self.assertEqual(failed["assets"]["image-placement"]["pixels"]["changed_pixels"], 4)

    def test_bad_oracles_or_provenance_never_update_baselines(self):
        self.produce()
        values = semantics_fixture("form-success")
        values["observed"]["rate_ml_hr"] = "0"
        (self.output / "form-success.csv").write_bytes(encode_semantics(values))
        self.provenance["run_nonce"] = "0" * 32
        self.provenance["sources"][next(iter(self.sources))] = "0" * 64
        failed = self.report_failure(update=True)
        self.assertIn("Missing current begin_run marker", failed["errors"])
        self.assertEqual(failed["captures"]["form-success"]["semantic_diff"][0]["actual"], "0")
        self.assertFalse((self.root / "docs/manual/images/captures.json").exists())

    def test_fixture_digest_is_portable_and_tracks_nested_source(self):
        digest = visual._fixture(self.root, self.provenance)
        with tempfile.TemporaryDirectory() as other_directory:
            other_root = pathlib.Path(other_directory).resolve()
            shutil.copytree(self.root, other_root, dirs_exist_ok=True)
            copied_sources = {str(other_root / pathlib.Path(key).relative_to(self.root)): value
                              for key, value in self.sources.items()}
            other_provenance = {**self.provenance, "sources": copied_sources}
            self.assertEqual(visual._fixture(other_root, other_provenance), digest)
        for key, original_digest in list(self.sources.items()):
            path = pathlib.Path(key)
            with self.subTest(path=path.name):
                original = path.read_bytes()
                if path.suffix == ".ttf":
                    self.assertEqual(original_digest, hashlib.sha256(original).hexdigest())
                    path.write_bytes(original.replace(b"\r", b"\n", 1))
                else:
                    path.write_bytes(original + b"// Changed trace\n")
                with self.assertRaisesRegex(visual.VisualError, "Stale source"):
                    visual._fixture(self.root, self.provenance)
                self.sources[key] = source_digest(path)
                self.assertNotEqual(visual._fixture(self.root, self.provenance), digest)
                del self.sources[key]
                with self.assertRaisesRegex(visual.VisualError, "Missing fixture source"):
                    visual._fixture(self.root, self.provenance)
                path.write_bytes(original)
                self.sources[key] = original_digest

    def test_fixture_digest_uses_canonical_lf_source_bytes(self):
        digest = visual._fixture(self.root, self.provenance)
        path = self.root / "examples/presentation/capture.rs"
        original = path.read_bytes()
        canonical = original.replace(b"\r\n", b"\n").replace(b"\r", b"\n")
        path.write_bytes(canonical.replace(b"\n", b"\r\n"))
        self.assertEqual(source_digest(path), self.sources[str(path.resolve())])
        lock = self.root / "Cargo.lock"
        lock.write_bytes(self.lock.replace(b"\n", b"\r\n"))
        self.assertEqual(source_digest(lock), self.provenance["lock_sha256"])
        self.assertEqual(visual._fixture(self.root, self.provenance), digest)

    def test_source_provenance_rejects_stale_lock_and_missing_host(self):
        for changed, message in (({"lock_sha256": "a" * 64}, "Stale lock provenance"),
                                 ({"host": ""}, "Missing source provenance")):
            with self.subTest(changed=changed), self.assertRaisesRegex(visual.VisualError, message):
                visual._fixture(self.root, {**self.provenance, **changed})

    def test_json_rejects_duplicate_fields_and_nonfinite_constants(self):
        path = self.root / "provenance.json"
        for content in ('{"schema":1,"schema":2}', '{"sources":{"path":"a","path":"b"}}',
                        '{"value":NaN}', '{"value":Infinity}', '[incomplete'):
            path.write_text(content, encoding="utf-8")
            with self.subTest(content=content), self.assertRaises(visual.VisualError):
                visual._load_json(path)
        path.write_text('{"schema":1}', encoding="utf-8")
        self.assertEqual(visual._load_json(path), {"schema": 1})

    def test_owned_paths_reject_resolved_escape(self):
        with self.assertRaises(visual.VisualError):
            visual._owned(self.root / ".." / "outside.png", self.root)
        self.assertEqual(visual._owned(self.output / "form.png", self.root), self.output / "form.png")

    def test_owned_retention_and_json_writes_reject_actual_hardlinks(self):
        visual.begin_run(self.output)
        original = self.root / "unique.txt"
        original.write_text("unique work", encoding="utf-8")
        link = self.output / "visual/latest/manifest.json"
        os.link(original, link)
        with self.assertRaisesRegex(visual.VisualError, "Hardlinked"):
            visual._owned(link, self.output)
        with self.assertRaisesRegex(visual.VisualError, "Hardlinked"):
            visual._json(link, {"status": "running"})
        with self.assertRaisesRegex(visual.VisualError, "Hardlinked"):
            visual.begin_run(self.output)
        self.assertEqual(original.read_text(encoding="utf-8"), "unique work")
        self.assertEqual(link.stat().st_nlink, 2)

    def test_owned_retention_and_json_writes_reject_directory_redirects(self):
        target = self.output / "user-data"
        (target / "latest").mkdir(parents=True)
        original = target / "latest/report.json"
        original.write_text("unique work", encoding="utf-8")
        link = self.output / "visual"
        if sys.platform == "win32":
            subprocess.run(["cmd", "/d", "/c", "mklink", "/J", str(link), str(target)],
                           capture_output=True, text=True, timeout=5, check=True)
        else:
            link.symlink_to(target, target_is_directory=True)
        try:
            # The redirect remains within output, so a containment-only check is insufficient.
            with self.assertRaisesRegex(visual.VisualError, "redirected"):
                visual.begin_run(self.output)
            with self.assertRaisesRegex(visual.VisualError, "redirected"):
                visual._json(link / "latest/report.json", {"status": "running"})
            self.assertEqual(original.read_text(encoding="utf-8"), "unique work")
        finally:
            if sys.platform == "win32":
                link.rmdir()
            else:
                link.unlink()

    def test_cli_invalid_provenance_clears_previous_success_evidence(self):
        visual.begin_run(self.output)
        latest = self.output / "visual/latest"
        provenance_path = self.output / "provenance.json"
        for content in ("not-json", None):
            if content is None:
                provenance_path.unlink()
            else:
                provenance_path.write_text(content, encoding="utf-8")
            for name in ("report.json", "manifest.json"):
                (latest / name).write_text('{"status":"passed"}', encoding="utf-8")
            result = subprocess.run([sys.executable, str(pathlib.Path(visual.__file__)),
                                     "--root", str(self.root), "--output", str(self.output),
                                     "--provenance", str(provenance_path)],
                                    capture_output=True, text=True, timeout=60, check=False)
            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertFalse((latest / "manifest.json").exists())
            failed = json.loads((latest / "report.json").read_text(encoding="utf-8"))
            self.assertEqual(failed["status"], "failed")
            self.assertEqual(set(failed["captures"]), set(visual.CAPTURES))
            self.assertTrue(any("provenance.json" in error for error in failed["errors"]))

    def test_report_write_failure_cannot_publish_success_manifest(self):
        visual.begin_run(self.output)
        latest = self.output / "visual/latest"
        original = self.root / "unique-report.txt"
        original.write_text("unique work", encoding="utf-8")
        os.link(original, latest / "report.json")
        with self.assertRaises(visual.VisualError) as failure:
            visual._record(latest, {"schema": 1, "status": "passed"}, publish=True)
        self.assertEqual(failure.exception.report_path, latest / "report.json")
        self.assertFalse((latest / "manifest.json").exists())
        self.assertEqual(original.read_text(encoding="utf-8"), "unique work")
        (latest / "manifest.json").write_text('{"status":"passed"}', encoding="utf-8")
        with self.assertRaises(visual.VisualError):
            visual.compare(self.root, self.output, self.provenance)
        self.assertFalse((latest / "manifest.json").exists())
        self.assertEqual(original.read_text(encoding="utf-8"), "unique work")

    def test_begin_run_rotates_only_known_files_and_erases_stale_captures(self):
        nonce = visual.begin_run(self.output)
        latest, previous = self.output / "visual/latest", self.output / "visual/previous"
        (latest / "report.json").write_text('"first"', encoding="utf-8")
        (latest / "user-notes.txt").write_text("unique work", encoding="utf-8")
        (self.output / "form.png").write_text("old capture", encoding="utf-8")
        self.assertNotEqual(visual.begin_run(self.output), nonce)
        self.assertEqual((previous / "report.json").read_text(), '"first"')
        self.assertEqual((latest / "user-notes.txt").read_text(), "unique work")
        self.assertFalse((self.output / "form.png").exists())
        (latest / "report.json").write_text('"second"', encoding="utf-8")
        visual.begin_run(self.output)
        self.assertEqual((previous / "report.json").read_text(), '"second"')


if __name__ == "__main__":
    unittest.main()

"""Conformance of the shipped projections and the independent pixel oracle."""
from __future__ import annotations

import json
import struct
from pathlib import Path
import sys
import unittest
import xml.etree.ElementTree as ET

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import control_tokens as tokens
from browser_tokens import BrowserRuntimeError, contrast, gap_matches


class ControlTokenTests(unittest.TestCase):
    def test_checked_in_projections_match_the_catalog(self):
        for path, expected in tokens.projections().items():
            with self.subTest(path=path.relative_to(tokens.ROOT)):
                self.assertEqual(path.read_text(encoding="utf-8"), expected)

    def test_equivalent_states_use_the_same_roles(self):
        for mapping, fill, ink in (
            (tokens.NATIVE, "button_disabled", "button_ink_disabled"),
            (tokens.FORM, "disabled", "disabled_text"),
            (tokens.CSS, "disabled", "on-disabled"),
        ):
            self.assertEqual((mapping[fill], mapping[ink]), ("disabled", "on-disabled"))
        self.assertEqual(tokens.FORM["focus"], tokens.CSS["focus"])
        colors, spaces = tokens.catalog()
        self.assertEqual(colors["button-focus"][2], colors["focus"][2])
        self.assertEqual(colors["gallery-focus"][2], colors["focus"][2])
        self.assertEqual(colors["button"][2], colors["action"][2])
        self.assertEqual((spaces["control-gap"], spaces["compact-gap"]), (8, 6))
        self.assertEqual((spaces["focus-width"], spaces["focus-gap"]), (2, 2))
        self.assertEqual((spaces["browser-focus-width"], spaces["hit-target"]), (3, 44))

    def test_standalone_form_markup_matches_the_light_control_defaults(self):
        # CLINICAL_SCREEN_XML is also a public, independently parseable asset.
        source = tokens.ROOT / "crates/metis-frontend/src/presentation/template.rs"
        markup = source.read_text(encoding="utf-8").split('r#"', 1)[1].split('"#;', 1)[0]
        screen = ET.fromstring(markup)
        colors, spaces = tokens.catalog()
        start, end = (colors[name][0] for name in ("gradient-start", "gradient-end"))
        ink = colors["on-action"][0]
        buttons = screen.findall(".//button")
        self.assertTrue(buttons)
        for button in buttons:
            with self.subTest(control=button.get("id")):
                style = button.attrib["style"]
                self.assertIn(f"linear-gradient({start}, {end})", style)
                self.assertIn(f"min-height: {spaces['hit-target']}px", style)
                self.assertIn(f"color: {ink}", button.find("text").attrib["style"])
        for name in ("application-navigation", "application-toolbar"):
            element = screen.find(f".//*[@id='{name}']")
            self.assertIn(f"gap: {spaces['control-gap']}px", element.attrib["style"])

    def test_invalid_columns_references_and_lengths_are_rejected(self):
        for group, key, value in (
            ("colors", "surface", ["#ffffff"]),
            ("colors", "surface", ["surface"] * 3),
            ("colors", "surface", ["#fff"] * 3),
            ("spacing", "control-gap", True),
            ("spacing", "compact-gap", 0),
            ("spacing", "compact-gap", 65),
        ):
            with self.subTest(key=key, value=value):
                data = json.loads(tokens.SOURCE.read_text(encoding="utf-8"))
                data[group][key] = value
                with self.assertRaises((ValueError, KeyError)):
                    tokens.resolve(data)

    def test_spacing_accepts_coordinate_rounding_but_rejects_layout_changes(self):
        def rounded(x):
            return struct.unpack("f", struct.pack("f", x))[0]

        # Firefox at the Linux button width. Moving the centered toolbar
        # across binades reverses the sign of the subtraction error.
        width = 120 + 49 / 60
        self.assertEqual(rounded(545 + width + 8) - 545 - rounded(width), 8 - 2**-16)
        for left in (65, 225, 545):
            with self.subTest(left=left):
                start = left + width + 8
                self.assertTrue(gap_matches(8, left, rounded(width), rounded(start)))
                for change in (-1 / 60, 1 / 60):
                    self.assertFalse(gap_matches(8, left, rounded(width), rounded(start + change)))

    def test_contrast_uses_actual_opaque_bytes_without_rounding(self):
        white = [255] * 4
        self.assertEqual(contrast(white, [0, 0, 0, 255], 1), 21)
        # Adjacent neutral values straddle the 4.5:1 text threshold.
        self.assertGreater(contrast([118, 118, 118, 255], white, 4.5), 4.5)
        for invalid in ([119, 119, 119, 255], [0, 0, 0, 254], white):
            with self.assertRaises(BrowserRuntimeError):
                contrast(invalid, white, 4.5)

"""Release preflight tests. No GitHub token, network or platform build required."""
from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "packaging"))
from notices import permitted
from release_notes import extract


class ReleaseChecks(unittest.TestCase):
    def test_selects_only_the_requested_version(self):
        text = """# Changelog
## Unreleased
- Not ready for release.
## v0.1.20
- Another version with the same prefix.
## v0.1.2
### Fixed
- Open the actual model directory on Windows.
## v0.1.1
- Never copy this unrelated change.
"""
        self.assertEqual(extract(text, "0.1.2"),
                         "### Fixed\n- Open the actual model directory on Windows.\n")

    def test_fail_closed(self):
        section = "## v0.1.2\n"
        for text in ("", "## v0.1.20\n- A different version entirely.",
                     section, section + "### Added\n", section + "- TODO write a note",
                     section + "<!--\n- Invisible notes in this section\n-->",
                     (section + "- A useful change was made.\n") * 2):
            with self.subTest(text=text), self.assertRaises(ValueError):
                extract(text, "0.1.2")

    def test_licence_changes_require_review(self):
        self.assertTrue(permitted("egui", "MIT OR Apache-2.0"))
        self.assertTrue(permitted("mupdf", "AGPL-3.0"))
        for expr in (None, "", "LicenseRef-Unknown", "MIT OR Proprietary", "AGPL-3.0"):
            self.assertFalse(permitted("unknown", expr))
        self.assertFalse(permitted("mupdf", "MIT"))

    def test_default_fonts_and_corresponding_source_notices(self):
        index = (ROOT / "THIRD_PARTY_NOTICES.md").read_text(encoding="utf-8")
        bundle = (ROOT / "THIRD_PARTY_LICENSES.txt").read_text(encoding="utf-8")
        for label in ("epaint_default_fonts", "mupdf-sys", "mupdf"):
            self.assertIn(f"[{label}]", index)
        for label in ("UBUNTU FONT LICENCE", "John Slegers", "SIL OPEN FONT LICENSE",
                      "GNU AFFERO GENERAL PUBLIC LICENSE", "Bitstream"):
            self.assertIn(label, bundle, label)


if __name__ == "__main__":
    unittest.main()

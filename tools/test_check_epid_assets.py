"""Epid Q7: cropped original face icons stay out of the public client."""
import json
import tempfile
import unittest
from pathlib import Path

from tools.check_epid_assets import audit


REPO = Path(__file__).resolve().parents[1]


def _tree(root: Path, manifest: dict, src_text: str = "") -> None:
    public = root / "client" / "public"
    (public / "art" / "placeholder").mkdir(parents=True)
    (public / "art" / "placeholder" / "icon_0.png").write_bytes(b"placeholder")
    (public / "apostles" / "portraits").mkdir(parents=True)
    (public / "apostles" / "poses").mkdir(parents=True)
    src = root / "client" / "src"
    src.mkdir(parents=True)
    (src / "apostle-portraits.json").write_text(
        json.dumps(manifest, ensure_ascii=False), encoding="utf-8"
    )
    (src / "ui.ts").write_text(src_text, encoding="utf-8")
    for slug in manifest.values():
        (public / "apostles" / "portraits" / f"{slug}.webp").write_bytes(b"fan")
        (public / "apostles" / "poses" / f"{slug}.webp").write_bytes(b"fan")


class EpidAssetTests(unittest.TestCase):
    def test_placeholder_and_fan_webp_pass(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            _tree(root, {"란": "ran"})
            self.assertEqual(audit(root), [])

    def test_ripped_icon_under_public_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            _tree(root, {"란": "ran"})
            banned = root / "client" / "public" / "apostles" / "epid-eldain-icon-sample.png"
            banned.write_bytes(b"ripped")
            errors = audit(root)
            self.assertTrue(any("epid-eldain-icon-sample.png" in error for error in errors))

    def test_missing_fan_portrait_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            _tree(root, {"란": "ran"})
            (root / "client" / "public" / "apostles" / "portraits" / "ran.webp").unlink()
            errors = audit(root)
            self.assertTrue(any("portraits/ran.webp" in error for error in errors))

    def test_source_must_not_load_asset_work_samples(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            _tree(root, {}, 'const sample = "asset-work/eldain-2d-sample/epid-eldain-icon-sample.png";')
            errors = audit(root)
            self.assertTrue(any("asset-work" in error for error in errors))

    def test_public_font_file_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            _tree(root, {"란": "ran"})
            font = root / "client" / "public" / "fonts" / "Hungeul.otf"
            font.parent.mkdir()
            font.write_bytes(b"font")
            errors = audit(root)
            self.assertTrue(any("Hungeul.otf" in error for error in errors))

    def test_public_flac_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            _tree(root, {"란": "ran"})
            track = root / "client" / "public" / "audio" / "Candyfloss.flac"
            track.parent.mkdir()
            track.write_bytes(b"flac")
            errors = audit(root)
            self.assertTrue(any("Candyfloss.flac" in error for error in errors))

    def test_repo_public_tree_is_clean(self):
        self.assertEqual(audit(REPO), [])


if __name__ == "__main__":
    unittest.main()

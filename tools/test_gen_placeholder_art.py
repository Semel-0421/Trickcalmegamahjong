import json
import tempfile
import unittest
from pathlib import Path

from unittest import mock

from PIL import Image, ImageDraw

from gen_placeholder_art import generate


class ArtTest(unittest.TestCase):
    def test_no_text_labels(self):
        with tempfile.TemporaryDirectory() as tmp, \
                mock.patch.object(ImageDraw.ImageDraw, "text") as text:
            generate(Path(tmp))
            text.assert_not_called()

    def test_generated_sizes_and_alpha(self):
        with tempfile.TemporaryDirectory() as tmp:
            output = Path(tmp)
            generate(output)
            for prefix, size in [("cutin", 352), ("icon", 256)]:
                files = sorted(output.glob(f"{prefix}_*.png"))
                self.assertEqual(len(files), 8)
                for path in files:
                    self.assertLess(path.stat().st_size, 300_000)
                    with Image.open(path) as image:
                        self.assertEqual(image.size, (size, size))
                        self.assertEqual(image.mode, "RGBA")
                        self.assertEqual(image.getchannel("A").getextrema(), (0, 255))

    def test_manifest_clips(self):
        folder = Path(__file__).resolve().parents[1] / "client/public/art/apostles/daya"
        manifest = json.loads((folder / "manifest.json").read_text(encoding="utf-8"))
        self.assertEqual(len(manifest), 13)
        for clip in manifest.values():
            path = folder / clip["file"]
            self.assertLess(path.stat().st_size, 5_000_000)
            with Image.open(path) as image:
                self.assertEqual(image.size, (352, 352))
                self.assertEqual(image.mode, "RGBA")
                self.assertEqual(image.info["loop"], 0 if clip["loop"] else 1)
                elapsed = 0
                for frame in range(image.n_frames):
                    image.seek(frame)
                    image.load()
                    elapsed += image.info["duration"]
                self.assertEqual(elapsed, clip["milliseconds"])


if __name__ == "__main__":
    unittest.main()

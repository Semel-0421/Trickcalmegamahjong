import unittest
import tempfile
from pathlib import Path

from PIL import Image

from build_faces import CELL_SIZE, COLS, FACE_COUNT, OUTPUT_CELL_SIZE


class AtlasTest(unittest.TestCase):
    def test_public_build_requires_hungeul_font(self):
        from unittest.mock import patch
        from build_faces import main
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            with patch('build_faces.CLIENT', root), patch('sys.argv', ['build_faces.py', 'unused.ttf']):
                with self.assertRaises(SystemExit):
                    main()
            self.assertFalse((root / 'public/tiles/atlas.png').exists())

    def test_public_atlas_has_38_cells_and_two_unused_slots(self):
        path = Path(__file__).resolve().parents[2] / "client/public/tiles/atlas.png"
        with Image.open(path) as atlas:
            width, height = OUTPUT_CELL_SIZE
            self.assertEqual((256, 344), OUTPUT_CELL_SIZE)
            self.assertEqual((8 * width, 5 * height), atlas.size)
            occupied = []
            for index in range(40):
                left = index % COLS * width
                top = index // COLS * height
                if atlas.getchannel("A").crop((left, top, left + width, top + height)).getbbox():
                    occupied.append(index)
            self.assertEqual(38, FACE_COUNT)
            self.assertEqual(list(range(38)), occupied)

    def test_one_pin_has_no_red_core(self):
        # 1통 must stay plain gold so it does not read like the red 中 seal.
        path = Path(__file__).resolve().parents[2] / "client/public/tiles/atlas.png"
        with Image.open(path) as atlas:
            width, height = OUTPUT_CELL_SIZE
            index = 9  # 1pin
            left, top = index % COLS * width, index // COLS * height
            cell = atlas.convert("RGB").crop((left, top, left + width, top + height))
            reds = [c for n, c in cell.getcolors(width * height) if c == (0xcd, 0x52, 0x51)]
            self.assertEqual([], reds)

    def test_face_art_is_distinct(self):
        path = Path(__file__).resolve().parents[2] / "client/public/tiles/atlas.png"
        with Image.open(path) as atlas:
            width, height = OUTPUT_CELL_SIZE
            cells = set()
            for index in range(FACE_COUNT):
                left = index % COLS * width
                top = index // COLS * height
                cell = atlas.crop((left, top, left + width, top + height))
                self.assertGreater(len(cell.getcolors(width * height)), 3)
                cells.add(cell.tobytes())
            self.assertEqual(FACE_COUNT, len(cells))


class CornerNumberTest(unittest.TestCase):
    """Plan 12 task 6: suited tiles carry a 1-9 numeral top-left; honors do not."""

    FONT = Path(__import__("os").environ.get("TRICKCAL_PUBLIC_FONT", "MPLUSRounded1c-ExtraBold.ttf"))

    def corner_ink(self, cell):
        from PIL import ImageDraw
        from build_faces import IVORY, INK, paint
        if not self.FONT.is_file():
            self.skipTest("public font not installed")
        face = Image.new("RGB", CELL_SIZE, IVORY)
        paint(ImageDraw.Draw(face), cell, str(self.FONT), str(self.FONT))
        ink = tuple(int(INK[i:i + 2], 16) for i in (1, 3, 5))
        return sum(1 for c in face.crop((4, 6, 34, 38)).getdata() if c == ink)

    def test_suited_have_corner_number(self):
        for cell in (0, 8, 9, 17, 18, 26):
            self.assertGreater(self.corner_ink(cell), 20, cell)

    def test_honors_have_none(self):
        for cell in range(27, 34):
            self.assertEqual(0, self.corner_ink(cell), cell)


class WindGlyphTest(CornerNumberTest):
    """Plan 12 task 7: wind glyphs are taller than wide and sit on light paper."""

    def face(self, cell):
        from PIL import ImageDraw
        from build_faces import IVORY, paint
        if not self.FONT.is_file():
            self.skipTest("public font not installed")
        face = Image.new("RGB", CELL_SIZE, IVORY)
        paint(ImageDraw.Draw(face), cell, str(self.FONT), str(self.FONT))
        return face

    def test_winds_tall_on_light_paper(self):
        for cell in range(27, 31):
            face = self.face(cell)
            dark = face.convert("L").point(lambda v: 255 if v < 110 else 0)
            left, top, right, bottom = dark.getbbox()
            self.assertGreater((bottom - top) / (right - left), 1.05, cell)
            self.assertGreater(sum(face.getpixel((20, 150))) / 3, 215, cell)


class TileReadabilityTest(CornerNumberTest):
    def test_generated_atlas_has_double_resolution(self):
        from build_faces import build
        if not self.FONT.is_file():
            self.skipTest("public font not installed")
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "atlas.png"
            build(path, self.FONT, self.FONT)
            with Image.open(path) as atlas:
                self.assertEqual((2048, 1720), atlas.size)

    def test_eight_sou_remains_as_visible_as_six_when_shrunk(self):
        from PIL import ImageDraw
        from build_faces import IVORY, paint
        if not self.FONT.is_file():
            self.skipTest("public font not installed")
        def green_ink(cell, width):
            face = Image.new("RGB", CELL_SIZE, IVORY)
            paint(ImageDraw.Draw(face), cell, self.FONT, self.FONT)
            small = face.resize((width, round(width * 172 / 128)), Image.Resampling.LANCZOS)
            # Exclude the corner number: this measures the readable suit motif itself.
            pixels = small.crop((0, round(small.height * .24), width, small.height)).get_flattened_data()
            return sum(1 for r, g, b in pixels if g > r * 1.15 and g > b * 1.05 and g < 160)
        for width in (32, 48):
            with self.subTest(width=width):
                self.assertGreaterEqual(green_ink(25, width), green_ink(23, width) * .9)

class AtlasPolishTest(unittest.TestCase):
    def test_suited_art_respects_corner_number_clearance(self):
        from unittest.mock import patch
        from PIL import ImageDraw, ImageChops
        from build_faces import IVORY, paint
        font = CornerNumberTest.FONT
        if not font.is_file():
            self.skipTest('public font not installed')
        for cell in range(27):
            face = Image.new('RGB', CELL_SIZE, IVORY)
            with patch('build_faces.corner_number'):
                paint(ImageDraw.Draw(face), cell, font, font)
            region = face.crop((4, 6, 34, 37))
            self.assertIsNone(ImageChops.difference(region, Image.new('RGB', region.size, IVORY)).getbbox(), cell)

    def test_main_art_stays_vertically_centered(self):
        from unittest.mock import patch
        from PIL import ImageDraw, ImageChops
        from build_faces import IVORY, paint
        font = CornerNumberTest.FONT
        if not font.is_file():
            self.skipTest("public font not installed")
        blank = Image.new("RGB", CELL_SIZE, IVORY)
        for cell in range(27):
            face = blank.copy()
            with patch("build_faces.corner_number"):
                paint(ImageDraw.Draw(face), cell, font, font)
            _, top, _, bottom = ImageChops.difference(face, blank).getbbox()
            self.assertLessEqual(abs((top + bottom) / 2 - CELL_SIZE[1] / 2), 9, cell)

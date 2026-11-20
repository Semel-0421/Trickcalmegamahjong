import unittest
from pathlib import Path

from PIL import Image

from build_faces import CELL_SIZE, COLS, FACE_COUNT


class AtlasTest(unittest.TestCase):
    def test_public_atlas_has_38_cells_and_two_unused_slots(self):
        path = Path(__file__).resolve().parents[2] / "client/public/tiles/atlas.png"
        with Image.open(path) as atlas:
            width, height = CELL_SIZE
            self.assertEqual((128, 172), CELL_SIZE)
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
            width, height = CELL_SIZE
            index = 9  # 1pin
            left, top = index % COLS * width, index // COLS * height
            cell = atlas.convert("RGB").crop((left, top, left + width, top + height))
            reds = [c for n, c in cell.getcolors(128 * 172) if c == (0xcd, 0x52, 0x51)]
            self.assertEqual([], reds)

    def test_face_art_is_distinct(self):
        path = Path(__file__).resolve().parents[2] / "client/public/tiles/atlas.png"
        with Image.open(path) as atlas:
            width, height = CELL_SIZE
            cells = set()
            for index in range(FACE_COUNT):
                left = index % COLS * width
                top = index // COLS * height
                cell = atlas.crop((left, top, left + width, top + height))
                self.assertGreater(len(cell.getcolors(128 * 172)), 3)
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

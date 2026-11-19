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

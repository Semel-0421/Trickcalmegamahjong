"""Render the public atlas and, if installed, the local Hungeul atlas (Pillow)."""

import argparse
from functools import cache
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

CELL_SIZE = (128, 172)
OUTPUT_SCALE = 2
RENDER_SCALE = 4
OUTPUT_CELL_SIZE = tuple(side * OUTPUT_SCALE for side in CELL_SIZE)
COLS = 8
FACE_COUNT = 38
CLIENT = Path(__file__).resolve().parents[2] / "client"
IVORY = "#fff5df"
INK = "#283932"
RED = "#ae303a"
# 中 and 發 (發 is missing from M PLUS Rounded 1c). NanumBarunGothic is SIL OFL 1.1.
DRAGON_FONT = Path("C:/Windows/Fonts/NanumBarunGothicBold.otf")

# Coordinates follow familiar riichi layouts, based on the FluffyStuff reference.
PIN = (
    [(0, 0)], [(0, -1), (0, 1)], [(-1, -1), (0, 0), (1, 1)],
    [(x, y) for y in (-1, 1) for x in (-1, 1)],
    [(x, y) for y in (-1, 1) for x in (-1, 1)] + [(0, 0)],
    [(x, y) for y in (-1, 0, 1) for x in (-1, 1)],
    [(-1, -2), (0, -1.5), (1, -1)] + [(x, y) for y in (0.25, 1.4) for x in (-1, 1)],
    [(x, y) for y in (-1.5, -0.5, 0.5, 1.5) for x in (-1, 1)],
    [(x, y) for y in (-1, 0, 1) for x in (-1, 0, 1)],
)
SOU = (
    [], [(0, -1), (0, 1)], [(0, -1), (-1, 1), (1, 1)],
    PIN[3], PIN[4],
    [(x, y) for y in (-1, 1) for x in (-1, 0, 1)],
    [(0, -1.5)] + [(x, y) for y in (-0.3, 0.9) for x in (-1, 0, 1)],
    [],  # 8 uses the dedicated mirrored chevrons in eight_sou().
    PIN[8],
)


@cache
def font(path, size):
    return ImageFont.truetype(path, size)


class ScaledDraw:
    """Keep the design coordinates while rasterizing shapes and fonts at native high resolution."""

    def __init__(self, image, scale):
        self._image = image
        self.scale = scale
        self.draw = ImageDraw.Draw(image)

    def coordinates(self, values):
        return tuple(self.coordinates(v) if isinstance(v, (tuple, list)) else v * self.scale
                     for v in values)

    def __getattr__(self, name):
        operation = getattr(self.draw, name)

        def scaled(xy, *args, **kwargs):
            for key in ("width", "radius", "stroke_width"):
                if key in kwargs:
                    kwargs[key] = round(kwargs[key] * self.scale)
            if "font" in kwargs:
                face = kwargs["font"]
                kwargs["font"] = font(face.path, round(face.size * self.scale))
            return operation(self.coordinates(xy), *args, **kwargs)

        return scaled

    def arc(self, xy, start, end, fill=None, width=1):
        self.draw.arc(self.coordinates(xy), start, end, fill, round(width * self.scale))


def glyph(draw, text, center, size, path, color, stroke=0):
    face = font(path, size)
    left, top, right, bottom = face.getbbox(text)
    x, y = center
    draw.text((x - (left + right) / 2, y - (top + bottom) / 2),
              text, font=face, fill=color, stroke_width=stroke, stroke_fill=color)


TONES = {
    "gold": ("#78481f", "#db9235", "#ffe099"),
    "red": ("#873341", "#cd5251", "#ffba8d"),
    "ink": ("#1a242c", "#2a3844", "#8ea2b0"),
}


def coin(draw, x, y, r, tone="gold", core=False):
    rim, fill, light = TONES[tone]
    draw.ellipse((x-r, y-r+3, x+r, y+r+3), fill=rim)
    draw.ellipse((x-r, y-r, x+r, y+r), fill=fill, outline=rim, width=2)
    draw.ellipse((x-r+4, y-r+4, x+r-4, y+r-4), outline=light, width=2)
    if core:
        cr = r * 0.46
        draw.ellipse((x-cr, y-cr, x+cr, y+cr), fill="#cd5251", outline="#873341", width=2)
        light = "#ffba8d"
    inset = r * 0.45
    draw.polygon([(x, y-inset), (x+inset, y), (x, y+inset), (x-inset, y)], fill=rim)
    draw.line([(x-inset/2, y), (x+inset/2, y)], fill=light, width=2)


def pin_style(number, index):
    """2·4·8 are ink (흑일색). The other pins keep a red pip like the reference set."""
    if number in (2, 4, 8):
        return "ink", False
    if number == 1:
        return "gold", False  # plain gold: must not read like the red 中 seal
    if number == 3:
        return ("red" if index == 1 else "gold"), False
    if number == 5:
        return ("red" if index == 4 else "gold"), False
    if number == 6:
        return ("gold" if index < 2 else "red"), False
    if number == 7:
        return ("red" if index >= 3 else "gold"), False
    if number == 9:
        return ("red" if 3 <= index <= 5 else "gold"), False
    return "gold", False


def sou_has_red(number, index):
    """5 center, 7 top stalk, 9 middle column. 2·3·4·6·8 stay green (녹일색)."""
    if number == 5:
        return index == 4
    if number == 7:
        return index == 0
    if number == 9:
        return index in (1, 4, 7)
    return False


def stalk(draw, x, y, size, red=False, bold=False):
    edge, leaf, light = ("#853647", "#c85451", "#ffa481") if red else (
        "#23533c", "#51884a", "#b2cb6d")
    leaf_width = round(size * .6) if bold else size//2
    outline = 3 if bold else 2
    draw.line([(x-2, y+size), (x, y-size//2)], fill=edge,
              width=7 if bold else max(3, size//4))
    draw.polygon([(x, y+3), (x-leaf_width, y-2), (x-leaf_width, y-size//2),
                  (x-2, y-size//3)], fill=leaf, outline=edge, width=outline)
    draw.polygon([(x, y+1), (x+leaf_width, y-size//3), (x+size//3, y-size),
                  (x-2, y-size*2//3)], fill=light, outline=edge, width=outline)


def eight_sou(draw):
    """World-tree sprouts follow the conventional upright-outer, diagonal-inner arrangement."""
    for root_y, tip_y in ((82, 38), (104, 148)):
        for root_x, tip_x in ((22, 22), (22, 64), (106, 64), (106, 106)):
            sprout_segment(draw, (root_x, root_y), (tip_x, tip_y))


def sprout_segment(draw, root, tip):
    """The same thick stem and two-tone paired leaves as seven-sou, along a tile segment."""
    dx, dy = tip[0] - root[0], tip[1] - root[1]
    length = (dx * dx + dy * dy) ** .5
    # Orient paired leaves relative to each stalk, including mirrored lower stalks.
    nx, ny = dy / length, -dx / length

    def point(t, side=0):
        return (root[0] + dx * t + nx * side, root[1] + dy * t + ny * side)

    edge = "#23533c"
    draw.line((point(.04), point(.82)), fill=edge, width=7)
    draw.polygon((point(.46), point(.56, -10), point(.82, -10), point(.72, -2)),
                 fill="#51884a", outline=edge, width=3)
    draw.polygon((point(.5), point(.67, 10), point(.96, 7), point(.86, -2)),
                 fill="#b2cb6d", outline=edge, width=3)


# Wind glyphs (plan 12 task 7): stretched taller like the reference, on lighter paper.
WIND_STRETCH = 1.25
WIND_LIGHTEN = 0.45


def lighten(color, amount):
    """Blend a #rrggbb color toward white."""
    rgb = [int(color[i:i + 2], 16) for i in (1, 3, 5)]
    return "#" + "".join(f"{round(c + (255 - c) * amount):02x}" for c in rgb)


def tall_glyph(draw, text, center, size, path, color, stretch):
    """Draw a glyph scaled vertically by `stretch`, centered at `center`."""
    scale = getattr(draw, "scale", 1)
    face = font(path, size * scale)
    left, top, right, bottom = face.getbbox(text)
    w, h = right - left + 4, bottom - top + 4
    layer = Image.new("L", (w, h), 0)
    ImageDraw.Draw(layer).text((2 - left, 2 - top), text, font=face, fill=255)
    tall = layer.resize((w, round(h * stretch)), Image.LANCZOS)
    x, y = (coordinate * scale for coordinate in center)
    box = (round(x - w / 2), round(y - tall.height / 2))
    draw._image.paste(Image.new("RGB", tall.size, color), box, tall)


def wind(draw, index, public_font):
    paper, motif, ink = (
        ("#dcedd0", "#94bf9f", "#284b3d"),
        ("#f9dbc6", "#e9a176", "#753a2e"),
        ("#d3eafb", "#8abfdb", "#224e69"),
        ("#eddfbb", "#cbb47f", "#5d472e"),
    )[index]
    paper, motif = lighten(paper, WIND_LIGHTEN), lighten(motif, WIND_LIGHTEN)
    draw.rounded_rectangle((9, 16, 118, 155), radius=27, fill=paper)
    if index == 0:
        for y in (49, 91, 125):
            draw.arc((18, y-16, 106, y+12), 0, 175, motif, 5)
            draw.arc((68, y-21, 106, y+10), 168, 380, motif, 5)
    elif index == 1:
        draw.polygon([(14, 139), (18, 100), (34, 73), (38, 101), (58, 48),
                      (73, 24), (74, 68), (90, 100), (101, 77), (113, 123),
                      (105, 145), (26, 145)], fill=motif)
    elif index == 2:
        for y in (58, 92, 124):
            draw.arc((13, y, 79, y+34), 178, 350, motif, 6)
            draw.arc((65, y-21, 114, y+17), 6, 173, motif, 6)
    else:
        draw.polygon([(12, 134), (36, 86), (53, 106), (78, 57),
                      (109, 101), (117, 136), (104, 146), (25, 146)], fill=motif)
        draw.line([(16, 135), (50, 118), (78, 126), (110, 110)], fill=paper, width=4)
    tall_glyph(draw, "東南西北"[index], (64, 86), 82, public_font, ink, WIND_STRETCH)


def dragon(draw, kind):
    if kind == 31:
        # 白 reads as the classic blank tile: a blue double frame (public test: the sugar cube
        # alone was not recognised). A small sugar cube stays inside as the Trickcal touch.
        frame = "#3f78b5"
        draw.rounded_rectangle((16, 22, 111, 149), radius=10, outline=frame, width=6)
        draw.rounded_rectangle((27, 33, 100, 138), radius=6, outline=frame, width=2)
        edge = "#7697a5"
        draw.polygon([(46, 74), (64, 64), (82, 74), (64, 84)], "#ffffff", edge, width=2)
        draw.polygon([(46, 74), (64, 84), (64, 104), (46, 94)], "#ebf7fa", edge, width=2)
        draw.polygon([(64, 84), (82, 74), (82, 94), (64, 104)], "#bcdce5", edge, width=2)
    elif kind == 32:
        # Large green 發 is the hero; a small world-tree sprout crowns it.
        glyph(draw, "發", (64, 100), 84, DRAGON_FONT, "#2f7a45")
        draw.line([(64, 52), (64, 34)], fill="#245c3d", width=5)
        draw.polygon([(63, 40), (48, 36), (40, 27), (44, 20), (56, 25)],
                     "#7ab65e", "#245c3d", width=2)
        draw.polygon([(65, 37), (74, 22), (89, 15), (92, 24), (80, 35)],
                     "#56914d", "#245c3d", width=2)
    else:
        # Square red cult seal with a white 中: no round outline (1통 is round).
        draw.rounded_rectangle((22, 46, 106, 130), radius=9, fill="#7d2932")
        draw.rounded_rectangle((20, 42, 104, 126), radius=9, fill=RED,
                               outline="#ec876b", width=3)
        draw.rectangle((29, 51, 95, 117), outline="#f9b68c", width=2)
        glyph(draw, "中", (62, 84), 58, DRAGON_FONT, "#fff1e2")


def parrot_one_sou(draw):
    """1삭: a Sparrot-motif parrot on a perch between two elif stalks (05_결정기록)."""
    edge = "#23533c"
    for x, red in ((28, False), (100, True)):
        e, f = ("#853647", "#c85451") if red else (edge, "#51884a")
        draw.rounded_rectangle((x-5, 40, x+5, 152), radius=4, fill=f, outline=e, width=2)
        for y in (58, 84, 110, 136):
            draw.line([(x-5, y), (x+5, y)], fill=e, width=2)
        draw.polygon([(x, 45), (x-8, 39), (x-3, 42)] if x < 64 else [(x, 45), (x+8, 39), (x+3, 42)],
                     fill="#b2cb6d", outline=e, width=1)
    draw.rounded_rectangle((22, 126, 106, 134), radius=4, fill="#51884a", outline=edge, width=2)
    # tail feathers
    draw.polygon([(57, 114), (47, 156), (56, 154), (62, 118)], "#2f6fb4", "#1d3f66", width=2)
    draw.polygon([(62, 116), (60, 160), (68, 158), (67, 117)], "#e98a35", "#8a4a1c", width=2)
    draw.polygon([(66, 114), (72, 155), (80, 152), (70, 113)], "#cd5251", "#873341", width=2)
    # body, wing, belly
    draw.ellipse((43, 63, 87, 125), fill="#cd3f5d", outline="#873341", width=2)
    draw.ellipse((61, 80, 91, 121), fill="#e98a35", outline="#8a4a1c", width=2)
    draw.ellipse((66, 89, 92, 121), fill="#2f6fb4", outline="#1d3f66", width=2)
    draw.ellipse((55, 71, 85, 107), fill="#cd3f5d")
    draw.ellipse((49, 85, 69, 119), fill="#ffd8c4")
    # head, cheek, happy eye, beak
    draw.ellipse((41, 39, 85, 81), fill="#cd3f5d", outline="#873341", width=2)
    draw.ellipse((47, 60, 58, 67), fill="#ffaab4")
    draw.arc((53, 50, 63, 60), 200, 340, fill="#3a2a2a", width=2)
    draw.polygon([(42, 56), (31, 62), (42, 68)], "#f7bf45", "#8a5a1c", width=1)
    # white pirate tricorne with a red band
    draw.polygon([(36, 46), (90, 46), (82, 29), (46, 29)], "#fbfaf2", "#8f97a0", width=2)
    draw.polygon([(32, 49), (94, 49), (88, 43), (38, 43)], "#fbfaf2", "#8f97a0", width=2)
    draw.rectangle((46, 39, 80, 42), fill=RED)
    # feet on the perch
    draw.rectangle((55, 122, 59, 128), fill="#f7bf45")
    draw.rectangle((69, 122, 73, 128), fill="#f7bf45")


# Corner numeral on suited tiles (plan 12 task 6): readable at the small 2D tile size.
CORNER_CENTER = (19, 22)
CORNER_SIZE = 30


def corner_number(draw, number, public_font, color):
    """Small Arabic 1-9 in the top-left corner, with an ivory halo so it reads over the art."""
    face = font(public_font, CORNER_SIZE)
    text = str(number)
    left, top, right, bottom = face.getbbox(text)
    x, y = CORNER_CENTER
    draw.text((x - (left + right) / 2, y - (top + bottom) / 2), text, font=face, fill=color,
              stroke_width=3, stroke_fill=IVORY)


def paint(draw, cell, public_font, man_font):
    red = 34 <= cell <= 36
    kind = (4, 13, 22)[cell-34] if red else cell
    number = kind % 9 + 1
    if kind < 9:
        if man_font == public_font:
            glyph(draw, "一二三四五六七八九"[number-1], (64, 54), 64 if number in (1, 2, 3, 4, 5, 6, 9) else 87, man_font, RED if red else INK)
            glyph(draw, "萬", (64, 121), 63, public_font, RED)
        else:
            glyph(draw, str(number), (64, 54), 87, man_font, RED if red else INK, stroke=1)
            glyph(draw, "만", (64, 121), 63, man_font, RED, stroke=1)
    elif kind < 18:
        radius = (43, 24, 18, 20, 18, 17, 14, 13, 14)[number-1]
        for index, (x, y) in enumerate(PIN[number-1]):
            tone, core = ("red", False) if red else pin_style(number, index)
            cx = 64 + 34*x
            pitch = 22 if number in (3, 4, 5) else 32 if number == 8 else 33 if number in (7, 9) else 42
            cy = 85 + pitch*y
            if number in (6, 8) and y == PIN[number-1][0][1]:
                cx = 69 + 17*x
            if number == 7 and index < 3:
                # The upper diagonal starts beside the corner index.
                cx, cy = 50 + index*26, 21 + index*15
            coin(draw, cx, cy, radius, tone, core)
    elif kind < 27:
        if number == 1:
            # Keep the parrot centered and pull the tall perch tips inside the index margin.
            parrot_one_sou(draw)
        elif number == 7:
            # One red sprout crowns two green rows; retain the world-tree leaf silhouette.
            stalk(draw, 64, 35, 22, red=True, bold=True)
            for y in (83, 133):
                for x in (31, 64, 97):
                    stalk(draw, x, y, 22, bold=True)
        elif number == 8:
            eight_sou(draw)
        else:
            for index, (x, y) in enumerate(SOU[number-1]):
                cx = 64 + 33*x
                pitch = 26 if number in (4, 5, 6) else 34 if number == 9 else 47
                if number == 9 and y == -1:
                    cx = 73 + 26*x
                stalk(draw, cx, 85 + pitch*y, 21, red or sou_has_red(number, index), bold=True)
    if kind < 27:
        corner_number(draw, number, public_font, RED if red else INK)
    if 27 <= kind < 31:
        wind(draw, kind-27, public_font)
    elif 31 <= kind < 34:
        dragon(draw, kind)
    elif kind >= 34:
        draw.rectangle((0, 0, 127, 171), fill="#1a6b4c")
        draw.rounded_rectangle((12, 14, 115, 157), radius=15, outline="#a9be77", width=2)
        stalk(draw, 64, 91, 42)
    if red:
        draw.rounded_rectangle((5, 5, 122, 166), radius=12, outline=RED, width=4)


def build(path, public_font, man_font):
    width, height = OUTPUT_CELL_SIZE
    atlas = Image.new("RGBA", (COLS * width, 5 * height))
    for index in range(FACE_COUNT):
        face = Image.new("RGB", tuple(side * RENDER_SCALE for side in CELL_SIZE), IVORY)
        paint(ScaledDraw(face, RENDER_SCALE), index, public_font, man_font)
        face = face.resize(OUTPUT_CELL_SIZE, Image.Resampling.LANCZOS)
        atlas.paste(face, (index % COLS * width, index // COLS * height))
    path.parent.mkdir(parents=True, exist_ok=True)
    atlas.save(path, optimize=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("public_font", type=Path, help="M PLUS Rounded 1c ExtraBold TTF")
    args = parser.parse_args()
    public_font = args.public_font
    private_font = CLIENT / "assets-private/fonts/Hungeul_OTF/Hungeul.otf"
    build(CLIENT / "public/tiles/atlas.png", public_font, public_font)
    if private_font.is_file():
        build(CLIENT / "assets-private/tiles/atlas.png", public_font, private_font)


if __name__ == "__main__":
    main()

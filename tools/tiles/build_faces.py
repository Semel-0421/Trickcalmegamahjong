"""Render the public atlas and, if installed, the local Hungeul atlas (Pillow)."""

import argparse
from functools import cache
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

CELL_SIZE = (128, 172)
COLS = 8
FACE_COUNT = 38
CLIENT = Path(__file__).resolve().parents[2] / "client"
IVORY = "#fff5df"
INK = "#283932"
RED = "#ae303a"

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
    [(x, y) for y in (-1.05, 1.05) for x in (-1, -0.33, 0.33, 1)],
    PIN[8],
)


@cache
def font(path, size):
    return ImageFont.truetype(path, size)


def glyph(draw, text, center, size, path, color):
    face = font(path, size)
    left, top, right, bottom = face.getbbox(text)
    x, y = center
    draw.text((x - (left + right) / 2, y - (top + bottom) / 2),
              text, font=face, fill=color)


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
        return "gold", True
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


def stalk(draw, x, y, size, red=False):
    edge, leaf, light = ("#853647", "#c85451", "#ffa481") if red else (
        "#23533c", "#51884a", "#b2cb6d")
    draw.line([(x-2, y+size), (x, y-size//2)], fill=edge, width=max(3, size//4))
    draw.polygon([(x, y+3), (x-size//2, y-2), (x-size//2, y-size//2),
                  (x-2, y-size//3)], fill=leaf, outline=edge, width=2)
    draw.polygon([(x, y+1), (x+size//2, y-size//3), (x+size//3, y-size),
                  (x-2, y-size*2//3)], fill=light, outline=edge, width=2)


def wind(draw, index, public_font):
    paper, motif, ink = (
        ("#dcedd0", "#94bf9f", "#284b3d"),
        ("#f9dbc6", "#e9a176", "#753a2e"),
        ("#d3eafb", "#8abfdb", "#224e69"),
        ("#eddfbb", "#cbb47f", "#5d472e"),
    )[index]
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
    glyph(draw, "東南西北"[index], (64, 85), 82, public_font, ink)


def dragon(draw, kind):
    if kind == 31:
        edge = "#7697a5"
        draw.polygon([(19, 61), (64, 38), (109, 61), (64, 86)], "#ffffff", edge, width=3)
        draw.polygon([(19, 61), (64, 86), (64, 133), (19, 108)], "#ebf7fa", edge, width=3)
        draw.polygon([(64, 86), (109, 61), (109, 108), (64, 133)], "#bcdce5", edge, width=3)
        for x, y in ((30, 78), (42, 88), (53, 102), (34, 102), (79, 99), (97, 80)):
            draw.ellipse((x-2, y-2, x+2, y+2), fill=edge)
    elif kind == 32:
        draw.ellipse((16, 35, 112, 132), fill="#dfedbe")
        draw.arc((25, 105, 103, 146), 178, 359, "#8a6041", 5)
        draw.line([(64, 129), (61, 103), (68, 73)], fill="#245c3d", width=6)
        draw.polygon([(66, 88), (70, 61), (86, 47), (105, 43), (98, 68), (86, 82)],
                     "#7ab65e", "#245c3d", width=3)
        draw.polygon([(62, 103), (39, 96), (26, 82), (22, 65), (44, 69), (59, 79)],
                     "#56914d", "#245c3d", width=3)
    else:
        draw.regular_polygon((64, 87, 49), 10, rotation=18, fill="#7d2932")
        draw.ellipse((21, 42, 107, 128), fill=RED, outline="#ec876b", width=3)
        draw.ellipse((30, 51, 98, 119), outline="#f9b68c", width=2)
        draw.polygon([(64, 57), (70, 77), (86, 85), (70, 92), (64, 113),
                      (58, 92), (42, 85), (58, 77)], fill="#ffdb9c")
        draw.ellipse((59, 80, 69, 90), fill="#7d2932")


def paint(draw, cell, public_font, man_font):
    red = 34 <= cell <= 36
    kind = (4, 13, 22)[cell-34] if red else cell
    number = kind % 9 + 1
    if kind < 9:
        if man_font == public_font:
            glyph(draw, "一二三四五六七八九"[number-1], (64, 54), 87, man_font, RED if red else INK)
            glyph(draw, "萬", (64, 121), 63, public_font, RED)
        else:
            glyph(draw, str(number), (64, 54), 87, man_font, RED if red else INK)
            glyph(draw, "만", (64, 121), 63, man_font, RED)
    elif kind < 18:
        radius = (43, 24, 18, 20, 18, 19, 15, 15, 14)[number-1]
        for index, (x, y) in enumerate(PIN[number-1]):
            tone, core = ("red", False) if red else pin_style(number, index)
            coin(draw, 64 + 34*x, 85 + (33 if number in (7, 8, 9) else 42)*y, radius, tone, core)
    elif kind < 27:
        if number == 1:
            stalk(draw, 45, 89, 32)
            stalk(draw, 81, 87, 30)
            stalk(draw, 62, 73, 36, red=True)
            draw.rounded_rectangle((43, 105, 81, 119), radius=5, fill=RED, outline="#7d2932", width=3)
        else:
            for index, (x, y) in enumerate(SOU[number-1]):
                stalk(draw, 64 + (44 if number == 8 else 33)*x, 85 + 47*y,
                      14 if number == 8 else 21, red or sou_has_red(number, index))
    elif kind < 31:
        wind(draw, kind-27, public_font)
    elif kind < 34:
        dragon(draw, kind)
    else:
        draw.rectangle((0, 0, 127, 171), fill="#1a6b4c")
        draw.rounded_rectangle((12, 14, 115, 157), radius=15, outline="#a9be77", width=2)
        stalk(draw, 64, 91, 42)
    if red:
        draw.rounded_rectangle((5, 5, 122, 166), radius=12, outline=RED, width=4)


def build(path, public_font, man_font):
    width, height = CELL_SIZE
    atlas = Image.new("RGBA", (COLS * width, 5 * height))
    for index in range(FACE_COUNT):
        face = Image.new("RGB", CELL_SIZE, IVORY)
        paint(ImageDraw.Draw(face), index, public_font, man_font)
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

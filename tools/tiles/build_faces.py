"""Render public Hungeul tile rasters without distributing the local font (Pillow)."""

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
IVORY = "#fff7e4"
INK = "#1b2823"
RED = "#c42632"


def _resolve_dragon_font() -> Path:
    for candidate in (
        Path("C:/Windows/Fonts/NanumBarunGothicBold.otf"),
        Path("/mnt/c/Windows/Fonts/NanumBarunGothicBold.otf"),
    ):
        if candidate.is_file():
            return candidate
    return Path("C:/Windows/Fonts/NanumBarunGothicBold.otf")


# 中 and 發 (發 is missing from M PLUS Rounded 1c). NanumBarunGothic is SIL OFL 1.1.
DRAGON_FONT = _resolve_dragon_font()

# Logical centers for 1-9 pin (suited coins). Kept clear of the top-left corner numeral box.
PIN = (
    [(66, 87)],
    [(66, 54), (66, 118)],
    [(46, 56), (67, 87), (88, 118)],
    [(x, y) for y in (62, 120) for x in (46, 88)],
    [(x, y) for y in (55, 119) for x in (43, 91)] + [(67, 87)],
    [(x, y) for y in (49, 95, 126) for x in (47, 87)],
    [(46, 52), (68, 64), (90, 76)] + [(x, y) for y in (104, 132) for x in (50, 86)],
    [(x, y) for y in (48, 74, 100, 126) for x in (50, 86)],
    [(x, y) for y in (53, 87, 121) for x in (42, 68, 94)],
)
PIN_RADIUS = (42, 26, 18, 21, 17, 16, 13, 13, 13)

# Logical centers for 2-9 sou (bamboo-style world-tree stalks).
SOU = (
    [],
    [(66, 55), (66, 119)],
    [(68, 55), (44, 119), (92, 119)],
    [(x, y) for y in (56, 118) for x in (48, 86)],
    [(x, y) for y in (56, 118) for x in (43, 91)] + [(67, 87)],
    [(x, y) for y in (57, 117) for x in (44, 68, 94)],
    [],
    [],  # Seven and eight have dedicated arrangements.
    [(x, y) for y in (54, 87, 120) for x in (44, 68, 92)],
)


@cache
def font(path, size):
    return ImageFont.truetype(str(path), size)


class ScaledDraw:
    """Keep the design coordinates while rasterizing shapes and fonts at native high resolution."""

    def __init__(self, image, scale):
        self._image = image
        self.scale = scale
        self.draw = ImageDraw.Draw(image)

    def coordinates(self, values):
        return tuple(
            self.coordinates(v) if isinstance(v, (tuple, list)) else v * self.scale
            for v in values
        )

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


def glyph(draw, text, center, size, path, color, stroke=0, stroke_fill=None):
    face = font(path, size)
    sw = round(stroke)
    left, top, right, bottom = face.getbbox(text)
    x, y = center
    draw.text(
        (x - (left + right) / 2, y - (top + bottom) / 2),
        text,
        font=face,
        fill=color,
        stroke_width=sw,
        stroke_fill=stroke_fill or color,
    )


# High-contrast coin palettes against warm ivory (#fff7e4):
# - gold: deep espresso rim + rich amber-gold body + bright inner ring
# - ink: near-black slate rim + charcoal body + crisp steel ring (흑일색 2·4·8통)
# - highlight: pale gold in the reference's red coin positions
TONES = {
    "gold": ("#4a2808", "#e5961c", "#fff1ad"),
    "ink": ("#0e161d", "#22313d", "#a6bece"),
    "highlight": ("#704005", "#ffd66a", "#fff7cd"),
    "red": ("#681420", "#d62f3b", "#ffc6b2"),
}


def coin(draw, x, y, r, tone="gold"):
    rim, fill, light = TONES[tone]
    # Crisp drop shadow / dark rim so gold coins pop cleanly off the ivory tile face
    draw.ellipse((x - r, y - r + 2, x + r, y + r + 2), fill=rim)
    draw.ellipse((x - r, y - r, x + r, y + r), fill=fill, outline=rim, width=3)
    ring_inset = max(3, round(r * 0.22))
    draw.ellipse(
        (x - r + ring_inset, y - r + ring_inset, x + r - ring_inset, y + r - ring_inset),
        outline=light,
        width=2,
    )
    hole = max(4, round(r * 0.36))
    draw.polygon(
        [(x, y - hole), (x + hole, y), (x, y + hole), (x - hole, y)],
        fill=rim,
        outline=light,
        width=1,
    )


# Indices follow the reference artwork, in the same order as PIN.
PIN_HIGHLIGHTS = {1: (0,), 3: (1,), 5: (4,), 6: (2, 3, 4, 5), 7: (3, 4, 5, 6), 9: (3, 4, 5)}


def pin_tone(number, index):
    if number in (2, 4, 8):
        return "ink"
    return "highlight" if index in PIN_HIGHLIGHTS.get(number, ()) else "gold"


def sou_has_red(number, index):
    """5 center, 7 top stalk, 9 middle column. 2·3·4·6·8 stay green (녹일색)."""
    if number == 5:
        return index == 4
    if number == 7:
        return index == 0
    if number == 9:
        return index in (1, 4, 7)
    return False


def stalk(draw, x, y, half_h, red=False, width=12):
    """Thick bamboo-like world-tree stalk with crisp joints and a neat twin-leaf crown."""
    edge, body, hi, leaf_light = (
        ("#681420", "#cf2f3c", "#ff9e8a", "#ffd0c2")
        if red
        else ("#143825", "#2b7a48", "#6cc267", "#b8e276")
    )
    w2 = width / 2
    top_y = y - half_h + 4
    bot_y = y + half_h

    # Compact V-leaf sprout at the crown (Trickcal world-tree motif without fuzzy grass clutter)
    leaf_w = max(6, round(width * 0.72))
    leaf_h = max(6, round(half_h * 0.42))
    draw.polygon(
        [(x - 1, top_y + 3), (x - leaf_w, top_y - leaf_h + 2), (x - leaf_w + 2, top_y - leaf_h - 3), (x, top_y - 2)],
        fill=hi,
        outline=edge,
        width=2,
    )
    draw.polygon(
        [(x + 1, top_y + 3), (x + leaf_w, top_y - leaf_h + 1), (x + leaf_w - 2, top_y - leaf_h - 4), (x, top_y - 2)],
        fill=leaf_light,
        outline=edge,
        width=2,
    )

    # Bold vertical bamboo-style pillar
    draw.rounded_rectangle(
        (x - w2, top_y, x + w2, bot_y),
        radius=max(3, round(w2 * 0.75)),
        fill=body,
        outline=edge,
        width=2,
    )
    # Inner vertical highlight strip for crisp 3D cylinder readability at 32-48px
    if width >= 10:
        draw.line([(x - w2 * 0.28, top_y + 3), (x - w2 * 0.28, bot_y - 3)], fill=hi, width=2)
    # Center bamboo node joint
    mid_y = (top_y + bot_y) / 2
    draw.line([(x - w2, mid_y), (x + w2, mid_y)], fill=edge, width=2)
    draw.line([(x - w2 + 2, mid_y - 2), (x + w2 - 2, mid_y - 2)], fill=leaf_light, width=1)


def rod_segment(draw, p1, p2, width=11):
    """Bold bamboo-sprout segment between p1 and p2 for 8-sou's classic M/W silhouette."""
    edge, body, hi = "#143825", "#2b7a48", "#8cd46c"
    dx, dy = p2[0] - p1[0], p2[1] - p1[1]
    length = (dx * dx + dy * dy) ** 0.5
    nx, ny = -dy / length, dx / length
    r = width / 2
    poly = [
        (p1[0] + nx * r, p1[1] + ny * r),
        (p2[0] + nx * r, p2[1] + ny * r),
        (p2[0] - nx * r, p2[1] - ny * r),
        (p1[0] - nx * r, p1[1] - ny * r),
    ]
    draw.polygon(poly, fill=body, outline=edge, width=2)
    for px, py in (p1, p2):
        cr = r * 0.88
        draw.ellipse((px - cr, py - cr, px + cr, py + cr), fill=body, outline=edge, width=2)
    mx, my = (p1[0] + p2[0]) / 2, (p1[1] + p2[1]) / 2
    draw.line([(mx - nx * r, my - ny * r), (mx + nx * r, my + ny * r)], fill=edge, width=2)
    draw.line(
        [(p1[0] * 0.7 + p2[0] * 0.3, p1[1] * 0.7 + p2[1] * 0.3),
         (p1[0] * 0.3 + p2[0] * 0.7, p1[1] * 0.3 + p2[1] * 0.7)],
        fill=hi,
        width=2,
    )


def eight_sou(draw):
    """Classic 8-sou M / W geometry with thick high-contrast green rods and tiny crown buds."""
    # Upper M (avoid top-left corner numeral box: start x=44 on top-left)
    for a, b in (
        ((44, 80), (44, 47)),
        ((44, 47), (67, 76)),
        ((94, 47), (67, 76)),
        ((94, 80), (94, 47)),
        # Lower W
        ((44, 97), (44, 131)),
        ((44, 131), (67, 101)),
        ((94, 131), (67, 101)),
        ((94, 97), (94, 131)),
    ):
        rod_segment(draw, a, b, width=11)
    # Small twin sprout buds at the two upper peaks
    for px in (44, 94):
        draw.polygon([(px, 43), (px - 6, 36), (px - 1, 38)], fill="#b8e276", outline="#143825", width=2)
        draw.polygon([(px, 43), (px + 6, 36), (px + 1, 38)], fill="#6cc267", outline="#143825", width=2)


WIND_STRETCH = 1.18


def tall_glyph(draw, text, center, size, path, color, stretch, stroke=1):
    """Draw a crisp vertically stretched glyph centered at `center`."""
    scale = getattr(draw, "scale", 1)
    face = font(path, size * scale)
    sw = round(stroke * scale)
    left, top, right, bottom = face.getbbox(text, stroke_width=sw)
    pad = 6 * scale
    w, h = right - left + pad * 2, bottom - top + pad * 2
    layer = Image.new("L", (w, h), 0)
    ImageDraw.Draw(layer).text(
        (pad - left, pad - top),
        text,
        font=face,
        fill=255,
        stroke_width=sw,
        stroke_fill=255,
    )
    tall = layer.resize((w, round(h * stretch)), Image.Resampling.LANCZOS)
    x, y = (coordinate * scale for coordinate in center)
    box = (round(x - w / 2), round(y - tall.height / 2))
    draw._image.paste(Image.new("RGB", tall.size, color), box, tall)


def wind(draw, index, public_font):
    """Clean ivory background + subtle elemental watermark + large dark traditional kanji."""
    motif, ink = (
        ("#dcebd9", "#162b22"),  # 東: wind
        ("#f4ded3", "#4e1d16"),  # 南: fire
        ("#dae8f4", "#152d42"),  # 西: water
        ("#ebe2cc", "#382816"),  # 北: earth
    )[index]
    # Subtle elemental line motif at the bottom/back so the ivory tile stays clean and bright
    if index == 0:
        for y in (56, 94, 130):
            draw.arc((20, y - 12, 108, y + 10), 5, 172, motif, 4)
    elif index == 1:
        draw.polygon(
            [(24, 144), (36, 106), (48, 120), (64, 78), (80, 118), (94, 102), (104, 144)],
            fill=motif,
        )
    elif index == 2:
        for y in (114, 134):
            draw.arc((18, y - 10, 70, y + 14), 185, 355, motif, 5)
            draw.arc((60, y - 10, 110, y + 14), 5, 175, motif, 5)
    else:
        draw.polygon([(20, 144), (46, 106), (66, 122), (86, 98), (108, 144)], fill=motif)

    tall_glyph(draw, "東南西北"[index], (64, 86), 94, public_font, ink, WIND_STRETCH, stroke=1)


def dragon(draw, kind):
    if kind == 31:
        # 白: bold blue double frame is the unmistakable hero; neat subtle sugar cube inside.
        frame = "#255d99"
        inner = "#5c8ec2"
        draw.rounded_rectangle((15, 20, 113, 152), radius=12, outline=frame, width=7)
        draw.rounded_rectangle((26, 31, 102, 141), radius=7, outline=inner, width=3)
        edge = "#89a8ba"
        draw.polygon([(50, 77), (64, 69), (78, 77), (64, 85)], "#ffffff", edge, width=2)
        draw.polygon([(50, 77), (64, 85), (64, 101), (50, 93)], "#eef7fa", edge, width=2)
        draw.polygon([(64, 85), (78, 77), (78, 93), (64, 101)], "#c8e2ec", edge, width=2)
    elif kind == 32:
        # 發: large high-contrast jade-green kanji crowned by a compact world-tree sprout.
        glyph(draw, "發", (64, 101), 94, DRAGON_FONT, "#1b6b3a", stroke=1)
        draw.line([(64, 46), (64, 30)], fill="#143825", width=4)
        draw.polygon(
            [(63, 36), (48, 31), (42, 22), (47, 16), (58, 23)],
            "#7cc462",
            "#143825",
            width=2,
        )
        draw.polygon(
            [(65, 34), (75, 20), (88, 15), (91, 23), (79, 33)],
            "#4ea14b",
            "#143825",
            width=2,
        )
    else:
        # 中: large unmistakable crimson kanji as the hero + subtle square cult-seal frame.
        seal_border = "#e4a396"
        draw.rounded_rectangle((18, 24, 110, 148), radius=10, outline=seal_border, width=2)
        for cx, cy, sx, sy in ((18, 24, 1, 1), (110, 24, -1, 1), (18, 148, 1, -1), (110, 148, -1, -1)):
            draw.line([(cx, cy + sy * 14), (cx, cy), (cx + sx * 14, cy)], fill=RED, width=4)
        glyph(draw, "中", (64, 86), 96, DRAGON_FONT, RED, stroke=1)


def parrot_one_sou(draw):
    """1삭: Sparrot-motif parrot on a perch between green & red stalks (홍공작 적색 포함)."""
    edge = "#143825"
    # Left stalk kept x=40 so top-left corner numeral box stays completely clear
    for x, red in ((40, False), (96, True)):
        e, f = ("#681420", "#cf2f3c") if red else (edge, "#2b7a48")
        draw.rounded_rectangle((x - 5, 44, x + 5, 142), radius=4, fill=f, outline=e, width=2)
        for y in (66, 94, 120):
            draw.line([(x - 5, y), (x + 5, y)], fill=e, width=2)
    draw.rounded_rectangle((33, 120, 103, 128), radius=4, fill="#2b7a48", outline=edge, width=2)
    # Tail feathers
    draw.polygon([(59, 110), (50, 145), (58, 143), (64, 114)], "#2968ad", "#163659", width=2)
    draw.polygon([(64, 112), (62, 148), (70, 146), (69, 113)], "#e58c26", "#733c10", width=2)
    draw.polygon([(68, 110), (74, 144), (82, 141), (72, 109)], "#cf2f3c", "#681420", width=2)
    # Body, wing, belly
    draw.ellipse((47, 64, 89, 120), fill="#cf3554", outline="#681420", width=2)
    draw.ellipse((64, 80, 92, 117), fill="#e58c26", outline="#733c10", width=2)
    draw.ellipse((69, 88, 93, 117), fill="#2968ad", outline="#163659", width=2)
    draw.ellipse((58, 71, 86, 104), fill="#cf3554")
    draw.ellipse((52, 84, 71, 114), fill="#ffe0ce")
    # Head, cheek, eye, beak
    draw.ellipse((46, 41, 86, 79), fill="#cf3554", outline="#681420", width=2)
    draw.ellipse((51, 60, 61, 67), fill="#ffa8b4")
    draw.arc((57, 51, 67, 60), 200, 340, fill="#2b1d1d", width=2)
    draw.polygon([(47, 56), (37, 62), (47, 67)], "#f7bf38", "#6e4410", width=2)
    # White pirate tricorne with red band
    draw.polygon([(42, 47), (90, 47), (83, 32), (50, 32)], "#ffffff", "#6a737d", width=2)
    draw.polygon([(39, 50), (93, 50), (88, 44), (44, 44)], "#ffffff", "#6a737d", width=2)
    draw.rectangle((50, 41, 81, 44), fill=RED)
    # Feet
    draw.rectangle((58, 117, 62, 123), fill="#f7bf38")
    draw.rectangle((71, 117, 75, 123), fill="#f7bf38")


CORNER_CENTER = (22, 26)
CORNER_SIZE = 44


def corner_number(draw, number, public_font, color, inset_for_red=False):
    """Bold Arabic 1-9 in the top-left corner with a clean ivory halo."""
    size = CORNER_SIZE - 4 if inset_for_red else CORNER_SIZE
    cx, cy = CORNER_CENTER
    if inset_for_red:
        cx += 4
        cy += 5
    face = font(public_font, size)
    text = str(number)
    left, top, right, bottom = face.getbbox(text)
    tx = cx - (left + right) / 2
    ty = cy - (top + bottom) / 2
    draw.text((tx, ty), text, font=face, fill=IVORY, stroke_width=4, stroke_fill=IVORY)
    draw.text((tx, ty), text, font=face, fill=color, stroke_width=2, stroke_fill=color)


def paint(draw, cell, public_font, man_font):
    red = 34 <= cell <= 36
    kind = (4, 13, 22)[cell - 34] if red else cell
    number = kind % 9 + 1
    if kind < 9:
        if man_font == public_font:
            glyph(draw, "一二三四五六七八九"[number - 1], (68, 56), 64, man_font, RED if red else INK)
            glyph(draw, "萬", (68, 119), 60, public_font, RED)
        else:
            glyph(draw, str(number), (69, 55), 82, man_font, RED if red else INK, stroke=1)
            glyph(draw, "만", (69, 120), 58, man_font, RED, stroke=1)
    elif kind < 18:
        radius = PIN_RADIUS[number - 1]
        for index, (x, y) in enumerate(PIN[number - 1]):
            coin(draw, x, y, radius, "red" if red else pin_tone(number, index))
    elif kind < 27:
        if number == 1:
            parrot_one_sou(draw)
        elif number == 7:
            stalk(draw, 68, 43, 16, red=True, width=12)
            for y in (88, 128):
                for x in (42, 68, 94):
                    stalk(draw, x, y, 17, red=False, width=12)
        elif number == 8:
            eight_sou(draw)
        else:
            half_h = 15 if number == 9 else 21 if number in (4, 5, 6) else 24
            width = 11 if number == 9 else 12 if number == 6 else 13
            for index, (x, y) in enumerate(SOU[number - 1]):
                stalk(draw, x, y, half_h, red=(red or sou_has_red(number, index)), width=width)

    if red:
        draw.rounded_rectangle((5, 5, 122, 166), radius=12, outline=RED, width=4)

    if kind < 27:
        corner_number(draw, number, public_font, RED if red else INK, inset_for_red=red)

    if 27 <= kind < 31:
        wind(draw, kind - 27, public_font)
    elif 31 <= kind < 34:
        dragon(draw, kind)
    elif kind >= 34:
        draw.rectangle((0, 0, 127, 171), fill="#125344")
        draw.rounded_rectangle((10, 13, 117, 158), radius=15, outline="#88ac70", width=2)
        draw.rounded_rectangle((15, 18, 112, 153), radius=11, outline="#2b7661")
        # An original three-leaf inlay after the official Eleaf campaign art.
        outline = "#093a35"
        draw.line([(56, 111), (59, 102), (66, 94), (74, 88)], fill="#c8e680", width=5)
        draw.ellipse((48, 107, 59, 118), fill="#c8e680", outline=outline, width=2)
        draw.ellipse((51, 110, 56, 115), fill="#1e6554")
        draw.polygon(
            [(66, 98), (54, 102), (43, 99), (33, 92), (28, 83), (26, 74),
             (37, 74), (49, 77), (59, 84)],
            fill="#429b9d", outline=outline, width=2,
        )
        draw.polygon([(31, 78), (47, 81), (61, 94), (47, 91)], fill="#8cdbbb")
        draw.polygon(
            [(65, 96), (55, 86), (49, 74), (49, 63), (53, 51), (60, 43),
             (69, 50), (76, 60), (79, 71), (75, 83)],
            fill="#75cf9c", outline=outline, width=2,
        )
        draw.polygon([(60, 48), (70, 59), (72, 71), (65, 88), (57, 67)], fill="#d4ed92")
        draw.polygon(
            [(66, 98), (73, 86), (83, 79), (95, 75), (105, 76), (102, 87),
             (96, 97), (85, 103), (75, 103)],
            fill="#53bfa4", outline=outline, width=2,
        )
        draw.polygon([(73, 94), (88, 83), (100, 80), (91, 91), (82, 96)], fill="#c2eab0")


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
    parser.add_argument(
        "--hungeul-font",
        type=Path,
        default=CLIENT / "assets-private/fonts/Hungeul_OTF/Hungeul.otf",
    )
    args = parser.parse_args()
    public_font = args.public_font
    if not args.hungeul_font.is_file():
        parser.error("Hungeul font required locally; use --hungeul-font (never distribute the font)")
    build(CLIENT / "public/tiles/atlas.png", public_font, args.hungeul_font)
    build(CLIENT / "assets-private/tiles/atlas.png", public_font, args.hungeul_font)


if __name__ == "__main__":
    main()

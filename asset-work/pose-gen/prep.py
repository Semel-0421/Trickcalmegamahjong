"""python prep.py <slug> "<ability start motif>" "<ability release motif>"

Writes <data>/<slug>/ref.jpg (reference on white, 2x) and <data>/<slug>/prompt.txt (one line,
for web ChatGPT), and copies the ref into this worktree's .tmp-refs/ for browser upload.
v2 prompt (2026-12-07 QA): 3:2 canvas so cells come out square (1536x1024 -> 256x256),
clear margin on all four sides, same hair colour in every cell, rounded lower outline.
"""
import io
import os
import shutil
import sys
import urllib.request

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
DATA = r"D:\Trickcalmegamahjong\asset-work\pose-gen"
REFS = os.path.join(HERE, "..", "..", ".tmp-refs")

PROMPT = (
    "Create an image, 3:2 landscape (1536x1024): a 6-column x 4-row sprite sheet: 24 equal square cells in a strict grid. "
    "Every cell shows the SAME chibi girl from the attached reference image as a bust (head, shoulders, hands), centered in its cell, "
    "same size, same baseline. Leave clear white space on all four sides inside every cell: hair, ears, hat, ponytail, wings, props "
    "and effects never touch or cross the cell border, and nothing from one cell spills into another. The bust ends in a soft rounded "
    "lower outline above the cell floor, not cut straight by the cell edge. Keep her face, hair color, horns/ears, accessories, outfit "
    "and colors exactly as in the reference in every cell, including the gloomy cell. Soft cute Korean mobile-game chibi style: big "
    "squishy mochi cheeks, large low-set eyes, soft rounded dark-brown outlines, smooth pastel cel shading, fully opaque. Plain flat pure "
    "white background. ABSOLUTELY NO words, letters, captions, labels, numbers or watermark anywhere. No grid lines. Every hand has four "
    "fingers including the thumb. Cells left to right, top to bottom: "
    "1 calm idle, gentle smile, hands resting low. 2 reaching one open hand forward. 3 holding one ivory mahjong tile up near her face. "
    "4 flicking one ivory mahjong tile away with motion lines, the tile clearly visible. 5 showing three ivory bamboo mahjong tiles 2-3-4 "
    "in a row in front of her chest. 6 fist raised with yellow spark marks, three identical circle mahjong tiles in front. 7 happy "
    "closed-eye smile, four identical mahjong tiles in a row in front, yellow sparks. 8 holding a white riichi stick horizontally in front "
    "of her chest, serious face. 9 pointing forward and shouting, yellow shout lines. 10 holding up one glowing mahjong tile beside her "
    "face, open mouth, face fully visible. 11 eyes closed happy, hands pressed together, small yellow sparkles. 12 open hands shrug, small "
    "sigh puff, flat expression. 13 gloomy defeated, half-closed eyes, a light grey tint only on the upper face, a few thin grey gloom "
    "lines beside her, hair keeps its normal color, white background, no grey box. 14 ability start: {a}. 15 ability release: {b}. "
    "16 same as cell 1 but with eyes closed (blink). 17-24 alternates of cells 1, 3, 9, 10, 11, 13, 14, 15."
)


def main(slug: str, a: str, b: str) -> None:
    d = os.path.join(DATA, slug)
    os.makedirs(d, exist_ok=True)
    os.makedirs(REFS, exist_ok=True)
    ref = os.path.join(d, "ref.jpg")
    if not os.path.exists(ref):
        req = urllib.request.Request(f"https://lootandwaifus.com/characters/trickcal/{slug}.webp",
                                     headers={"User-Agent": "Mozilla/5.0"})
        im = Image.open(io.BytesIO(urllib.request.urlopen(req).read())).convert("RGBA")
        bg = Image.new("RGBA", im.size, (255, 255, 255, 255))
        bg.alpha_composite(im)
        bg.convert("RGB").resize((im.width * 2, im.height * 2), Image.LANCZOS).save(ref, quality=92)
    shutil.copy(ref, os.path.join(REFS, f"{slug}.jpg"))
    with open(os.path.join(d, "prompt.txt"), "w", encoding="utf-8") as f:
        f.write(PROMPT.format(a=a, b=b))
    print(slug, "ok")


if __name__ == "__main__":
    main(*sys.argv[1:4])

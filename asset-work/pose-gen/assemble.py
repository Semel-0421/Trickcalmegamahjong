"""Assemble a game atlas from a generated grid sheet by picking cells.

usage: [env] python assemble.py <sheet.png> <cols> <rows> <picks: 16 comma-separated cell indices>
                                <out_poses.webp> <out_portrait.webp> ["x0:y0:x1:y1;..." erase boxes]

Per cell:
  1. key: flood fill the light background from the cell border (SEED_TOP=0 / SEED_BOTTOM=0
     skip that edge as a seed; KEY_LIGHT / KEY_SAT set what counts as background).
  2. clean: drop pieces that leak in from neighbour cells or grid lines (small pieces touching
     the left/right/top border), isolated specks, and the light fringe around the outline.
  3. frame: one scale per sheet (median of the per-cell fits into FILL, default 0.90, of the
     512 slot; a cell that would still overflow is shrunk on its own), horizontal offset kept
     from the cell, clamped inside the margin, sitting BOTTOM_PAD px above the slot floor. A bust cut flat by the
     cell floor gets its last FADE px faded out so no straight edge shows.
Portrait = slot 0 at 128 px. v1 (fixed INSET crop, fill-to-edge) is asset-work/pose-gen/assemble_v1.py
in the main checkout.
"""
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

LIGHT = int(os.environ.get("KEY_LIGHT", "196"))
SAT = int(os.environ.get("KEY_SAT", "14"))
FILL = float(os.environ.get("FILL", "0.90"))
BOTTOM_PAD = int(os.environ.get("BOTTOM_PAD", "10"))
FADE = int(os.environ.get("FADE", "16"))
EDGE_FILL = float(os.environ.get("EDGE_FILL", "0.98"))  # how far an oversized cell (flung tile, effect) may reach
SLOT = 512


def background(rgb: np.ndarray) -> np.ndarray:
    """Light, desaturated pixels connected to the seeded cell borders."""
    h, w, _ = rgb.shape
    lo, hi = rgb.min(axis=2), rgb.max(axis=2)
    cand = ((lo > LIGHT) & (hi.astype(int) - lo < SAT)).astype(np.uint8) * 255
    img = Image.fromarray(cand, "L").copy()  # fromarray images are read-only in Pillow 12
    ring = range(5)  # a few px in, so a faint grid line on the cell edge does not block the fill
    seeds = [(x, y) for y in range(h) for d in ring for x in (d, w - 1 - d)]
    if os.environ.get("SEED_TOP") != "0":
        seeds += [(x, d) for x in range(w) for d in ring]
    if os.environ.get("SEED_BOTTOM") != "0":
        seeds += [(x, h - 1 - d) for x in range(w) for d in ring]
    for x, y in seeds:
        if img.getpixel((x, y)) == 255:
            ImageDraw.floodfill(img, (x, y), 128)
    return np.array(img) == 128


def components(fg: np.ndarray):
    """4-connected components of a boolean mask: list of (area, (x0, y0, x1, y1), mask)."""
    lab = Image.fromarray(fg.astype(np.int32), "I").copy()
    out, n = [], 2
    while True:
        arr = np.array(lab)
        ys, xs = np.nonzero(arr == 1)
        if len(ys) == 0:
            break
        ImageDraw.floodfill(lab, (int(xs[0]), int(ys[0])), n)
        m = np.array(lab) == n
        yy, xx = np.nonzero(m)
        out.append((len(yy), (xx.min(), yy.min(), xx.max() + 1, yy.max() + 1), m))
        n += 1
    return out


def clean(fg: np.ndarray, rgb: np.ndarray) -> np.ndarray:
    h, w = fg.shape
    comps = components(fg)
    if not comps:
        return fg
    big = max(a for a, _, _ in comps)
    keep = np.zeros_like(fg)
    for area, (x0, y0, x1, y1), m in comps:
        if area >= 0.15 * big:
            keep |= m
        elif x0 == 0 or y0 == 0 or x1 == w:
            continue  # neighbour-cell spill or grid line remnant
        elif area < 40:
            continue  # isolated speck
        else:
            keep |= m  # detached effect (sparkle, sweat drop, tile)
    # peel the light fringe the key left around the outline
    lo, hi = rgb.min(axis=2), rgb.max(axis=2)
    light = (lo > 205) & (hi.astype(int) - lo < 24)
    for _ in range(2):
        pad = np.pad(keep, 1)
        edge = keep & ~(pad[:-2, 1:-1] & pad[2:, 1:-1] & pad[1:-1, :-2] & pad[1:-1, 2:])
        keep = keep & ~(edge & light)
    return keep


def cut_cell(cell: Image.Image) -> Image.Image:
    rgb = np.array(cell.convert("RGB"))
    fg = clean(~background(rgb), rgb)
    mask = Image.fromarray(fg.astype(np.uint8) * 255, "L")
    mask = mask.filter(ImageFilter.MinFilter(3)).filter(ImageFilter.GaussianBlur(0.7))
    out = cell.convert("RGBA")
    out.putalpha(mask)
    return out


def content_box(cut: Image.Image):
    ys, xs = np.nonzero(np.array(cut.getchannel("A")) > 16)
    if len(ys) == 0:
        return None
    return xs.min(), ys.min(), xs.max() + 1, ys.max() + 1


def frame(cut: Image.Image, scale: float) -> Image.Image:
    """Place a keyed cell in a 512 slot at `scale`, keeping its horizontal offset in the cell."""
    slot = Image.new("RGBA", (SLOT, SLOT))
    bb = content_box(cut)
    if bb is None:
        return slot
    x0, y0, x1, y1 = bb
    alpha = np.array(cut.getchannel("A"))
    floor_cut = (alpha[-3:] > 128).any(axis=0).sum() > 0.25 * (x1 - x0)
    box = SLOT * EDGE_FILL
    s = min(scale, box / (x1 - x0), (SLOT * FILL) / (y1 - y0))
    part = cut.crop(bb)
    part = part.resize((max(1, round(part.width * s)), max(1, round(part.height * s))), Image.LANCZOS)
    if floor_cut and FADE > 0:
        a = np.array(part.getchannel("A")).astype(np.float32)
        n = min(FADE, part.height)
        a[-n:] *= np.linspace(1.0, 0.0, n + 1)[1:, None]
        part.putalpha(Image.fromarray(a.astype(np.uint8), "L"))
    margin = (SLOT - box) / 2
    cx = SLOT / 2 + ((x0 + x1) / 2 - cut.width / 2) * s
    x = round(min(max(cx - part.width / 2, margin), SLOT - margin - part.width))
    slot.alpha_composite(part, (x, SLOT - BOTTOM_PAD - part.height))
    return slot


def main(src, cols, rows, picks, out_poses, out_portrait, erase=""):
    sheet = Image.open(src).convert("RGB")
    draw = ImageDraw.Draw(sheet)
    for box in filter(None, erase.split(";")):
        draw.rectangle(tuple(int(v) for v in box.split(":")), fill=(255, 255, 255))
    cols, rows = int(cols), int(rows)
    cw, ch = sheet.width / cols, sheet.height / rows
    idx = [int(p) for p in picks.split(",")]
    assert len(idx) == 16
    k = int(os.environ.get("INSET", "3"))
    atlas = Image.new("RGBA", (SLOT * 4, SLOT * 4))
    cuts = []
    for i in idx:
        c, r = i % cols, i // cols
        cuts.append(cut_cell(sheet.crop((round(c * cw) + k, round(r * ch) + k,
                                         round((c + 1) * cw) - k, round((r + 1) * ch) - k))))
    # one scale for the whole sheet so the character keeps its size from pose to pose;
    # a cell whose content (big effect) would overflow is shrunk on its own in frame()
    fits = [SLOT * FILL / max(bb[2] - bb[0], bb[3] - bb[1]) for bb in map(content_box, cuts) if bb]
    scale = float(np.median(fits)) if fits else 1.0
    for slot, cut in enumerate(cuts):
        atlas.alpha_composite(frame(cut, scale), (slot % 4 * SLOT, slot // 4 * SLOT))
    atlas.save(out_poses, quality=90)
    atlas.crop((0, 0, SLOT, SLOT)).resize((128, 128), Image.LANCZOS).save(out_portrait, lossless=True)


if __name__ == "__main__":
    main(*sys.argv[1:8])

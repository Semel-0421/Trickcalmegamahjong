"""Pack render_win_fx.py PNG sequences into webp alpha sheets + manifest.json.

    python tools/blender/pack_fx_sheets.py <render_dir> [--out client/public/fx/win] [--preview-png <file>]

Per tier/layer: <out>/<tier>_<layer>.webp (<=4096x4096, q85, square frames) and one manifest.json
(design 27 section 5/6a: duration, layers[id, sheet, frames, cols, fps, blend, start, w, h, anchor, scale],
cutin (null), shake; variant on t2's two stamps). Webp sheets in <out> that are no longer produced are deleted
(preview.html is kept). --preview-png composites the mid frame of every tier (all layers, grey tile rect at
the anchor) into one 2x2 image. Exits 1 if a tier exceeds 1.5 MB or the total exceeds 5 MB.
"""
import argparse
import json
import math
import os
import re
import sys

from PIL import Image, ImageDraw

FPS, MAX_SHEET = 24, 4096
FRAME = {"back": 512, "front": 512, "stamp": 512, "stamp_b": 512}  # square frame px in the sheet
STEP = {"back": 2}  # keep every Nth frame (fps = 24/N): glow layers read fine at 12 fps
TIER_MAX, TOTAL_MAX = 1.5 * 1024 * 1024, 5 * 1024 * 1024


def pack_layer(src, dst, fw, step=1):
    files = sorted(f for f in os.listdir(src) if f.endswith(".png"))[::step]
    n = len(files)
    while True:
        cols = min(n, MAX_SHEET // fw)
        rows = math.ceil(n / cols)
        if rows * fw <= MAX_SHEET:
            break
        fw -= 64
    sheet = Image.new("RGBA", (cols * fw, rows * fw), (0, 0, 0, 0))
    for i, f in enumerate(files):
        im = Image.open(os.path.join(src, f)).convert("RGBA")
        im = im.convert("RGBa").resize((fw, fw), Image.LANCZOS).convert("RGBA")  # premultiplied: no dark fringes
        sheet.paste(im, ((i % cols) * fw, (i // cols) * fw))
    sheet.save(dst, "WEBP", quality=85, alpha_quality=75, method=4, exact=False)
    return n, cols, fw


def frame_at(out, layer, t):
    """Frame image of a manifest layer at time t seconds (None before its start)."""
    i = int((t - layer["start"]) * layer["fps"])
    if i < 0:
        return None
    i = min(i, layer["frames"] - 1)
    w, sheet = layer["w"], Image.open(os.path.join(out, layer["sheet"])).convert("RGBA")
    x, y = (i % layer["cols"]) * w, (i // layer["cols"]) * w
    return sheet.crop((x, y, x + w, y + w))


def preview(out, manifest, dst):
    import numpy as np
    S = 512
    sheet = Image.new("RGB", (S * 2, S * 2))
    for k, tier in enumerate(sorted(manifest)):
        m = manifest[tier]
        t = m["duration"] * .5
        img = np.zeros((S, S, 3), float)
        img[:] = (26, 30, 38)
        layers = m["layers"]

        def add(l):
            im = frame_at(out, l, t)
            if im is not None:
                a = np.asarray(im, float)
                return a[..., :3] * a[..., 3:] / 255
            return 0

        for l in (x for x in layers if x["id"] == "back"):
            img = img + add(l)
        base = Image.fromarray(np.clip(img, 0, 255).astype("uint8")).convert("RGBA")
        l0 = layers[0]
        cx, cy = l0["anchor"][0] * S, l0["anchor"][1] * S
        tw = S / l0["scale"]
        ImageDraw.Draw(base).rectangle([cx - tw / 2, cy - tw * .7, cx + tw / 2, cy + tw * .7], fill=(128, 128, 128, 255))
        img = np.asarray(base.convert("RGB"), float)
        for l in (x for x in layers if x["id"] == "front"):
            img = img + add(l)
        base = Image.fromarray(np.clip(img, 0, 255).astype("uint8")).convert("RGBA")
        st = next(x for x in layers if x["id"] == "stamp")
        base.alpha_composite(frame_at(out, dict(st, start=0), 99).resize((S, S)))  # settled stamp (last frame)
        ImageDraw.Draw(base).text((8, 6), tier.upper(), fill=(255, 255, 255, 255))
        sheet.paste(base.convert("RGB"), ((k % 2) * S, (k // 2) * S))
    os.makedirs(os.path.dirname(os.path.abspath(dst)), exist_ok=True)
    sheet.save(dst)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("src")
    ap.add_argument("--out", default=os.path.join(os.path.dirname(__file__), "..", "..", "client", "public", "fx", "win"))
    ap.add_argument("--preview-png")
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    manifest, total, bad = {}, 0, False
    for tier in sorted(d for d in os.listdir(a.src) if re.fullmatch(r"t\d", d)):
        meta = json.load(open(os.path.join(a.src, tier, "meta.json"), encoding="utf-8"))
        layers, tsize = [], 0
        for m in meta["layers"]:
            name = "%s_%s.webp" % (tier, m["id"])
            n, cols, fw = pack_layer(os.path.join(a.src, tier, m["id"]), os.path.join(a.out, name),
                                     FRAME.get(m["id"], 512), STEP.get(m["id"], 1))
            size = os.path.getsize(os.path.join(a.out, name))
            tsize += size
            print("  %-16s %3d frames %dx%d cols=%d  %6.0f KB" % (name, n, fw, fw, cols, size / 1024))
            layer = dict(id=m["id"], sheet=name, frames=n, cols=cols, fps=FPS // STEP.get(m["id"], 1), blend=m["blend"],
                         start=m["start"], w=fw, h=fw, anchor=m["anchor"], scale=m["scale"])
            if "variant" in m:
                layer["variant"] = m["variant"]
            layers.append(layer)
        manifest[tier] = dict(duration=meta["duration"], layers=layers, cutin=None, shake=meta["shake"])
        total += tsize
        over = tsize > TIER_MAX
        bad |= over
        print("%s: %.0f KB%s" % (tier, tsize / 1024, "  OVER 1.5 MB" if over else ""))
    keep = {l["sheet"] for t in manifest.values() for l in t["layers"]}
    for f in os.listdir(a.out):
        if f.endswith(".webp") and f not in keep:
            os.remove(os.path.join(a.out, f))
            print("removed obsolete", f)
    with open(os.path.join(a.out, "manifest.json"), "w", encoding="utf-8") as fh:
        json.dump(manifest, fh, ensure_ascii=False, indent=1)
    print("total: %.0f KB" % (total / 1024))
    if a.preview_png:
        preview(a.out, manifest, a.preview_png)
    if total > TOTAL_MAX:
        print("OVER 5 MB total")
        bad = True
    sys.exit(1 if bad else 0)


main()

"""Pack render_win_fx.py PNG sequences into webp alpha sheets + manifest.json.

    python tools/blender/pack_fx_sheets.py <render_dir> [--out client/public/fx/win] [--preview-png <file>]

Per tier/layer: <out>/<tier>_<layer>.webp (<=4096x4096, square frames; additive layers get bloom + dim-toe cut) and one manifest.json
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

import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

FPS, MAX_SHEET = 24, 4096
FRAME = {"back": 576, "front": 640, "stamp": 640, "stamp_b": 640}  # square frame px (shrunk per layer to fit 4096)
STEP = {"back": 2}  # keep every Nth frame (fps = 24/N): glow layers read fine at 12 fps
QUALITY = {"back": (66, 72), "front": (72, 72), "stamp": (82, 80), "stamp_b": (82, 80)}  # webp (colour, alpha) quality
TIER_MAX, TOTAL_MAX = 1.5 * 1024 * 1024, 5 * 1024 * 1024


def glow_clean(rgba, add_bloom=True, gold=True):
    """Additive layer clean-up on a premultiplied float image (H, W, 3 in 0..1).

    1. soft bloom after the cut: two gaussian copies added back (reads as light, smooth falloff, no bands);
    2. cut the dim toe first (smoothstep on the peak channel): dim cel plateaus over a dark table read as brown;
    3. re-encode as straight colour with alpha = peak channel, so the colour of the faint rim stays the
       saturated hue (never darkened) and only the alpha fades to 0. The client's additive blend gives c * a = P.
    """
    P = rgba
    h = P.shape[0]
    m = P.max(axis=2, keepdims=True)
    t = np.clip((m - .16) / .34, 0, 1)
    P = P * (t * t * (3 - 2 * t))  # cut the dim cel plateaus (they read as muddy bands) before blooming
    if add_bloom:
        P = P + .38 * cv2.GaussianBlur(P, (0, 0), h * .012) + .26 * cv2.GaussianBlur(P, (0, 0), h * .034)
        P = np.maximum(P - .012, 0)  # smooth tail ends at exactly 0
    m0 = np.maximum(P.max(axis=2, keepdims=True), 1e-4)
    P = P * np.power(m0, -.15)  # gentle gamma lift: mid tones read as light, not as dim paint
    m = np.minimum(P.max(axis=2, keepdims=True), 1.0)
    if gold:
        m = m * (lambda u: u * u * (3 - 2 * u))(np.clip(m / .10, 0, 1))  # tail ends cleanly (no grey halo plateau)
        P = P * (m / np.maximum(P.max(axis=2, keepdims=True), 1e-4))
        # faint light: pull hue to saturated gold as intensity drops, so over the blue table it stays warm
        s = np.clip(m / .8, 0, 1) ** 1.2
        P = P / np.maximum(P.max(axis=2, keepdims=True), 1e-4)
        P = (P * s + np.array([1, .68, .1], np.float32) * (1 - s)) * m
    c = np.where(m > 1e-4, P / np.maximum(P.max(axis=2, keepdims=True), 1e-4), 1.0)
    return np.concatenate([np.clip(c, 0, 1), m], axis=2)


def pack_layer(src, dst, fw, step=1, additive=False, sharpen=False, q=(80, 80), gold=True):
    files = sorted(f for f in os.listdir(src) if f.endswith(".png"))[::step]
    n = len(files)
    while True:
        cols = min(n, MAX_SHEET // fw)
        rows = math.ceil(n / cols)
        if rows * fw <= MAX_SHEET:
            break
        fw -= 32
    sheet = Image.new("RGBA", (cols * fw, rows * fw), (0, 0, 0, 0))
    for i, f in enumerate(files):
        im = Image.open(os.path.join(src, f)).convert("RGBA")
        im = im.convert("RGBa").resize((fw, fw), Image.LANCZOS)  # premultiplied: no dark fringes
        if additive:
            P = np.asarray(im, np.float32)[..., :3] / 255.0
            im = Image.fromarray((glow_clean(P, gold=gold) * 255 + .5).astype("uint8"), "RGBA")
        else:
            im = im.convert("RGBA")
            if sharpen:  # mild unsharp on colour only (alpha untouched)
                rgb = im.convert("RGB").filter(ImageFilter.UnsharpMask(radius=1.0, percent=55, threshold=2))
                im = Image.merge("RGBA", (*rgb.split(), im.getchannel("A")))
        sheet.paste(im, ((i % cols) * fw, (i // cols) * fw))
    sheet.save(dst, "WEBP", quality=q[0], alpha_quality=q[1], method=4, exact=False)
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
                a = np.asarray(im.resize((S, S), Image.LANCZOS), float)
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
    try:  # stamp sheets are kept as committed (3D text artifacts at high res); only additive layers are repacked
        prev = json.load(open(os.path.join(a.out, "manifest.json"), encoding="utf-8"))
    except OSError:
        prev = {}
    for tier in sorted(d for d in os.listdir(a.src) if re.fullmatch(r"t\d", d)):
        meta = json.load(open(os.path.join(a.src, tier, "meta.json"), encoding="utf-8"))
        layers, tsize = [], 0
        for m in meta["layers"]:
            name = "%s_%s.webp" % (tier, m["id"])
            old = next((x for x in prev.get(tier, {}).get("layers", []) if x["id"] == m["id"]), None)
            if m["blend"] != "add" and old and os.path.exists(os.path.join(a.out, name)):
                tsize += os.path.getsize(os.path.join(a.out, name))
                layers.append(dict(old, start=m["start"]))
                print("  %-16s kept" % name)
                continue
            n, cols, fw = pack_layer(os.path.join(a.src, tier, m["id"]), os.path.join(a.out, name),
                                     FRAME.get(m["id"], 512), STEP.get(m["id"], 1),
                                     additive=m["blend"] == "add", sharpen=m["blend"] != "add", q=QUALITY[m["id"]], gold=tier != "t4")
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

"""python srccheck.py [slug...]: for each recipe, report picked sheet cells whose keyed content runs
into the cell's left/right/top border for more than 8 px (= the picture itself was clipped there;
reframing cannot fix it, the sheet needs regenerating)."""
import os, sys
import numpy as np
from PIL import Image
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
DATA = r"D:\Trickcalmegamahjong\asset-work\pose-gen"
want = set(sys.argv[1:])
for line in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "recipes.tsv"), encoding="utf-8"):
    if line.startswith("#") or not line.strip():
        continue
    slug, env, picks = line.rstrip("\n").split("\t")[:3]
    if want and slug not in want:
        continue
    for kv in env.split():
        if kv != "-":
            k, v = kv.split("="); os.environ[k] = v
    import importlib, assemble; importlib.reload(assemble)
    sheet = Image.open(os.path.join(DATA, slug, "gen1.png")).convert("RGB")
    cw, ch, k = sheet.width / 6, sheet.height / 4, 3
    bad = []
    for slot, i in enumerate(int(p) for p in picks.split(",")):
        c, r = i % 6, i // 6
        cut = assemble.cut_cell(sheet.crop((round(c * cw) + k, round(r * ch) + k, round((c + 1) * cw) - k, round((r + 1) * ch) - k)))
        a = np.array(cut.getchannel("A")) > 128
        tags = [t for t, n in (("L", a[:, :2].any(axis=1).sum()), ("R", a[:, -2:].any(axis=1).sum()),
                               ("T", a[:2].any(axis=0).sum())) if n > 8]
        if tags:
            bad.append(f"{slot}:{'+'.join(tags)}")
    for kv in env.split():
        if kv != "-":
            os.environ.pop(kv.split("=")[0], None)
    print(slug, "OK" if not bad else " ".join(bad), flush=True)

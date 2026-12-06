"""python edgecheck.py <poses.webp>...: per 512 slot, flag content touching the slot's left/right/top
edge (< 3 px) or a flat floor cut (opaque run along the bottom row > 25% of the slot)."""
import sys
import numpy as np
from PIL import Image
for p in sys.argv[1:]:
    a = np.array(Image.open(p).convert("RGBA").getchannel("A"))
    bad = []
    for i in range(16):
        s = a[i // 4 * 512:(i // 4 + 1) * 512, i % 4 * 512:(i % 4 + 1) * 512] > 64
        ys, xs = np.nonzero(s)
        if not len(ys):
            bad.append(f"{i}:empty"); continue
        tags = [t for t, hit in (("L", xs.min() < 3), ("R", xs.max() > 508), ("T", ys.min() < 3),
                                  ("floor", s[-1].sum() > 128)) if hit]
        if tags:
            bad.append(f"{i}:{'+'.join(tags)}")
    print(p.split("/")[-1].split("\\")[-1], "OK" if not bad else " ".join(bad))

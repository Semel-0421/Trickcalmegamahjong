"""python qa.py <out.png> slug...: tile the slugs' previews (384px each, 4 per row) for review."""
import sys
from PIL import Image
DATA = r"D:\Trickcalmegamahjong\asset-work\pose-gen"
out, slugs = sys.argv[1], sys.argv[2:]
S, N = 384, 4
rows = (len(slugs) + N - 1) // N
sheet = Image.new("RGB", (S * N, S * rows), (30, 30, 30))
for k, s in enumerate(slugs):
    im = Image.open(f"{DATA}/{s}/preview.png").resize((S - 4, S - 4))
    sheet.paste(im, (k % N * S + 2, k // N * S + 2))
sheet.save(out)

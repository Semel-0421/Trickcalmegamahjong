"""python preview.py <dir>... : poses.webp on table green -> <dir>/preview.png (768px)"""
import sys
from PIL import Image
for d in sys.argv[1:]:
    im = Image.open(f"{d}/poses.webp").convert("RGBA")
    bg = Image.new("RGBA", im.size, (60, 110, 80, 255))
    bg.alpha_composite(im)
    bg.convert("RGB").resize((768, 768)).save(f"{d}/preview.png")

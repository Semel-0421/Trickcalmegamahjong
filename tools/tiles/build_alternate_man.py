"""Create an alternate manzu atlas using the locally installed OFL Nanum font."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
import build_faces

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / "client/public/tiles/atlas.png"
OUTPUT = ROOT / "client/public/tiles/atlas-alternate-man.png"
FONT = Path("C:/Windows/Fonts/NanumBarunGothicBold.otf")
WIDTH, HEIGHT = 256, 344
SCALE = 2

def centered(draw, text, center, size, color, stroke):
    font = ImageFont.truetype(str(FONT), size * SCALE)
    bounds = draw.textbbox((0, 0), text, font=font)
    x = center[0] * SCALE - (bounds[0] + bounds[2]) / 2
    y = center[1] * SCALE - (bounds[1] + bounds[3]) / 2
    draw.text((x, y), text, fill=color, font=font, stroke_width=stroke * SCALE, stroke_fill=color)

def main():
    atlas = Image.open(SOURCE).convert("RGBA")
    for cell in (*range(9), 34):
        number = 5 if cell == 34 else cell + 1
        red = cell == 34
        face = Image.new("RGB", (WIDTH * SCALE, HEIGHT * SCALE), "#fff7e4")
        draw = ImageDraw.Draw(face)
        centered(draw, str(number), (35, 39), 62, "#c42632" if red else "#1b2823", 3)
        centered(draw, "一二三四五六七八九"[number - 1], (138, 116), 120, "#c42632" if red else "#1b2823", 3)
        centered(draw, "萬", (138, 240), 110, "#c42632", 1)
        face = face.resize((WIDTH, HEIGHT), Image.Resampling.LANCZOS)
        atlas.paste(face, (cell % 8 * WIDTH, cell // 8 * HEIGHT))
    # Render suit artwork without the old oversized labels, then add matching numerals.
    build_faces.corner_number = lambda *args, **kwargs: None
    for cell in (*range(9, 27), 35, 36):
        number = 5 if cell >= 35 else cell % 9 + 1
        red = cell >= 35
        face = Image.new("RGB", (WIDTH * SCALE, HEIGHT * SCALE), "#fff7e4")
        build_faces.paint(build_faces.ScaledDraw(face, build_faces.RENDER_SCALE), cell, FONT, FONT)
        draw = ImageDraw.Draw(face)
        centered(draw, str(number), (50, 55) if red else (35, 39), 62, "#c42632" if red else "#1b2823", 3)
        face = face.resize((WIDTH, HEIGHT), Image.Resampling.LANCZOS)
        atlas.paste(face, (cell % 8 * WIDTH, cell // 8 * HEIGHT))
    atlas.save(OUTPUT, optimize=True)

if __name__ == "__main__":
    main()


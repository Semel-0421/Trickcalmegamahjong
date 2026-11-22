"""Generate replaceable cut-in and icon silhouettes (plain shapes, no text)."""

from pathlib import Path

from PIL import Image, ImageDraw

COLORS = ("#4e879b", "#aa6f97", "#598a65", "#a46c54",
          "#7063a3", "#a48545", "#5976a0", "#a15c69")


def generate(output: Path) -> None:
    output.mkdir(parents=True, exist_ok=True)
    for prefix, size in [("cutin", 352), ("icon", 256)]:
        for index, color in enumerate(COLORS):
            image = Image.new("RGBA", (size, size))
            draw = ImageDraw.Draw(image)
            draw.ellipse((size * .35, size * .15, size * .65, size * .45), fill=color)
            draw.rounded_rectangle(
                (size * .24, size * .46, size * .76, size * .89),
                radius=size // 9, fill=color,
            )
            image.save(output / f"{prefix}_{index}.png", optimize=True)


if __name__ == "__main__":
    generate(Path(__file__).resolve().parents[1] / "client/public/art/placeholder")

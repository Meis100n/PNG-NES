#!/usr/bin/env python3
"""Generate the neutral PNG-NES app icon (no character art)."""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

SIZE = 1024
FONT = "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf"
ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "src-tauri" / "icons"


def build() -> Image.Image:
    image = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    draw = ImageDraw.Draw(image)
    draw.rounded_rectangle(
        (40, 40, SIZE - 40, SIZE - 40),
        radius=220,
        fill=(14, 18, 24, 255),
        outline=(61, 214, 196, 255),
        width=26,
    )
    draw.rounded_rectangle(
        (84, 84, SIZE - 84, SIZE - 84),
        radius=190,
        outline=(38, 44, 55, 255),
        width=6,
    )

    big = ImageFont.truetype(FONT, 390)
    small = ImageFont.truetype(FONT, 120)
    draw.text(
        (SIZE / 2, SIZE / 2 - 78),
        "PN",
        font=big,
        fill=(232, 236, 243, 255),
        anchor="mm",
    )
    draw.rounded_rectangle(
        (SIZE / 2 - 150, SIZE / 2 + 150, SIZE / 2 + 150, SIZE / 2 + 162),
        radius=6,
        fill=(61, 214, 196, 255),
    )
    draw.text(
        (SIZE / 2, SIZE / 2 + 250),
        "NES",
        font=small,
        fill=(61, 214, 196, 255),
        anchor="mm",
    )
    return image


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    icon = build()
    icon.save(OUT / "icon.png")
    for size in (32, 64, 128, 256, 512):
        icon.resize((size, size), Image.LANCZOS).save(OUT / f"{size}x{size}.png")
    icon.resize((256, 256), Image.LANCZOS).save(OUT / "128x128@2x.png")
    icon.save(
        OUT / "icon.ico",
        sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    print(f"icons written to {OUT}")


if __name__ == "__main__":
    main()

"""Render the Stillk installer bitmaps from the chameleon mark.

NSIS and WiX only accept uncompressed BMP art at fixed sizes. Run this
again after the mark changes:

    python3 apps/desktop/src-tauri/nsis/render_brand.py
"""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[1]
MARK = ROOT.parent / "src" / "assets" / "stillk-mark.png"
OUT = Path(__file__).resolve().parent

BG = (10, 10, 10, 255)
WHITE = (244, 244, 245, 255)
ACCENT = (57, 230, 126, 255)
PAPER = (255, 255, 255, 255)
KEY = (255, 0, 255, 255)

FONT_BOLD = "/usr/share/fonts/truetype/macos/Inter-Bold.ttf"
FONT_SEMI = "/usr/share/fonts/truetype/macos/Inter-SemiBold.ttf"


def font(path: str, size: int) -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(path, size)


def load_mark(size: int) -> Image.Image:
    mark = Image.open(MARK).convert("RGBA")
    return mark.resize((size, size), Image.Resampling.LANCZOS)


def glow(canvas: Image.Image, center: tuple[int, int], radius: int) -> None:
    layer = Image.new("RGBA", canvas.size, (0, 0, 0, 0))
    draw = ImageDraw.Draw(layer)
    x, y = center
    draw.ellipse((x - radius, y - radius, x + radius, y + radius), fill=(57, 230, 126, 90))
    layer = layer.filter(ImageFilter.GaussianBlur(radius // 3))
    canvas.alpha_composite(layer)


def text_center(draw: ImageDraw.ImageDraw, text: str, y: int, face: ImageFont.FreeTypeFont, fill, width: int) -> None:
    box = draw.textbbox((0, 0), text, font=face)
    x = (width - (box[2] - box[0])) // 2
    draw.text((x, y), text, font=face, fill=fill)


def finish(image: Image.Image, width: int, height: int) -> Image.Image:
    fitted = image.resize((width, height), Image.Resampling.LANCZOS).convert("RGB")
    fitted.putpixel((0, 0), KEY[:3])
    return fitted


def sidebar() -> Image.Image:
    width, height = 328, 628
    canvas = Image.new("RGBA", (width, height), BG)
    glow(canvas, (width // 2, 250), 150)
    mark = load_mark(236)
    canvas.alpha_composite(mark, ((width - 236) // 2, 132))
    draw = ImageDraw.Draw(canvas)
    text_center(draw, "Stillk", 400, font(FONT_BOLD, 40), WHITE, width)
    text_center(draw, "Lens", 448, font(FONT_SEMI, 28), ACCENT, width)
    draw.rounded_rectangle((width // 2 - 18, 500, width // 2 + 18, 506), radius=3, fill=ACCENT)
    return finish(canvas, 164, 314)


def header() -> Image.Image:
    width, height = 300, 114
    canvas = Image.new("RGBA", (width, height), BG)
    mark = load_mark(92)
    canvas.alpha_composite(mark, (width - 104, 11))
    return finish(canvas, 150, 57)


def wix_banner() -> Image.Image:
    width, height = 986, 116
    canvas = Image.new("RGBA", (width, height), PAPER)
    mark = load_mark(96)
    canvas.alpha_composite(mark, (width - 112, 10))
    draw = ImageDraw.Draw(canvas)
    draw.rectangle((0, height - 6, width, height), fill=ACCENT)
    return finish(canvas, 493, 58)


def wix_dialog() -> Image.Image:
    width, height = 986, 624
    canvas = Image.new("RGBA", (width, height), PAPER)
    panel = Image.new("RGBA", (328, height), BG)
    canvas.alpha_composite(panel, (0, 0))
    glow(canvas, (164, 250), 140)
    mark = load_mark(220)
    canvas.alpha_composite(mark, ((328 - 220) // 2, 150))
    draw = ImageDraw.Draw(canvas)
    text_center(draw, "Stillk", 400, font(FONT_BOLD, 36), WHITE, 328)
    text_center(draw, "Lens", 444, font(FONT_SEMI, 26), ACCENT, 328)
    return finish(canvas, 493, 312)


def main() -> None:
    images = {
        "sidebar.bmp": sidebar(),
        "header.bmp": header(),
        "wix-banner.bmp": wix_banner(),
        "wix-dialog.bmp": wix_dialog(),
    }
    for name, image in images.items():
        path = OUT / name
        image.save(path, format="BMP")
        print(f"{name} {image.size} {image.mode}")


if __name__ == "__main__":
    main()

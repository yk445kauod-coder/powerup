#!/usr/bin/env python3
"""Build the compact OCR glyph templates embedded in the Wasm guest.

The templates are rendered from DejaVu fonts (Bitstream Vera / public domain
derivatives) at a high resolution and normalized to 24x24 grayscale cells.
Keeping the generated file in-tree makes the guest deterministic and avoids a
font-rendering dependency at runtime.
"""
from pathlib import Path
import struct
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "src" / "ocr_templates.bin"
FONT_DIR = Path("/usr/share/fonts/truetype/dejavu")
FONTS = [
    "DejaVuSans.ttf",
    "DejaVuSans-Bold.ttf",
    "DejaVuSerif.ttf",
    "DejaVuSerif-Bold.ttf",
    "DejaVuSansMono.ttf",
    "DejaVuSansMono-Bold.ttf",
]
CELL = 24
SIZE = 96
CHARS = [chr(code) for code in range(33, 127)]

def render(font: ImageFont.FreeTypeFont, char: str):
    canvas = Image.new("L", (320, 320), 255)
    draw = ImageDraw.Draw(canvas)
    draw.text((60, 60), char, font=font, fill=0)
    pixels = canvas.load()
    xs = []
    ys = []
    for y in range(canvas.height):
        for x in range(canvas.width):
            if pixels[x, y] < 128:
                xs.append(x)
                ys.append(y)
    if not xs:
        return None
    x0, x1 = min(xs), max(xs) + 1
    y0, y1 = min(ys), max(ys) + 1
    crop = canvas.crop((x0, y0, x1, y1))
    normalized = crop.resize((CELL, CELL), Image.Resampling.LANCZOS)
    return normalized.tobytes(), x1 - x0, y1 - y0, y0 - (60 + font.getmetrics()[0]), y1 - (60 + font.getmetrics()[0])

def main():
    fonts = []
    for name in FONTS:
        path = FONT_DIR / name
        if not path.exists():
            raise SystemExit(f"missing font: {path}")
        font = ImageFont.truetype(str(path), SIZE)
        glyphs = []
        for char in CHARS:
            rendered = render(font, char)
            if rendered is None:
                continue
            bitmap, width, height, top, bottom = rendered
            glyphs.append((ord(char), width, height, top, bottom, bitmap))
        fonts.append((name, font.getmetrics()[0], font.getmetrics()[1], glyphs))

    out = bytearray(b"TRKOCR\x01")
    out += struct.pack("<H", len(fonts))
    for name, ascent, descent, glyphs in fonts:
        encoded = name.encode("ascii")
        out += struct.pack("<B", len(encoded)) + encoded
        out += struct.pack("<HH", ascent, descent)
        out += struct.pack("<H", len(glyphs))
        for codepoint, width, height, top, bottom, bitmap in glyphs:
            out += struct.pack("<IHHhh", codepoint, width, height, top, bottom)
            out += bitmap
    OUT.write_bytes(out)
    print(f"wrote {OUT} ({len(out)} bytes, {len(fonts)} fonts)")

if __name__ == "__main__":
    main()

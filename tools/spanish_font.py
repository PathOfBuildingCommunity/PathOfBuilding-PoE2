"""Generate Spanish glyphs in spare SimpleGraphic font slots (requires Pillow).

Run from any directory. The regular letters and punctuation in each bundled
bitmap supply the stroke shape, weight, baseline and advance at every size.
"""
import math
import re
from pathlib import Path
from unicodedata import normalize

from PIL import Image, ImageDraw

FONTS = Path(__file__).resolve().parents[1] / "runtime/SimpleGraphic/Fonts"
# Keep in sync with Modules/SpanishFont.lua. Avoid NUL, tab and newline.
LETTERS = "áéíóúüñÁÉÍÓÚÜÑ·"
GLYPH = re.compile(r"GLYPH\s+(\d+)\s+(\d+)\s+(\d+)\s+(-?\d+)\s+(-?\d+);[^\n]*")


def bitmap(atlas, glyph, height):
    x, y, width, left, right = glyph
    return atlas.crop((x, y, x + width, y + height))


def accented(atlas, glyphs, height, letter):
    base = "." if letter == "·" else normalize("NFD", letter)[0]
    glyph = glyphs[ord(base)]
    body = bitmap(atlas, glyph, height)
    left, top, right, bottom = body.getbbox()
    advance = glyph[2] + glyph[3] + glyph[4]
    if letter == "·":
        mask = Image.new("L", body.size)
        dot = body.crop((left, top, right, bottom))
        mask.paste(dot, (left, (height - dot.height) // 2))
        return mask, glyph[3], glyph[4]

    # Remove the ordinary dot of i before adding its acute accent.
    if base == "i":
        for row in range(top + 1, bottom):
            if not body.crop((0, row, body.width, row + 1)).getbbox():
                body.paste(0, (0, 0, body.width, row + 1))
                break
        top = body.getbbox()[1]

    mark_height = max(2, round(height * .15))
    mark_width = max(2, round(height * (.33 if letter in "ñÑüÜ" else .19)))
    width = max(mark_width, body.width)
    # Reserve headroom even at the smallest UI sizes.
    body_top = max(top, mark_height + 1)
    mask = Image.new("L", (width, height))
    stem = body.crop((0, top, body.width, bottom))
    if top != body_top:
        stem = stem.resize((body.width, max(1, bottom - body_top)), Image.Resampling.LANCZOS)
    mask.paste(stem, ((width - body.width) // 2, body_top))

    scale = 8
    w, h = mark_width * scale, mark_height * scale
    mark = Image.new("L", (w, h))
    pen = ImageDraw.Draw(mark)
    stroke = max(scale, round(height * .065 * scale))
    if letter in "ñÑ":
        points = [(x, h / 2 - (h - stroke) / 2 * math.sin(2 * math.pi * x / (w - 1))) for x in range(w)]
        pen.line(points, fill=255, width=stroke)
    elif letter in "üÜ":
        for x in (0, w - stroke):
            pen.ellipse((x, h - stroke, x + stroke - 1, h - 1), fill=255)
    else:
        pen.line((stroke / 2, h - stroke / 2, w - stroke / 2, stroke / 2), fill=255, width=stroke)
    mark = mark.resize((mark_width, mark_height), Image.Resampling.LANCZOS)
    mask.paste(mark, ((width - mark_width) // 2, body_top - mark_height - 1))
    bearing = glyph[3] - (width - body.width) // 2
    return mask, bearing, advance - bearing - width


def generate(font):
    metrics = FONTS / (font + ".tgf")
    parts = re.split(r"(?=^HEIGHT )", metrics.read_text(), flags=re.MULTILINE)
    for i, block in enumerate(parts):
        if not block.startswith("HEIGHT "):
            continue
        height = int(re.match(r"HEIGHT (\d+);", block)[1])
        lines = block.splitlines(keepends=True)
        indices = [n for n, line in enumerate(lines) if GLYPH.match(line)]
        glyphs = [tuple(map(int, GLYPH.match(lines[n]).groups())) for n in indices]
        path = FONTS / f"{font}.{height}.tga"
        atlas = Image.open(path).convert("RGBA")
        alpha = atlas.getchannel("A")
        # Append rows after the printable glyphs, preserving existing texture coordinates.
        x, y = 1, max(g[1] for g in glyphs[32:]) + height + 2
        for slot, letter in enumerate(LETTERS, 14):
            mask, left, right = accented(alpha, glyphs, height, letter)
            if x + mask.width + 1 > atlas.width:
                x, y = 1, y + height + 2
            if y + height + 1 > atlas.height:
                larger = Image.new("RGBA", (atlas.width, atlas.height * 2), (255, 255, 255, 0))
                larger.paste(atlas)
                atlas = larger
            tile = Image.new("RGBA", mask.size, "white")
            tile.putalpha(mask)
            atlas.paste(tile, (x, y))
            lines[indices[slot]] = f"GLYPH {x:3} {y:3} {mask.width:2} {left:2} {right:2};\t// {slot} U+{ord(letter):04X}\n"
            x += mask.width + 2
        atlas.save(path, compression="tga_rle")
        parts[i] = "".join(lines)
    metrics.write_text("".join(parts))


if __name__ == "__main__":
    for name in ("Liberation Sans", "Bitstream Vera Sans Mono"):
        generate(name)

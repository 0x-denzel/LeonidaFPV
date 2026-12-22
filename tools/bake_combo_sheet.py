"""Pack the combo HUD PNGs into one texture for the OSD movie.

GTA VI's Scaleform rejects bitmaps embedded in the SWF, so the art goes in as a GPU texture
(hero_tex.rs uploads it, Osd.hx shows each piece through a Loader and a mask).

Usage: python -I tools/bake_combo_sheet.py
Reads:  ../design/combo-counter/assets/{hud,tricks}/*.png
Writes: mod/src/hero_assets/combo_sheet.rle  (embedded in the DLL, hero_tex.rs decode_rle format)
        mod/movie/ComboSheet.hx               (where each piece sits on the sheet)
        mod/movie/combo_sheet.png             (the sheet, for checking by eye)
Each piece is sized for a 1920x1080 screen, so the movie draws it at the OSD scale.
"""
import struct
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT.parent / "design" / "combo-counter" / "assets"
RLE_OUT = ROOT / "mod" / "src" / "hero_assets" / "combo_sheet.rle"
HX_OUT = ROOT / "mod" / "movie" / "ComboSheet.hx"
PNG_OUT = ROOT / "mod" / "movie" / "combo_sheet.png"

SHEET_W = 2048
PAD = 2

# (folder, name, "w" or "h", pixels at 1080p)
PIECES = [
    ("hud", "banner", "w", 640),
    ("hud", "banner-cracked", "w", 640),
    ("hud", "combo-word", "h", 157),
    ("hud", "points-tag", "w", 250),
    ("hud", "vi-badge", "h", 360),
    ("hud", "brush-tag", "w", 360),
    ("hud", "bailed-word", "h", 120),
] + [("hud", f"x{n}", "h", 197) for n in range(1, 11)] + [
    ("tricks", t, "h", 96)
    for t in [
        "roll", "double-roll", "triple-roll", "flip", "split-s", "inverted-yaw",
        "power-dive", "power-loop", "matty-flip", "skim", "gap",
    ]
]


# Tricks without art of their own get a badge drawn here, in the art's style: a slanted sticker with a
# bevel and white letters with a dark edge. Green for a beginner's trick, yellow for an intermediate
# one, pink for an advanced one. The drawing is from Vice City FPV's tools/make_badges.py (GPL-3.0).
BADGES = {
    "yaw-spin": 0, "rewind": 1, "juicy-flick": 2, "barani": 2, "stall": 1, "wall-ride": 2,
    "building-dive": 1, "knife-edge": 1, "snap-roll": 0, "near-miss": 1, "rubiks-cube": 2, "slide": 0,
    "orbit": 0, "barrel-roll": 0, "immelmann": 1, "grind": 2, "backwards-dive": 2, "trippy-spin": 2,
    "vanny-roll": 1, "blind-loop": 2, "wall-tap": 1, "ceiling-tap": 2, "perch": 2,
}
# top, bottom, bevel, highlight
COLOURS = (
    ((92, 208, 112), (52, 176, 84), (26, 118, 56), (176, 246, 178)),
    ((255, 214, 72), (246, 184, 34), (190, 126, 12), (255, 240, 160)),
    ((246, 66, 130), (238, 44, 112), (196, 24, 84), (255, 140, 180)),
)
FONT = ROOT / "mod" / "movie" / "Saira-ExtraBoldItalic.ttf"
BADGE_H, S = 96, 4  # drawn four times larger, then made small


def badge(key):
    top, bottom, bevel, light = COLOURS[BADGES[key]]
    text = key.replace("rubiks", "rubik's").upper()
    lines = text.split("-")
    size = (39 if len(lines) > 1 else 54 if len(text) < 9 else 44) * S
    font = ImageFont.truetype(str(FONT), size)
    widths = [font.getlength(t) for t in lines]
    lean, pad, edge = 22 * S, 12 * S, 5 * S
    w = int(max(widths) + 2 * pad + lean + 16 * S)
    img = Image.new("RGBA", (w, BADGE_H * S), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    y0, y1, x0, x1 = 14 * S, 80 * S, 6 * S, w - 10 * S

    def slant(y):
        return lean * (y1 - y) / (y1 - y0)

    def para(l, r, ya, yb):
        return [(l + slant(ya), ya), (r + slant(ya), ya), (r + slant(yb), yb), (l + slant(yb), yb)]

    shapes = [para(x0, x1 - lean, y0, y1)]
    if len(lines) > 1 and widths[1] < widths[0] * 0.9:  # two steps when the lower line is narrower
        mid, inset = (y0 + y1) // 2 + 2 * S, (widths[0] - widths[1]) / 2
        shapes = [para(x0, x1 - lean, y0, mid + S), para(x0 + inset, x1 - lean - inset, mid, y1)]
    mask = Image.new("L", img.size, 0)
    for sh in shapes:
        d.polygon([(x + edge, y + edge) for x, y in sh], fill=bevel)
        ImageDraw.Draw(mask).polygon(sh, fill=255)
    grad = Image.new("RGBA", img.size)
    gd = ImageDraw.Draw(grad)
    for y in range(img.size[1]):
        t = min(max((y - y0) / (y1 - y0), 0), 1)
        gd.line([(0, y), (w, y)], fill=tuple(int(a + (b - a) * t) for a, b in zip(top, bottom)) + (255,))
    img.paste(grad, (0, 0), mask)
    d.line(shapes[0][:2], fill=light, width=2 * S)
    letters = Image.new("RGBA", img.size, (0, 0, 0, 0))
    ld = ImageDraw.Draw(letters)
    line_h = size * 0.86
    ty = (y0 + y1) / 2 - line_h * len(lines) / 2 - size * 0.2
    for i, t in enumerate(lines):
        y = ty + i * line_h
        left = (x0 + x1 - lean) / 2 + slant(y + size * 0.6) - widths[i] / 2
        ld.text((left + 3 * S, y + 4 * S), t, font=font, fill=(0, 0, 0, 255), stroke_width=4 * S, stroke_fill=(0, 0, 0, 255))
        ld.text((left, y), t, font=font, fill=(255, 255, 255, 255), stroke_width=4 * S, stroke_fill=(10, 8, 12, 255))
    img.alpha_composite(letters)
    return img.rotate(3, resample=Image.BICUBIC).resize((w // S, BADGE_H), Image.LANCZOS)


def load(folder, name, axis, px):
    im = Image.open(ASSETS / folder / f"{name}.png").convert("RGBA")
    if axis == "w":
        size = (px, round(im.height * px / im.width))
    else:
        size = (round(im.width * px / im.height), px)
    return im.resize(size, Image.LANCZOS)


def pack(images):
    """Shelf packing, tallest first. Returns {name: (x, y, w, h)} and the sheet height."""
    order = sorted(images, key=lambda n: -images[n].height)
    rects, x, y, shelf = {}, 0, 0, 0
    for n in order:
        w, h = images[n].size
        if x + w > SHEET_W:
            x, y, shelf = 0, y + shelf + PAD, 0
        rects[n] = (x, y, w, h)
        x += w + PAD
        shelf = max(shelf, h)
    return rects, y + shelf


def encode_rle(img):
    """Same format as hero_tex.rs decode_rle and tools/bake_radio_sheet.py."""
    w, h = img.size
    raw = img.tobytes()
    out = bytearray(struct.pack("<HH", w, h))
    n, i = w * h, 0
    while i < n:
        if raw[i * 4 + 3] == 0:
            cnt = 0
            while i < n and cnt < 65535 and raw[i * 4 + 3] == 0:
                i += 1
                cnt += 1
            out.append(0)
            out.extend(struct.pack("<H", cnt))
        else:
            start, cnt = i, 0
            while i < n and cnt < 255 and raw[i * 4 + 3] != 0:
                i += 1
                cnt += 1
            out.append(cnt)
            out.extend(raw[start * 4 : i * 4])
    return bytes(out)


def main():
    images = {name: load(folder, name, axis, px) for folder, name, axis, px in PIECES}
    images |= {key: badge(key) for key in BADGES}
    rects, height = pack(images)
    sheet = Image.new("RGBA", (SHEET_W, height), (0, 0, 0, 0))
    for n, (x, y, _, _) in rects.items():
        sheet.paste(images[n], (x, y))
    sheet.save(PNG_OUT, optimize=True)
    RLE_OUT.write_bytes(encode_rle(sheet))

    cases = "\n".join(
        f'\t\t\tcase "{n}": [{x}, {y}, {w}, {h}];' for n, (x, y, w, h) in sorted(rects.items())
    )
    HX_OUT.write_text(
        "// Generated by tools/bake_combo_sheet.py: do not edit.\n"
        f"// The combo HUD sheet ({SHEET_W}x{height}), uploaded by hero_tex.rs url_for_combo.\n"
        "class ComboSheet {\n"
        "\t/** [x, y, w, h] of a piece on the sheet, in 1080p pixels, or null. */\n"
        "\tpublic static function rect(name:String):Array<Int> {\n"
        "\t\treturn switch (name) {\n"
        f"{cases}\n"
        "\t\t\tdefault: null;\n"
        "\t\t}\n"
        "\t}\n"
        "}\n",
        encoding="utf-8",
        newline="\n",
    )
    print(f"sheet {SHEET_W}x{height}, rle {RLE_OUT.stat().st_size:,} bytes, {len(rects)} pieces")


if __name__ == "__main__":
    main()

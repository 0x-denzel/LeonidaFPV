"""Bake the 5 exact DeraFPV social SVG icons into a 655x58 RGBA RLE strip."""
import struct
from pathlib import Path
from PIL import Image
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "mod" / "src" / "hero_assets" / "about_socials.rle"
TMP = ROOT / "build" / "about_socials.png"

GLOBE = "M128,24h0A104,104,0,1,0,232,128,104.12,104.12,0,0,0,128,24Zm78.36,64H170.71a135.28,135.28,0,0,0-22.3-45.6A88.29,88.29,0,0,1,206.37,88ZM216,128a87.61,87.61,0,0,1-3.33,24H174.16a157.44,157.44,0,0,0,0-48h38.51A87.61,87.61,0,0,1,216,128ZM128,43a115.27,115.27,0,0,1,26,45H102A115.11,115.11,0,0,1,128,43ZM102,168H154a115.11,115.11,0,0,1-26,45A115.27,115.27,0,0,1,102,168Zm-3.9-16a140.84,140.84,0,0,1,0-48h59.88a140.84,140.84,0,0,1,0,48Zm50.35,61.6a135.28,135.28,0,0,0,22.3-45.6h35.66A88.29,88.29,0,0,1,148.41,213.6Z"
YT = "M234.33,69.52a24,24,0,0,0-14.49-16.4C185.56,39.88,131,40,128,40s-57.56-.12-91.84,13.12a24,24,0,0,0-14.49,16.4C19.08,79.5,16,97.74,16,128s3.08,48.5,5.67,58.48a24,24,0,0,0,14.49,16.41C69,215.56,120.4,216,127.34,216h1.32c6.94,0,58.37-.44,91.18-13.11a24,24,0,0,0,14.49-16.41c2.59-10,5.67-28.22,5.67-58.48S236.92,79.5,234.33,69.52Zm-73.74,65-40,28A8,8,0,0,1,108,156V100a8,8,0,0,1,12.59-6.55l40,28a8,8,0,0,1,0,13.1Z"
IG = "M176,24H80A56.06,56.06,0,0,0,24,80v96a56.06,56.06,0,0,0,56,56h96a56.06,56.06,0,0,0,56-56V80A56.06,56.06,0,0,0,176,24ZM128,176a48,48,0,1,1,48-48A48.05,48.05,0,0,1,128,176Zm60-96a12,12,0,1,1,12-12A12,12,0,0,1,188,80Zm-28,48a32,32,0,1,1-32-32A32,32,0,0,1,160,128Z"
TT = "M19.589 6.686a4.793 4.793 0 0 1-3.77-4.245V2h-3.445v13.672a2.896 2.896 0 0 1-5.201 1.743l-.002-.001.002-.001a2.895 2.895 0 0 1 3.183-4.51v-3.5a6.329 6.329 0 0 0-5.394 10.692 6.33 6.33 0 0 0 10.857-4.424V8.687a8.182 8.182 0 0 0 4.773 1.526V6.79a4.836 4.836 0 0 1-1.003-.104z"
XX = "M18.244 2.25h3.308l-7.227 8.26 8.502 11.24H16.17l-5.214-6.817L4.99 21.75H1.68l7.73-8.835L1.254 2.25H8.08l4.713 6.231zm-1.161 17.52h1.833L7.084 4.126H5.117z"

ICONS = [
    (GLOBE, "0 0 256 256", 30),
    (YT, "0 0 256 256", 34),
    (IG, "0 0 256 256", 30),
    (TT, "0 0 24 24", 26),
    (XX, "0 0 24 24", 24),
]

iw = (655.0 - 48.0) / 5.0
svgs = []
for k, (d, vb, sz) in enumerate(ICONS):
    cx = k * (iw + 12.0) + iw * 0.5
    cy = 29.0
    svgs.append(
        f'<svg viewBox="{vb}" width="{sz}" height="{sz}" '
        f'style="position:absolute;left:{cx - sz/2:.2f}px;top:{cy - sz/2:.2f}px;fill:#F5F2F7;">'
        f'<path d="{d}"/></svg>'
    )

html = (
    '<!doctype html><html><body style="margin:0;width:655px;height:58px;'
    'background:transparent;position:relative;overflow:hidden;">'
    + "".join(svgs)
    + "</body></html>"
)

TMP.parent.mkdir(parents=True, exist_ok=True)
with sync_playwright() as p:
    b = p.chromium.launch()
    pg = b.new_page(viewport={"width": 655, "height": 58}, device_scale_factor=1)
    pg.set_content(html)
    pg.screenshot(path=str(TMP), omit_background=True)
    b.close()

img = Image.open(TMP).convert("RGBA")
w, h = img.size
raw = img.tobytes()
buf = bytearray(struct.pack("<HH", w, h))
n, i = w * h, 0
while i < n:
    if raw[i * 4 + 3] == 0:
        cnt = 0
        while i < n and cnt < 65535 and raw[i * 4 + 3] == 0:
            i += 1
            cnt += 1
        buf.append(0)
        buf.extend(struct.pack("<H", cnt))
    else:
        s, cnt = i, 0
        while i < n and cnt < 255 and raw[i * 4 + 3] != 0:
            i += 1
            cnt += 1
        buf.append(cnt)
        buf.extend(raw[s * 4 : i * 4])

OUT.write_bytes(buf)
print(f"Wrote {OUT.name}: {len(buf)} bytes ({w}x{h})")

"""Bake 5 crisp RGBA RLE OSD preview overlays for MenuPanel.hx.

Usage: python tools/bake_osd_previews.py
Writes: mod/src/hero_assets/osd_ov_{avata2,o4,a1,betaflight,simple}.rle
"""
import base64
import struct
from pathlib import Path
from PIL import Image
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent.parent
MOVIE = ROOT / "mod" / "movie"
COMBO_ASSETS = ROOT.parent / "design" / "combo-counter" / "assets"
A1_SRC = Path(r"C:\Users\user\Projects\DeraFPV\Content\StreamOverlays\antigravity-a1-osd")
OUT_DIR = ROOT / "mod" / "src" / "hero_assets"


def encode_rle(img: Image.Image) -> bytes:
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


def poly_to_svg_path(shapes):
    parts = []
    for poly in shapes:
        for ring in poly:
            if len(ring) < 6:
                continue
            pts = [f"{ring[0]:.2f},{ring[1]:.2f}"]
            for i in range(2, len(ring), 2):
                pts.append(f"L{ring[i]:.2f},{ring[i+1]:.2f}")
            parts.append("M" + " ".join(pts) + " Z")
    return " ".join(parts)


# Exact DjiIcons.hx polygons
ANT_DISH = [[[33.49,0.50,32.55,0.27,31.59,0.37,30.70,0.78,30.31,1.11,20.00,11.41,19.40,12.30,19.24,12.76,19.17,13.72,19.43,14.66,20.00,15.48,35.93,31.41,33.49,33.85,33.12,34.32,32.75,35.12,32.65,35.99,35.93,49.38,49.32,52.66,50.19,52.56,50.99,52.20,53.90,49.38,69.83,65.31,70.28,65.68,71.31,66.10,72.41,66.10,73.45,65.68,84.20,55.00,84.83,54.05,85.04,52.97,84.83,51.89,84.20,50.94,68.27,35.00,73.79,29.40,74.18,28.51,74.25,27.55,74.00,26.61,73.75,26.18,59.52,11.89,58.64,11.28,58.18,11.13,57.22,11.06,56.28,11.31,55.85,11.56,50.30,17.04,34.37,1.11]]]
ANT_ARCS = [[[0.17,42.20,0.00,45.78,0.80,53.75,3.11,61.17,6.75,67.88,11.58,73.73,17.43,78.56,24.14,82.20,31.56,84.51,39.53,85.31,43.11,85.15,42.13,74.41,39.53,74.53,33.74,73.95,28.34,72.27,23.45,69.62,19.20,66.11,15.69,61.86,13.04,56.97,11.36,51.57,10.78,45.78,10.90,43.18]],[[18.05,43.83,17.97,45.78,18.41,50.13,19.66,54.17,21.65,57.84,24.28,61.03,27.47,63.66,31.14,65.65,35.18,66.90,39.53,67.34,41.49,67.25,40.50,56.51,39.53,56.56,37.36,56.34,35.33,55.71,33.50,54.72,31.91,53.41,30.59,51.81,29.60,49.98,28.97,47.95,28.75,45.78,28.79,44.81]]]
GOGGLES = [[[36.61,0.09,35.08,0.55,33.71,1.38,8.24,21.51,7.42,22.28,6.75,23.18,6.27,24.17,5.98,25.25,0.18,58.52,0.19,59.59,0.39,60.63,1.02,62.10,23.92,100.56,24.90,101.82,25.55,102.38,26.28,102.85,27.88,103.47,29.62,103.64,30.51,103.55,63.39,97.67,79.07,103.28,80.12,103.58,81.23,103.67,104.21,103.67,105.31,103.58,106.37,103.28,122.04,97.67,154.95,103.55,155.92,103.64,156.89,103.59,157.82,103.39,158.71,103.07,159.54,102.62,160.30,102.04,160.97,101.36,161.53,100.56,184.42,62.10,184.88,61.14,185.17,60.11,185.27,59.05,185.19,57.99,179.45,25.25,179.16,24.17,178.68,23.18,178.03,22.28,177.22,21.51,151.73,1.38,150.36,0.55,148.83,0.09,147.76,0.00,37.68,0.00],[173.20,58.00,153.24,91.52,122.71,86.08,121.54,85.97,120.60,86.04,119.38,86.34,103.22,92.16,82.22,92.16,66.06,86.34,64.95,86.07,64.01,85.97,62.75,86.08,32.20,91.52,12.24,58.00,17.28,29.17,39.63,11.54,145.81,11.54,168.15,29.17]],[[41.50,20.99,25.75,32.49,21.82,55.53,37.57,82.43,65.15,78.57,84.83,51.69,100.58,51.69,120.28,78.57,147.88,82.43,163.64,55.53,159.69,32.49,143.94,20.99]]]
BAT_FRAME = [[[0.00,7.40,0.00,45.42,7.16,52.26,84.78,52.26,92.19,44.86,92.19,37.69,95.98,37.69,96.48,37.64,96.95,37.50,97.38,37.27,97.75,36.96,98.05,36.59,98.28,36.17,98.43,35.70,98.48,35.19,98.48,15.54,98.43,15.04,98.28,14.57,98.05,14.14,97.75,13.77,97.38,13.47,96.95,13.24,96.48,13.09,95.98,13.04,92.19,13.04,92.19,7.37,84.78,0.00,7.10,0.00],[82.71,47.26,9.17,47.26,5.00,43.28,5.00,9.41,9.23,5.00,82.71,5.00,87.19,9.45,87.19,42.79]]]
VISION = [[[36.50,9.50,36.50,22.50,33.50,22.50,38.00,28.50,42.50,22.50,39.50,22.50,39.50,9.50,42.50,9.50,38.00,3.50,33.50,9.50]],[[25.44,14.83,25.51,16.00,25.44,17.17,25.23,18.33,24.88,19.46,24.40,20.53,23.74,21.63,26.66,23.37,27.42,22.10,28.07,20.66,28.54,19.14,28.82,17.58,28.92,16.00,28.82,14.42,28.54,12.86,28.07,11.34,27.42,9.90,26.66,8.63,23.74,10.37,24.40,11.47,24.88,12.54,25.23,13.67]],[[17.17,25.44,16.00,25.51,14.83,25.44,13.67,25.23,12.54,24.88,11.47,24.40,10.37,23.74,8.63,26.66,9.90,27.42,11.34,28.07,12.86,28.54,14.42,28.82,16.00,28.92,17.58,28.82,19.14,28.54,20.66,28.07,22.10,27.42,23.37,26.66,21.63,23.74,20.53,24.40,19.46,24.88,18.33,25.23]],[[14.83,6.56,16.00,6.49,17.17,6.56,18.33,6.77,19.46,7.12,20.53,7.60,21.63,8.26,23.37,5.34,22.10,4.58,20.66,3.93,19.14,3.46,17.58,3.18,16.00,3.08,14.42,3.18,12.86,3.46,11.34,3.93,9.90,4.58,8.63,5.34,10.37,8.26,11.47,7.60,12.54,7.12,13.67,6.77]],[[19.74,13.50,19.18,12.82,18.50,12.26,17.72,11.84,16.88,11.59,16.00,11.50,15.12,11.59,14.28,11.84,13.50,12.26,12.82,12.82,12.26,13.50,11.84,14.28,11.59,15.12,11.50,16.00,11.59,16.88,11.84,17.72,12.26,18.50,12.82,19.18,13.50,19.74,14.28,20.16,15.12,20.41,16.00,20.50,16.88,20.41,17.72,20.16,18.50,19.74,19.18,19.18,19.74,18.50,20.16,17.72,20.41,16.88,20.50,16.00,20.41,15.12,20.16,14.28]],[[6.56,17.17,6.49,16.00,6.56,14.83,6.77,13.67,7.12,12.54,7.60,11.47,8.26,10.37,5.34,8.63,4.58,9.90,3.93,11.34,3.46,12.86,3.18,14.42,3.08,16.00,3.18,17.58,3.46,19.14,3.93,20.66,4.58,22.10,5.34,23.37,8.26,21.63,7.60,20.53,7.12,19.46,6.77,18.33]]]
MODE_M = [[[13.46,2.12,12.95,2.47,12.49,3.03,12.06,3.76,11.68,4.65,11.05,6.79,2.60,44.00,2.52,45.21,2.70,46.33,3.11,47.35,3.74,48.24,4.55,48.97,5.51,49.53,6.60,49.88,7.80,50.00,47.20,50.00,48.41,49.88,49.54,49.53,50.58,48.97,51.51,48.24,52.32,47.35,52.98,46.33,53.48,45.21,53.80,44.00,62.00,8.00,61.88,6.79,61.53,5.66,60.98,4.65,60.24,3.76,59.35,3.02,58.34,2.47,57.21,2.12,56.00,2.00,14.00,2.00],[17.63,25.35,17.74,24.25,17.85,24.25,17.90,23.98,17.95,23.16,18.06,23.16,18.17,22.29,18.28,22.29,18.39,21.20,18.50,21.20,18.61,20.11,18.72,20.11,18.77,19.84,18.83,19.02,18.94,19.02,19.05,18.15,19.15,18.15,19.26,17.05,19.37,17.05,19.43,16.78,19.48,15.96,19.59,15.96,19.65,15.31,19.70,15.09,19.81,15.09,19.86,14.82,19.86,14.27,22.32,14.00,29.74,14.05,29.85,14.16,30.55,23.55,30.88,26.71,31.10,26.82,31.54,26.11,32.63,23.76,32.85,23.65,33.77,21.85,36.28,16.62,36.39,16.62,36.50,16.18,36.61,16.18,36.72,15.75,36.83,15.75,36.94,15.31,37.05,15.31,37.15,14.87,37.26,14.87,37.37,14.44,37.48,14.44,37.54,14.33,37.54,14.11,39.99,14.00,44.90,14.00,47.30,14.55,47.08,16.18,46.97,16.18,46.86,17.05,46.75,17.05,46.43,19.24,46.32,19.24,46.26,19.45,46.21,20.11,46.10,20.11,45.77,22.29,45.66,22.29,45.55,23.16,45.45,23.16,45.12,25.35,45.01,25.35,44.95,25.56,44.90,26.22,44.79,26.22,44.46,28.40,44.35,28.40,44.30,28.62,44.25,29.27,44.14,29.27,43.81,31.45,43.70,31.45,43.59,32.33,43.48,32.33,43.37,33.42,43.26,33.42,43.15,34.51,43.05,34.51,42.99,34.78,42.94,35.60,42.83,35.60,42.66,36.20,42.45,37.40,40.65,38.00,37.26,38.00,35.57,37.73,35.57,37.18,35.63,36.91,35.74,36.91,35.79,36.69,35.85,36.04,35.95,36.04,36.01,35.22,36.06,34.95,36.17,34.95,36.23,34.73,36.28,34.07,36.39,34.07,36.72,31.89,36.83,31.89,36.88,31.67,36.94,31.02,37.05,31.02,37.37,28.84,37.48,28.84,37.59,27.96,37.70,27.96,38.03,25.78,38.14,25.78,38.30,25.24,38.52,24.15,38.46,23.65,38.14,23.76,37.15,25.56,34.65,30.80,34.54,30.80,34.43,31.24,34.32,31.24,34.26,31.35,34.21,31.67,34.10,31.67,33.99,32.11,33.88,32.11,33.77,32.55,33.66,32.55,33.61,32.65,33.55,32.98,33.45,32.98,33.39,33.09,33.39,33.31,33.06,33.58,31.15,37.56,31.05,37.56,30.99,37.67,30.99,37.89,29.79,38.00,27.39,38.00,26.19,37.89,26.14,37.56,26.03,37.56,25.32,27.42,24.99,23.93,24.77,23.71,24.50,24.42,23.95,26.87,23.85,26.87,23.74,27.96,23.63,27.96,23.57,28.24,23.52,29.05,23.41,29.05,23.30,29.93,23.19,29.93,22.86,32.11,22.75,32.11,22.65,32.98,22.54,32.98,22.32,34.62,22.21,35.16,22.10,35.16,22.05,35.38,21.99,36.04,21.88,36.04,21.66,37.51,19.92,38.00,16.54,38.00,15.50,34.84,17.52,25.35]]]
SA_CAM = [[[12.72,0.08,11.60,0.28,9.95,0.84,8.29,1.86,6.66,3.27,5.12,4.99,3.72,6.97,2.51,9.14,1.56,11.43,0.90,13.77,0.63,16.27,0.41,21.00,0.24,28.08,0.12,37.61,0.01,82.11,0.34,186.08,2.63,190.37,3.67,192.08,4.89,193.64,6.25,195.04,7.71,196.24,9.24,197.22,10.80,197.95,12.34,198.41,13.84,198.56,15.08,198.45,16.53,198.02,18.49,197.10,21.23,195.52,25.03,193.10,36.94,185.07,88.84,149.48,88.85,154.28,89.24,161.28,90.38,167.75,92.26,173.69,94.89,179.07,98.25,183.90,102.33,188.16,107.14,191.84,112.66,194.92,119.34,198.08,245.93,198.32,326.00,20.62,367.71,113.20,367.54,74.32,367.30,46.59,367.10,38.50,366.80,33.17,366.39,29.78,365.83,27.53,365.08,25.58,362.99,21.23,360.47,17.18,357.54,13.46,354.26,10.12,350.69,7.21,346.85,4.76,342.80,2.82,338.59,1.43,336.11,1.06,331.49,0.76,324.17,0.53,313.61,0.35,280.53,0.14,227.84,0.08,169.21,0.13,136.94,0.35,127.98,0.57,122.37,0.90,119.01,1.34,116.84,1.91,113.82,3.04,110.96,4.34,108.26,5.82,105.72,7.48,103.35,9.31,101.13,11.33,99.08,13.53,97.18,15.90,95.41,18.49,93.89,21.15,92.58,23.92,91.49,26.84,90.59,29.96,89.88,33.32,89.33,36.96,88.34,48.74,38.69,14.72,30.08,8.92,23.82,4.84,19.46,2.20,16.52,0.71,14.55,0.08]]]
SA_TRI = [[[244.00,244.00,326.00,206.00,408.00,244.00,326.00,62.00]]]
SG_CAM = [[[12.72,0.08,11.60,0.28,9.95,0.84,8.29,1.86,6.66,3.27,5.12,4.99,3.72,6.97,2.51,9.14,1.56,11.43,0.90,13.77,0.63,16.27,0.41,21.00,0.24,28.08,0.12,37.61,0.00,64.51,0.34,186.08,2.63,190.37,3.67,192.08,4.89,193.64,6.25,195.04,7.71,196.24,9.24,197.22,10.80,197.95,12.34,198.41,13.84,198.56,15.08,198.45,16.53,198.02,18.49,197.10,21.23,195.52,25.03,193.10,36.94,185.07,88.84,149.48,88.85,154.28,89.24,161.28,90.38,167.75,92.26,173.69,94.89,179.07,98.25,183.90,102.33,188.16,107.14,191.84,112.66,194.92,119.34,198.08,128.02,198.10,127.82,196.69,127.70,194.35,127.79,191.98,128.04,190.02,136.54,141.48,136.97,139.50,137.73,137.14,138.70,134.88,139.86,132.74,141.21,130.74,142.73,128.87,144.40,127.15,145.89,125.88,183.67,96.02,185.21,94.91,187.10,93.77,189.09,92.79,191.16,91.97,193.30,91.32,195.50,90.85,197.75,90.56,199.64,90.48,361.10,90.48,363.00,90.56,365.23,90.85,367.63,91.38,367.44,58.26,367.30,46.59,367.10,38.50,366.80,33.17,366.39,29.78,365.83,27.53,365.08,25.58,362.99,21.23,360.47,17.18,357.54,13.46,354.26,10.12,350.69,7.21,346.85,4.76,342.80,2.82,338.59,1.43,336.11,1.06,331.49,0.76,324.17,0.53,313.61,0.35,280.53,0.14,227.84,0.08,169.21,0.13,136.94,0.35,127.98,0.57,122.37,0.90,119.01,1.34,116.84,1.91,113.82,3.04,110.96,4.34,108.26,5.82,105.72,7.48,103.35,9.31,101.13,11.33,99.08,13.53,97.18,15.90,95.41,18.49,93.89,21.15,92.58,23.92,91.49,26.84,90.59,29.96,89.88,33.32,89.33,36.96,88.34,48.74,38.69,14.72,30.08,8.92,23.82,4.84,19.46,2.20,16.52,0.71,14.55,0.08]]]
SG_GOG = [[[198.45,108.13,197.69,108.29,196.22,108.81,194.86,109.56,194.22,110.01,157.03,139.40,155.83,140.53,154.86,141.84,154.15,143.29,153.73,144.87,145.26,193.44,145.28,195.00,145.56,196.52,146.12,197.98,146.49,198.67,179.92,254.82,180.51,255.69,181.35,256.65,182.31,257.47,183.36,258.16,184.50,258.69,185.70,259.06,186.96,259.27,188.24,259.32,189.54,259.18,237.55,250.60,260.44,258.79,261.98,259.23,263.60,259.36,297.15,259.36,298.75,259.23,300.30,258.79,323.18,250.60,371.23,259.18,372.65,259.32,374.05,259.24,375.42,258.95,376.72,258.48,377.94,257.82,379.04,256.98,380.02,255.98,380.83,254.82,414.25,198.67,414.93,197.26,415.35,195.76,415.50,194.22,415.38,192.67,407.00,144.87,406.58,143.29,405.88,141.84,404.93,140.53,403.74,139.40,366.53,110.01,365.89,109.56,364.52,108.81,363.05,108.29,362.29,108.13,360.73,108.00,200.01,108.00],[397.87,192.68,368.73,241.62,324.16,233.68,322.45,233.51,321.08,233.62,319.29,234.06,295.70,242.55,265.04,242.55,241.45,234.06,239.83,233.66,238.45,233.52,236.62,233.68,192.01,241.62,162.87,192.68,170.23,150.59,202.86,124.85,357.88,124.85,390.50,150.59]],[[205.59,138.65,182.59,155.44,176.86,189.07,199.85,228.35,240.12,222.71,268.85,183.47,291.85,183.47,320.61,222.71,360.90,228.35,383.91,189.07,378.15,155.44,355.15,138.65]]]
SIG_BARS = [
    [[[0.00,17.50,6.80,17.50,6.80,8.60,0.00,10.50]]],
    [[[8.80,17.50,15.60,17.50,15.60,6.10,8.80,8.00]]],
    [[[17.60,17.50,24.40,17.50,24.40,3.60,17.60,5.50]]],
    [[[26.40,17.50,33.20,17.50,33.20,1.10,26.40,3.00]]],
]
GROUND_ARROW = [[[3.00,29.00,19.00,29.00,19.00,26.00,3.00,26.00]],[[9.20,21.80,10.38,21.80,11.00,22.50,11.62,21.80,12.80,21.80,12.80,20.46,18.50,14.00,12.80,14.00,12.80,0.20,9.20,0.20,9.20,14.00,3.50,14.00,9.20,20.46]]]
HOME_ARROW = [[[2.20,8.00,11.50,13.80,11.50,2.20]]]
O4_CRAFT = [[[2.99,22.00,12.00,17.82,21.01,22.00,12.00,2.00]]]


def font_css() -> str:
    def data_uri(name: str) -> str:
        raw = (MOVIE / name).read_bytes()
        b64 = base64.b64encode(raw).decode("ascii")
        return f"data:font/ttf;base64,{b64}"

    return f"""
    @font-face {{ font-family: 'SairaEB'; src: url('{data_uri("Saira-ExtraBold.ttf")}') format('truetype'); font-weight: 800; font-style: normal; }}
    @font-face {{ font-family: 'SairaEBI'; src: url('{data_uri("Saira-ExtraBoldItalic.ttf")}') format('truetype'); font-weight: 800; font-style: italic; }}
    @font-face {{ font-family: 'SairaBI'; src: url('{data_uri("Saira-BoldItalic.ttf")}') format('truetype'); font-weight: 700; font-style: italic; }}
    @font-face {{ font-family: 'OpenSansR'; src: url('{data_uri("OpenSans-Regular.ttf")}') format('truetype'); font-weight: 400; font-style: normal; }}
    @font-face {{ font-family: 'DejaVuB'; src: url('{data_uri("DejaVuSans-Bold.ttf")}') format('truetype'); font-weight: 700; font-style: normal; }}
    * {{ box-sizing: border-box; margin: 0; padding: 0; }}
    html, body {{ width: 1920px; height: 1080px; background: transparent; overflow: hidden; }}
    .osd {{ position: relative; width: 1920px; height: 1080px; color: #fff; font-family: 'SairaEBI', sans-serif; }}
    .txt-sh {{ text-shadow: 0 3px 5px rgba(0,0,0,0.92), 0 0 2px rgba(0,0,0,0.95); }}
    .svg-sh {{ filter: drop-shadow(0 2px 3px rgba(0,0,0,0.9)) drop-shadow(0 0 1px rgba(0,0,0,0.85)); }}
    """


def gimbal_html() -> str:
    ticks = []
    for i in range(53):
        ty = 228.0 + (i / 52.0) * 610.0
        tw = 24.0 if i % 10 == 2 else (17.0 if i % 5 == 2 else 10.0)
        th = 2.6 if i % 10 == 2 else 2.0
        alp = 1.0 if i % 10 == 2 else 0.85
        ticks.append(
            f'<div style="position:absolute;left:{13.0 - tw*0.5:.1f}px;top:{ty - th*0.5:.1f}px;'
            f'width:{tw:.1f}px;height:{th:.1f}px;background:rgba(255,255,255,{alp});border-radius:1px;'
            f'box-shadow:0 1.5px 2px rgba(0,0,0,0.75);"></div>'
        )
    pct = (75.0 - 10.0) / 160.0
    my = 228.0 + pct * 610.0
    return (
        f'<div style="position:absolute;right:80px;top:0;width:26px;height:1080px;">'
        + "".join(ticks)
        + f'<div style="position:absolute;right:4px;top:{my-9:.1f}px;width:18px;height:18px;border-radius:50%;'
        f'background:#fff;box-shadow:0 2px 3px rgba(0,0,0,0.75);"></div>'
        f'<div class="txt-sh" style="position:absolute;right:34px;top:{my-19:.1f}px;font:700 italic 30px/1 SairaBI;">10°</div>'
        f'</div>'
    )


def avata2_html() -> str:
    sig_svg = "".join(
        f'<path d="{poly_to_svg_path(b)}" fill="#fff"/>' for b in SIG_BARS
    )
    return f"""<!doctype html><html><head><style>{font_css()}</style></head><body>
    <div class="osd">
      <!-- Home point (Antigravity A1 V2.0 amber H badge) -->
      <div style="position:absolute;left:64px;top:514px;display:flex;align-items:center;gap:6px;">
        <svg class="svg-sh" width="14" height="16" viewBox="0 0 14 16"><path d="{poly_to_svg_path(HOME_ARROW)}" fill="#ffae2b"/></svg>
        <svg class="svg-sh" width="38" height="38" viewBox="0 0 24 24">
          <path fill-rule="evenodd" d="M12 1A11 11 0 1 1 11.999 1ZM7.8 6.5V17.5H10.1V13.1H13.9V17.5H16.2V6.5H13.9V10.8H10.1V6.5Z" fill="#ffae2b"/>
        </svg>
      </div>

      <!-- Top-right storage & REC -->
      <div style="position:absolute;right:88px;top:54px;display:flex;flex-direction:column;align-items:flex-end;gap:10px;">
        <div style="display:flex;align-items:center;gap:10px;">
          <span class="txt-sh" style="font:700 italic 27px/1 SairaBI;">15min</span>
          <svg class="svg-sh" width="40" height="26" viewBox="0 0 415 264">
            <path fill-rule="evenodd" d="{poly_to_svg_path(SA_CAM)}" fill="#fff"/>
            <path d="{poly_to_svg_path(SA_TRI)}" fill="#fff"/>
          </svg>
        </div>
        <div style="display:flex;align-items:center;gap:10px;">
          <span class="txt-sh" style="font:700 italic 27px/1 SairaBI;">10min</span>
          <svg class="svg-sh" width="40" height="26" viewBox="0 0 416 262">
            <path fill-rule="evenodd" d="{poly_to_svg_path(SG_CAM)}" fill="#fff"/>
            <path fill-rule="evenodd" d="{poly_to_svg_path(SG_GOG)}" fill="#fff"/>
          </svg>
        </div>
        <div style="display:flex;align-items:center;gap:14px;margin-top:8px;">
          <span style="width:14px;height:14px;border-radius:50%;background:#f31628;box-shadow:0 1px 3px rgba(0,0,0,0.8);display:inline-block;"></span>
          <span class="txt-sh" style="font:800 italic 28px/1 SairaEBI;">00:22</span>
        </div>
      </div>

      {gimbal_html()}

      <!-- Bottom-left cluster -->
      <div style="position:absolute;left:88px;bottom:48px;display:flex;align-items:flex-end;">
        <svg class="svg-sh" width="78" height="64" viewBox="0 0 64 52" style="margin-right:48px;">
          <path fill-rule="evenodd" d="{poly_to_svg_path(MODE_M)}" fill="rgba(255,255,255,0.94)"/>
        </svg>
        <div style="display:flex;flex-direction:column;align-items:flex-end;margin-right:48px;">
          <span class="txt-sh" style="font:700 italic 27px/1.05 SairaBI;">4.3m/s</span>
          <span class="txt-sh" style="font:800 italic 40px/0.95 SairaEBI;">H&nbsp;&nbsp;75m</span>
        </div>
        <div style="display:flex;flex-direction:column;align-items:flex-end;margin-right:42px;">
          <span class="txt-sh" style="font:700 italic 27px/1.05 SairaBI;">19m/s</span>
          <span class="txt-sh" style="font:800 italic 40px/0.95 SairaEBI;">D&nbsp;&nbsp;29m</span>
        </div>
        <div style="display:flex;align-items:flex-end;gap:10px;">
          <svg class="svg-sh" width="20" height="30" viewBox="0 0 22 30" style="margin-bottom:3px;">
            <path d="{poly_to_svg_path(GROUND_ARROW)}" fill="#fff"/>
          </svg>
          <span class="txt-sh" style="font:800 italic 40px/0.95 SairaEBI;">3.0m</span>
        </div>
      </div>

      <!-- Bottom-right cluster -->
      <div style="position:absolute;right:88px;bottom:48px;display:flex;align-items:center;gap:26px;">
        <!-- AC Battery -->
        <div style="position:relative;width:82px;height:44px;">
          <div style="position:absolute;left:8px;top:8px;width:58px;height:28px;border-radius:3px;background:rgba(161,161,161,0.85);"></div>
          <svg class="svg-sh" width="82" height="44" viewBox="0 0 99 53">
            <path fill-rule="evenodd" d="{poly_to_svg_path(BAT_FRAME)}" fill="#fff"/>
          </svg>
          <span class="txt-sh" style="position:absolute;left:0;right:7px;top:0;bottom:0;display:flex;align-items:center;justify-content:center;font:800 italic 24px/1 SairaEBI;">96</span>
        </div>
        <!-- Flight time -->
        <span class="txt-sh" style="font:800 italic 38px/1 SairaEBI;">15'20"</span>
        <!-- RC / HD Signal -->
        <div style="display:flex;flex-direction:column;gap:4px;">
          <div style="display:flex;align-items:center;gap:8px;">
            <span class="txt-sh" style="font:700 italic 18px/1 SairaBI;width:24px;">RC</span>
            <svg class="svg-sh" width="34" height="18" viewBox="0 0 34 18">{sig_svg}</svg>
          </div>
          <div style="display:flex;align-items:center;gap:8px;">
            <span class="txt-sh" style="font:700 italic 18px/1 SairaBI;width:24px;">HD</span>
            <svg class="svg-sh" width="34" height="18" viewBox="0 0 34 18">{sig_svg}</svg>
          </div>
        </div>
        <!-- Bitrate -->
        <div style="display:flex;flex-direction:column;align-items:center;">
          <span class="txt-sh" style="font:800 italic 28px/0.95 SairaEBI;">50</span>
          <span class="txt-sh" style="font:700 italic 16px/1 SairaBI;">Mbps</span>
        </div>
        <!-- Vision -->
        <svg class="svg-sh" width="54" height="40" viewBox="0 0 46 32"><path d="{poly_to_svg_path(VISION)}" fill="#fff"/></svg>
        <!-- GNSS -->
        <div style="position:relative;width:70px;height:40px;display:flex;align-items:center;">
          <svg class="svg-sh" width="42" height="40" viewBox="0 0 86 86">
            <path d="{poly_to_svg_path(ANT_DISH)}" fill="#fff"/>
            <path d="{poly_to_svg_path(ANT_ARCS)}" fill="#fff"/>
          </svg>
          <span class="txt-sh" style="position:absolute;left:44px;top:-4px;font:800 italic 21px/1 SairaEBI;">20</span>
        </div>
        <!-- Goggles -->
        <div style="display:flex;align-items:center;gap:11px;">
          <svg class="svg-sh" width="58" height="33" viewBox="0 0 186 104">
            <path fill-rule="evenodd" d="{poly_to_svg_path(GOGGLES)}" fill="#fff"/>
          </svg>
          <span class="txt-sh" style="font:800 italic 35px/1 SairaEBI;">100%</span>
        </div>
      </div>
    </div></body></html>"""


def o4_html() -> str:
    sig_svg = "".join(
        f'<path d="{poly_to_svg_path(b)}" fill="#fff"/>' for b in SIG_BARS
    )
    return f"""<!doctype html><html><head><style>{font_css()}</style></head><body>
    <div class="osd">
      <div style="position:absolute;right:88px;top:132px;display:flex;align-items:center;gap:14px;">
        <span style="width:14px;height:14px;border-radius:50%;background:#f31628;box-shadow:0 1px 3px rgba(0,0,0,0.8);display:inline-block;"></span>
        <span class="txt-sh" style="font:800 italic 28px/1 SairaEBI;">02:13</span>
      </div>

      {gimbal_html()}

      <!-- Bottom-left O4 -->
      <div style="position:absolute;left:88px;bottom:48px;display:flex;align-items:flex-end;gap:40px;">
        <div style="display:flex;flex-direction:column;">
          <span class="txt-sh" style="font:700 italic 27px/1.1 SairaBI;">68 KM/H</span>
          <span class="txt-sh" style="font:800 italic 40px/0.95 SairaEBI;">ACRO</span>
        </div>
        <span class="txt-sh" style="font:800 italic 40px/0.95 SairaEBI;">H 75m</span>
      </div>

      <!-- Bottom-right O4 -->
      <div style="position:absolute;right:88px;bottom:48px;display:flex;align-items:center;gap:26px;">
        <div style="display:flex;align-items:center;gap:12px;">
          <svg class="svg-sh" width="26" height="28" viewBox="0 0 24 24"><path d="{poly_to_svg_path(O4_CRAFT)}" fill="#fff"/></svg>
          <span class="txt-sh" style="font:800 italic 37px/1 SairaEBI;">24.7V</span>
        </div>
        <div style="display:flex;flex-direction:column;gap:4px;">
          <div style="display:flex;align-items:center;gap:8px;">
            <span class="txt-sh" style="font:700 italic 18px/1 SairaBI;width:24px;">RC</span>
            <svg class="svg-sh" width="34" height="18" viewBox="0 0 34 18">{sig_svg}</svg>
          </div>
          <div style="display:flex;align-items:center;gap:8px;">
            <span class="txt-sh" style="font:700 italic 18px/1 SairaBI;width:24px;">HD</span>
            <svg class="svg-sh" width="34" height="18" viewBox="0 0 34 18">{sig_svg}</svg>
          </div>
        </div>
        <div style="display:flex;flex-direction:column;align-items:center;">
          <span class="txt-sh" style="font:800 italic 28px/0.95 SairaEBI;">50</span>
          <span class="txt-sh" style="font:700 italic 16px/1 SairaBI;">Mbps</span>
        </div>
        <div style="display:flex;align-items:center;gap:11px;">
          <svg class="svg-sh" width="58" height="33" viewBox="0 0 186 104">
            <path fill-rule="evenodd" d="{poly_to_svg_path(GOGGLES)}" fill="#fff"/>
          </svg>
          <span class="txt-sh" style="font:800 italic 35px/1 SairaEBI;">100%</span>
        </div>
      </div>
    </div></body></html>"""


def simple_html() -> str:
    return f"""<!doctype html><html><head><style>{font_css()}
    .simp {{
      font: 700 46px/1 DejaVuB, sans-serif;
      color: #fff;
      -webkit-text-stroke: 2px rgba(0,0,0,0.85);
      paint-order: stroke fill;
      text-shadow: 0 3px 6px rgba(0,0,0,0.92);
    }}
    </style></head><body>
    <div class="osd">
      <div style="position:absolute;left:96px;right:96px;bottom:76px;display:flex;justify-content:space-between;align-items:center;">
        <span class="simp">3.97V</span>
        <span class="simp">68 KM/H</span>
        <span class="simp">75 M</span>
      </div>
    </div></body></html>"""


def bake_betaflight(out_rle: Path):
    bfont = (MOVIE / "bfont.bin").read_bytes()
    cw, ch = 12, 18
    cols, rows = 30, 16
    grid_img = Image.new("RGBA", (cols * cw, rows * ch), (0, 0, 0, 0))
    px = grid_img.load()

    def draw_glyphs(r: int, c: int, codes):
        for ci, code in enumerate(codes):
            if code <= 0 or code == 0x20 or code * 54 + 54 > len(bfont):
                continue
            gx = (c + ci) * cw
            gy = r * ch
            base = code * 54
            for r0 in range(ch):
                for c0 in range(cw):
                    b = bfont[base + r0 * 3 + (c0 >> 2)]
                    v = (b >> (6 - 2 * (c0 & 3))) & 3
                    if v == 0:
                        px[gx + c0, gy + r0] = (0, 0, 0, 255)
                    elif v == 2:
                        px[gx + c0, gy + r0] = (255, 255, 255, 255)

    def draw_str(r: int, c: int, s: str):
        draw_glyphs(r, c, [ord(ch0) for ch0 in s])

    draw_str(0, 0, "ACRO")
    draw_str(0, 20, "LEONIDAFPV")
    draw_glyphs(1, 0, [0x7F, 0x37, 0x35, 0x0C])   # alt 75m
    draw_glyphs(1, 24, [0x36, 0x38, 0x9E])         # 68 km/h
    draw_glyphs(7, 8, [0x13])
    draw_glyphs(7, 21, [0x13])
    draw_glyphs(13, 1, [0x95, 0x32, 0x33, 0x2E, 0x38, 0x06])  # 23.8V
    draw_glyphs(13, 24, [0x32, 0x38, 0x2E, 0x34, 0x9A])       # 28.4A
    draw_str(14, 10, "LEONIDAFPV")
    draw_glyphs(14, 24, [0x32, 0x36, 0x30, 0x07])  # 260mAh
    draw_glyphs(15, 0, [0x95, 0x33, 0x2E, 0x39, 0x37, 0x06])  # 3.97V
    draw_str(15, 24, "01:42")

    hi = grid_img.resize((1920, 1080), Image.NEAREST)
    lo = hi.resize((640, 360), Image.LANCZOS)
    out_rle.write_bytes(encode_rle(lo))
    print(f"wrote {out_rle.name}: {out_rle.stat().st_size} bytes")


def tricks_html() -> str:
    def asset_uri(folder: str, name: str) -> str:
        raw = (COMBO_ASSETS / folder / f"{name}.png").read_bytes()
        return f"data:image/png;base64,{base64.b64encode(raw).decode('ascii')}"

    # Matches Osd.hx::drawTricks / drawComboArt / drawTrickList (TRICK_ART = 0.6 at 1920x1080)
    sc = 0.6
    right = 1920.0 - 150.0  # clears DJI gimbal ladder & top-right REC/storage lines
    top = 158.0
    bw, bh = 640.0 * sc, 253.0 * sc
    bx = right - bw
    mid = top + bh * 0.5
    combo_w, combo_h = 345.0 * sc, 157.0 * sc
    x3_w, x3_h = 212.0 * sc, 197.0 * sc
    x3_cx = right + 24.0 * sc - x3_w * 0.5
    x3_cy = mid - 26.0 * sc
    tag_w, tag_h = 250.0 * sc, 145.0 * sc
    tag_x = right - tag_w
    tag_y = top + bh - 20.0 * sc
    badge_w, badge_h = 429.0 * 0.44, 360.0 * 0.44

    return f"""<!doctype html><html><head><style>{font_css()}
    .combo-txt {{
      font-family: 'SairaEBI', sans-serif;
      font-weight: 800;
      font-style: italic;
      color: #fff;
      text-shadow: 0 3px 4px rgba(14,8,18,0.92), 0 0 2px rgba(14,8,18,0.95);
    }}
    </style></head><body>
    <div class="osd">
      <!-- Top-left score + best (separate lines) + trick stickers (below Betaflight row 1) -->
      <div style="position:absolute;left:48px;top:142px;display:flex;flex-direction:column;align-items:flex-start;">
        <div class="combo-txt" style="font-size:26px;line-height:1.05;letter-spacing:0.5px;">SCORE 12,450</div>
        <div class="combo-txt" style="font-size:20px;line-height:1.05;letter-spacing:0.5px;color:#FF8A3D;opacity:0.90;margin-top:2px;">HIGH SCORE 8,063</div>
        <img src="{asset_uri('tricks', 'split-s')}" style="margin-top:8px;height:{96.0 * sc * 1.15:.1f}px;width:auto;" />
        <img src="{asset_uri('tricks', 'roll')}" style="margin-top:4px;height:{96.0 * sc * 0.85:.1f}px;width:auto;opacity:0.86;" />
      </div>

      <!-- Top-right Vice combo banner + x3 + points-tag (matches Osd.hx drawComboArt) -->
      <img src="{asset_uri('hud', 'vi-badge')}" style="position:absolute;left:{right - badge_w * 0.85:.1f}px;top:{top - 48.0:.1f}px;width:{badge_w:.1f}px;height:{badge_h:.1f}px;opacity:0.26;" />
      <img src="{asset_uri('hud', 'banner')}" style="position:absolute;left:{bx:.1f}px;top:{top:.1f}px;width:{bw:.1f}px;height:{bh:.1f}px;" />
      <img src="{asset_uri('hud', 'combo-word')}" style="position:absolute;left:{bx + 70.0 * sc:.1f}px;top:{mid - combo_h * 0.5 - 4.0 * sc:.1f}px;width:{combo_w:.1f}px;height:{combo_h:.1f}px;" />
      <img src="{asset_uri('hud', 'x3')}" style="position:absolute;left:{x3_cx - x3_w * 0.5:.1f}px;top:{x3_cy - x3_h * 0.5:.1f}px;width:{x3_w:.1f}px;height:{x3_h:.1f}px;" />
      <img src="{asset_uri('hud', 'points-tag')}" style="position:absolute;left:{tag_x:.1f}px;top:{tag_y:.1f}px;width:{tag_w:.1f}px;height:{tag_h:.1f}px;" />
      <div class="combo-txt" style="position:absolute;left:{tag_x:.1f}px;top:{tag_y + tag_h * 0.5 - 19.0:.1f}px;width:{tag_w:.1f}px;text-align:center;font-size:32px;line-height:1;transform:rotate(-6.5deg);">1,250</div>
    </div></body></html>"""


def a1_html() -> str:
    def data_uri(name: str) -> str:
        raw = (MOVIE / name).read_bytes()
        b64 = base64.b64encode(raw).decode("ascii")
        return f"data:font/ttf;base64,{b64}"

    src_html = (A1_SRC / "index.html").read_text(encoding="utf-8")
    src_css = (A1_SRC / "osd.css").read_text(encoding="utf-8")
    start = src_html.index('<div id="osd-root"')
    end = src_html.index("</main>")
    canvas_inner = src_html[start:end]
    return f"""<!doctype html><html><head><meta charset="utf-8"><style>
    @font-face {{ font-family: 'Chakra Petch'; src: url('{data_uri("ChakraPetch-Bold.ttf")}') format('truetype'); font-weight: 700; font-style: normal; }}
    @font-face {{ font-family: 'Chakra Petch'; src: url('{data_uri("ChakraPetch-Bold.ttf")}') format('truetype'); font-weight: 600; font-style: normal; }}
    @font-face {{ font-family: 'Chakra Petch'; src: url('{data_uri("ChakraPetch-Bold.ttf")}') format('truetype'); font-weight: 500; font-style: normal; }}
    @font-face {{ font-family: 'Chakra Petch'; src: url('{data_uri("ChakraPetch-BoldItalic.ttf")}') format('truetype'); font-weight: 700; font-style: italic; }}
    @font-face {{ font-family: 'Chakra Petch'; src: url('{data_uri("ChakraPetch-BoldItalic.ttf")}') format('truetype'); font-weight: 600; font-style: italic; }}
    {src_css}
    html, body {{
      width: 1080px !important;
      height: 1080px !important;
      margin: 0 !important;
      padding: 0 !important;
      background: transparent !important;
      overflow: hidden !important;
    }}
    .studio {{
      width: 1080px !important;
      height: 1080px !important;
      background: transparent !important;
      display: block !important;
    }}
    #osd-root {{
      position: relative !important;
      width: 1080px !important;
      height: 1080px !important;
      background: transparent !important;
      border: none !important;
      box-shadow: none !important;
      transform: none !important;
    }}
    #el-pip, #el-notification, #el-home-point, #el-nav-point, #el-fpv-horizon, #el-downward-sensing, #sig-light, .backdrop {{
      display: none !important;
    }}
    </style></head><body>
      <div class="studio theme-freemotion">
        {canvas_inner}
      </div>
    </body></html>"""


def main():
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    bake_betaflight(OUT_DIR / "osd_ov_betaflight.rle")

    tmp_png = OUT_DIR / "_tmp_osd.png"
    pages = [
        ("osd_ov_avata2.rle", avata2_html()),
        ("osd_ov_o4.rle", o4_html()),
        ("osd_ov_simple.rle", simple_html()),
        ("osd_ov_tricks.rle", tricks_html()),
    ]
    with sync_playwright() as p:
        browser = p.chromium.launch()
        page = browser.new_page(viewport={"width": 1920, "height": 1080}, device_scale_factor=1)
        for name, html in pages:
            page.set_content(html, wait_until="load")
            page.evaluate("() => document.fonts.ready")
            page.screenshot(path=str(tmp_png), omit_background=True)
            im = Image.open(tmp_png).convert("RGBA").resize((640, 360), Image.LANCZOS)
            rle_path = OUT_DIR / name
            rle_path.write_bytes(encode_rle(im))
            print(f"wrote {name}: {rle_path.stat().st_size} bytes")

        # 1:1 1080x1080 Antigravity A1 preview -> 360x360 RLE
        page_a1 = browser.new_page(viewport={"width": 1080, "height": 1080}, device_scale_factor=1)
        page_a1.set_content(a1_html(), wait_until="load")
        page_a1.evaluate("() => document.fonts.ready")
        page_a1.screenshot(path=str(tmp_png), omit_background=True)
        im_a1 = Image.open(tmp_png).convert("RGBA").resize((360, 360), Image.LANCZOS)
        rle_a1 = OUT_DIR / "osd_ov_a1.rle"
        rle_a1.write_bytes(encode_rle(im_a1))
        print(f"wrote {rle_a1.name}: {rle_a1.stat().st_size} bytes")
        browser.close()
    tmp_png.unlink(missing_ok=True)


if __name__ == "__main__":
    main()

"""Bake 24-frame 3D Radiomaster Boxer sprite sheet + RLE + projected gimbal metadata from boxer-radio.glb.

Usage (from anywhere):
  python LeonidaFPV/tools/bake_radio_sheet.py

Outputs:
  LeonidaFPV/mod/movie/radio_boxer.png         (2048x1092, 4x3 grid of 512x364 transparent RGBA frames)
  LeonidaFPV/mod/src/hero_assets/radio_boxer.rle (matching hero_tex.rs::decode_rle)
  LeonidaFPV/mod/movie/RadioBoxerMeta.hx       (normalized projected stick/ring/dial coords per frame)
"""

import base64
import functools
import http.server
import io
import socketserver
import struct
import threading
from pathlib import Path

from PIL import Image
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent.parent
MODELS_DIR = ROOT.parent / "design" / "menu-prototype"
MOVIE_DIR = ROOT / "mod" / "movie"
RLE_PATH = ROOT / "mod" / "src" / "hero_assets" / "radio_boxer.rle"
META_PATH = MOVIE_DIR / "RadioBoxerMeta.hx"

FW, FH = 512, 364
COLS, ROWS = 4, 3
FRAMES = COLS * ROWS

# Exact presets copied from design/menu-prototype/index.html lines 595-605
PRESETS = {
    "hero":       ([ 0.055, -0.055, 0.315], [ 0.004, 0.006, 0.015]),
    "rotate":     ([-0.045, -0.068, 0.255], [ 0.000, 0.008, 0.020]),
    "center":     ([ 0.042, -0.052, 0.305], [ 0.000, 0.006, 0.016]),
    "leftUp":     ([-0.118, -0.062, 0.165], [-0.046, 0.012, 0.022]),
    "leftRight":  ([-0.095, -0.042, 0.172], [-0.042, 0.012, 0.022]),
    "rightUp":    ([ 0.118, -0.062, 0.165], [ 0.046, 0.012, 0.022]),
    "rightRight": ([ 0.095, -0.042, 0.172], [ 0.042, 0.012, 0.022]),
    "dial":       ([-0.056,  0.028, 0.162], [-0.026, 0.052, 0.022]),
    "compact":    ([ 0.032, -0.045, 0.340], [ 0.000, 0.002, 0.015]),
}

import math

def lerp_cam(a_name, b_name, t):
    pa, ta = PRESETS[a_name]
    pb, tb = PRESETS[b_name]
    pos = [pa[i] + (pb[i] - pa[i]) * t for i in range(3)]
    pos[2] += math.sin(t * math.pi) * 0.025  # exact arc lift from index.html:683
    tgt = [ta[i] + (tb[i] - ta[i]) * t for i in range(3)]
    return pos, tgt

# 12 high-resolution frames (4x3 of 512x364): 9 primary poses + 3 calibration transition midpoints
FRAME_SPECS = [
    ("hero",             *PRESETS["hero"]),                    # 0
    ("rotate",           *PRESETS["rotate"]),                  # 1
    ("center",           *PRESETS["center"]),                  # 2
    ("leftUp",           *PRESETS["leftUp"]),                  # 3
    ("leftRight",        *PRESETS["leftRight"]),               # 4
    ("rightUp",          *PRESETS["rightUp"]),                 # 5
    ("rightRight",       *PRESETS["rightRight"]),              # 6
    ("dial",             *PRESETS["dial"]),                    # 7
    ("compact",          *PRESETS["compact"]),                 # 8
    ("center_leftUp_1",  *lerp_cam("center", "leftUp", 0.50)), # 9
    ("center_rightUp_1", *lerp_cam("center", "rightUp", 0.50)),# 10
    ("center_dial_1",    *lerp_cam("center", "dial", 0.50)),   # 11
]

assert len(FRAME_SPECS) == FRAMES

BAKE_HTML = """<!DOCTYPE html>
<html>
<head><meta charset="utf-8"></head>
<body style="margin:0;background:transparent">
<script type="importmap">
{ "imports": { "three": "https://unpkg.com/three@0.170.0/build/three.module.js", "three/addons/": "https://unpkg.com/three@0.170.0/examples/jsm/" } }
</script>
<script type="module">
import * as THREE from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { RoomEnvironment } from 'three/addons/environments/RoomEnvironment.js';

const W = %d, H = %d;
const canvas = document.createElement('canvas');
canvas.width = W; canvas.height = H;
document.body.appendChild(canvas);
const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, alpha: true, preserveDrawingBuffer: true });
renderer.setSize(W, H, false);
renderer.setClearColor(0x000000, 0);
renderer.toneMapping = THREE.ACESFilmicToneMapping;
renderer.toneMappingExposure = 1.15;

const scene = new THREE.Scene();
scene.environment = new THREE.PMREMGenerator(renderer).fromScene(new RoomEnvironment(), 0.04).texture;
scene.environmentIntensity = 0.85;

// Exact 3-light rig from design/menu-prototype/index.html lines 590-592
const key  = new THREE.DirectionalLight(0xfff4ea, 2.4); key.position.set(0.18, 0.25, 0.35); scene.add(key);
const rim  = new THREE.DirectionalLight(0x38d9f5, 1.8); rim.position.set(-0.28, 0.14, 0.10); scene.add(rim);
const warm = new THREE.DirectionalLight(0xff3d8b, 1.2); warm.position.set(0.24, -0.22, 0.12); scene.add(warm);

const cam = new THREE.PerspectiveCamera(30, W / H, 0.01, 5);
const loader = new GLTFLoader();

function proj(worldVec) {
  const v = worldVec.clone().project(cam);
  return [(v.x + 1) * 0.5, (1 - v.y) * 0.5];
}

function measureStick(grp) {
  const savedRot = grp.rotation.clone();
  grp.rotation.set(0, 0, 0);
  grp.updateMatrixWorld(true);
  const pBase = new THREE.Vector3(0, 0, 0).applyMatrix4(grp.matrixWorld);
  const pTip0 = new THREE.Vector3(0, 0, 0.0265).applyMatrix4(grp.matrixWorld);

  // +nx (stickTilt.rotation.y = +0.44)
  grp.rotation.set(0, 0.44, 0);
  grp.updateMatrixWorld(true);
  const pRx = new THREE.Vector3(0, 0, 0.0265).applyMatrix4(grp.matrixWorld);

  // +ny (stickTilt.rotation.x = +0.44)
  grp.rotation.set(0.44, 0, 0);
  grp.updateMatrixWorld(true);
  const pRy = new THREE.Vector3(0, 0, 0.0265).applyMatrix4(grp.matrixWorld);

  grp.rotation.copy(savedRot);
  grp.updateMatrixWorld(true);

  const b = proj(pBase), t0 = proj(pTip0), tx = proj(pRx), ty = proj(pRy);
  return [b[0], b[1], t0[0], t0[1], tx[0] - t0[0], tx[1] - t0[1], ty[0] - t0[0], ty[1] - t0[1]];
}

function measureRing(cx, cy, cz, r) {
  const c  = proj(new THREE.Vector3(cx, cy, cz));
  const px = proj(new THREE.Vector3(cx + r, cy, cz));
  const py = proj(new THREE.Vector3(cx, cy + r, cz));
  const rx = Math.hypot(px[0] - c[0], px[1] - c[1]);
  const ry = Math.hypot(py[0] - c[0], py[1] - c[1]);
  return [c[0], c[1], rx, ry];
}

window.renderFrames = async (specs) => {
  const gltf = await loader.loadAsync('/assets/models/boxer-radio.glb');
  const root = gltf.scene;
  scene.add(root);

  const stickL = root.getObjectByName('StickLeft');
  const stickR = root.getObjectByName('StickRight');
  const dialL  = root.getObjectByName('DialLeft');

  // Hide dynamic stick tops/stems so AS3 draws interactive 3D-projected metallic sticks + cyan highlights
  if (stickL) stickL.visible = false;
  if (stickR) stickR.visible = false;

  const images = [];
  const metas = [];
  for (const [name, pos, tgt] of specs) {
    cam.position.set(pos[0], pos[1], pos[2]);
    cam.lookAt(tgt[0], tgt[1], tgt[2]);
    cam.updateMatrixWorld(true);
    root.updateMatrixWorld(true);

    renderer.render(scene, cam);
    images.push(canvas.toDataURL('image/png'));

    const ml = measureStick(stickL);
    const mr = measureStick(stickR);
    const rl = measureRing(-0.050, 0.012, 0.0235, 0.0292);
    const rr = measureRing( 0.050, 0.012, 0.0235, 0.0292);
    const rd = measureRing(-0.027, 0.0594, 0.027, 0.0095);
    metas.push([].concat(ml, rl, mr, rr, rd).map(v => +v.toFixed(5)));
  }
  return { images, metas };
};
window.__ready = true;
</script>
</body>
</html>
""" % (FW, FH)


class QuietHandler(http.server.SimpleHTTPRequestHandler):
    def do_GET(self):
        if self.path == "/bake_radio.html":
            data = BAKE_HTML.encode("utf-8")
            self.send_response(200)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)
            return
        super().do_GET()

    def log_message(self, format, *args):
        pass


def encode_rle(img: Image.Image) -> bytes:
    """Encode an RGBA Image using the exact RLE format expected by hero_tex.rs::decode_rle."""
    img = img.convert("RGBA")
    w, h = img.size
    raw = img.tobytes()
    out = bytearray(struct.pack("<HH", w, h))

    n_px = w * h
    i = 0
    while i < n_px:
        off = i * 4
        if raw[off + 3] == 0:
            # Skip run of fully transparent pixels
            cnt = 0
            while i < n_px and cnt < 65535 and raw[i * 4 + 3] == 0:
                i += 1
                cnt += 1
            out.append(0)
            out.extend(struct.pack("<H", cnt))
        else:
            # Copy run of opaque/translucent pixels
            start = i
            cnt = 0
            while i < n_px and cnt < 255 and raw[i * 4 + 3] != 0:
                i += 1
                cnt += 1
            out.append(cnt)
            out.extend(raw[start * 4 : i * 4])
    return bytes(out)


def write_meta_hx(metas):
    rows = []
    for idx, m in enumerate(metas):
        name = FRAME_SPECS[idx][0]
        vals = ", ".join(f"{v:.5f}" for v in m)
        rows.append(f"\t\t[{vals}], // {idx}: {name}")
    hx = (
        "// Auto-generated by tools/bake_radio_sheet.py from boxer-radio.glb.\n"
        "// Each row has 28 normalized [0..1] coords in 280x200 frame space:\n"
        "// [0..7] L stick (baseX, baseY, tipX, tipY, dRxX, dRxY, dRyX, dRyY)\n"
        "// [8..11] L gimbal ring (cx, cy, rx, ry)\n"
        "// [12..19] R stick (baseX, baseY, tipX, tipY, dRxX, dRxY, dRyX, dRyY)\n"
        "// [20..23] R gimbal ring (cx, cy, rx, ry)\n"
        "// [24..27] Dial ring (cx, cy, rx, ry)\n"
        "class RadioBoxerMeta {\n"
        f"\tpublic static inline var FRAME_W:Float = {FW}.0;\n"
        f"\tpublic static inline var FRAME_H:Float = {FH}.0;\n"
        f"\tpublic static inline var COLS:Int = {COLS};\n"
        "\tpublic static var FRAMES:Array<Array<Float>> = [\n"
        + "\n".join(rows)
        + "\n\t];\n}\n"
    )
    META_PATH.write_text(hx, encoding="utf-8")


def main():
    MOVIE_DIR.mkdir(parents=True, exist_ok=True)
    RLE_PATH.parent.mkdir(parents=True, exist_ok=True)
    handler = functools.partial(QuietHandler, directory=str(MODELS_DIR))
    with socketserver.TCPServer(("127.0.0.1", 0), handler) as httpd:
        port = httpd.server_address[1]
        t = threading.Thread(target=httpd.serve_forever, daemon=True)
        t.start()

        with sync_playwright() as p:
            browser = p.chromium.launch(
                headless=True,
                args=[
                    "--use-gl=angle",
                    "--use-angle=swiftshader",
                    "--enable-webgl",
                    "--ignore-gpu-blocklist",
                ],
            )
            page = browser.new_page(viewport={"width": FW, "height": FH})
            page.goto(f"http://127.0.0.1:{port}/bake_radio.html")
            page.wait_for_function("() => window.__ready === true", timeout=30000)

            print(f"Baking {FRAMES} Boxer 3D frames ({FW}x{FH})...", flush=True)
            res = page.evaluate("(specs) => window.renderFrames(specs)", FRAME_SPECS)
            sheet = Image.new("RGBA", (COLS * FW, ROWS * FH), (0, 0, 0, 0))
            for idx, url in enumerate(res["images"]):
                raw = base64.b64decode(url.split(",", 1)[1])
                frame = Image.open(io.BytesIO(raw)).convert("RGBA")
                # Premultiply check? WebGL alpha:true writes straight RGBA cleanly in canvas.toDataURL
                sheet.paste(frame, ((idx % COLS) * FW, (idx // COLS) * FH))

            png_dest = MOVIE_DIR / "radio_boxer.png"
            sheet.save(png_dest, optimize=True)
            rle_bytes = encode_rle(sheet)
            RLE_PATH.write_bytes(rle_bytes)
            write_meta_hx(res["metas"])

            print(f"Wrote {png_dest} ({png_dest.stat().st_size:,} bytes)", flush=True)
            print(f"Wrote {RLE_PATH} ({len(rle_bytes):,} bytes)", flush=True)
            print(f"Wrote {META_PATH}", flush=True)
            browser.close()
        httpd.shutdown()


if __name__ == "__main__":
    main()

"""Bake transparent 24-frame 3D turntable sprite sheets from prototype GLBs for Scaleform MenuPanel.hx.

Usage (from anywhere):
  python tools/bake_hero_sheets.py            all of them
  python tools/bake_hero_sheets.py era mojito  only the sheets whose name contains one of these
  python tools/bake_hero_sheets.py mavic3=<its glb>  a model that is not in the repository
  (gta=<glb> is the game's own drone, prop_am_ld_bj_drone_dzy_01a in levels.rpf, made with `vicerpf convert`)
Outputs:
  mod/movie/hero_avata2.png
  mod/movie/hero_five.png
  mod/movie/hero_whoop75.png
  mod/movie/hero_whoop65.png
  mod/movie/hero_era.png, hero_era_nano.png, hero_chupito.png, hero_mojito.png, drawn from the same
  procedural meshes the game shows
  mod/src/hero_assets/<the same names>.rle, which the mod uploads
Each sheet is 3000x1400: a 6x4 grid of 500x350 transparent RGBA frames, rendered at twice that.
MenuPanel.hx has the same frame size: change both together.
"""

import base64
import json
import functools
import http.server
import io
import os
import socketserver
import struct
import sys
import threading
from pathlib import Path

from PIL import Image
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent.parent
MODELS_DIR = ROOT.parent / "design" / "menu-prototype"
OUT_DIR = ROOT / "mod" / "movie"

MODELS = [
    ("avata-2.glb", "hero_avata2.png"),
    ("freestyle-5.glb", "hero_five.png"),
    ("whoop-75.glb", "hero_whoop75.png"),
    ("whoop-65.glb", "hero_whoop65.png"),
]

# Generated aircraft: sheet, module, which of its parts is the complete aircraft.
MESHES = [("hero_era.png", "era", 3), ("hero_era_nano.png", "era", 5),
          ("hero_chupito.png", "chupito", -1), ("hero_mojito.png", "mojito", -1)]
# sRGB. The game takes these from its colour atlas (tools/zdr/glb2zdr.py) or a packed UV.
FINISHES = {"black": (24, 24, 26), "matte_black": (30, 30, 32), "graphite_foam": (52, 54, 58), "grey": (120, 122, 126),
            "olive": (112, 112, 62), "green_base": (20, 96, 52), "led_green": (60, 255, 130), "amber_core": (255, 176, 40)}
GLOW = {"led_green", "amber_core"}

OW, OH = 500, 350
FW, FH = OW * 2, OH * 2
COLS, ROWS = 6, 4
FRAMES = COLS * ROWS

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

const scene = new THREE.Scene();
scene.environment = new THREE.PMREMGenerator(renderer).fromScene(new RoomEnvironment(), 0.04).texture;
const key = new THREE.DirectionalLight(0xffe2cc, 2.2); key.position.set(2, 3, 2); scene.add(key);
const rim = new THREE.DirectionalLight(0xff5aa0, 1.6); rim.position.set(-3, 1, -2); scene.add(rim);
const fill = new THREE.AmbientLight(0xffffff, 0.25); scene.add(fill);

const camera = new THREE.PerspectiveCamera(32, W / H, 0.01, 50);
const loader = new GLTFLoader();

window.renderTurntable = async (file, frames) => {
  const gltf = await loader.loadAsync('/assets/models/' + file);
  const obj = gltf.scene;
  const stray = [];
  obj.traverse(o => { if (/_Text$/i.test(o.name)) stray.push(o); });
  stray.forEach(o => o.parent.remove(o));

  obj.position.set(0, 0, 0);
  obj.updateMatrixWorld(true);
  const box = new THREE.Box3().setFromObject(obj);
  const size = box.getSize(new THREE.Vector3());
  const c = box.getCenter(new THREE.Vector3());
  obj.position.sub(c);

  const pivot = new THREE.Group();
  pivot.add(obj);
  scene.add(pivot);

  const r = size.length() / 2;
  camera.near = r * 0.01; camera.far = r * 20; camera.updateProjectionMatrix();
  camera.position.set(r * 1.68, r * 1.05, r * 1.98);
  camera.lookAt(0, 0, 0);

  const out = [];
  for (let i = 0; i < frames; i++) {
    pivot.rotation.y = (i / frames) * Math.PI * 2;
    renderer.render(scene, camera);
    out.push(canvas.toDataURL('image/png'));
  }
  scene.remove(pivot);
  return out;
};
window.__ready = true;
</script>
</body>
</html>
""" % (FW, FH)


def mesh_glb(module, index):
    """A GLB of one generated aircraft, millimetres and Z up in, metres and Y up out."""
    for d in ("era", "chupito", "mojito", "whoops", "zdr"):
        path = str(ROOT / "tools" / d)
        if path not in sys.path:
            sys.path.append(path)
    import importlib
    from glb2zdr import ATLAS
    mod = importlib.import_module(module)
    mesh = list(mod.parts() if hasattr(mod, "parts") else mod.build())[index]
    linear = lambda c: (c / 255 / 12.92) if c <= 10 else ((c / 255 + 0.055) / 1.055) ** 2.4
    turn = lambda v, k: (v[0] * k, v[2] * k, -v[1] * k)
    pos = [turn(v, 0.001) for v in mesh.positions]
    blob, views, accessors, prims, mats = bytearray(), [], [], [], []

    def add(data, kind, ctype, count, **extra):
        while len(blob) % 4:
            blob.append(0)
        views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(data)})
        blob.extend(data)
        accessors.append({"bufferView": len(views) - 1, "componentType": ctype, "count": count, "type": kind, **extra})
        return len(accessors) - 1

    p = add(b"".join(struct.pack("<3f", *v) for v in pos), "VEC3", 5126, len(pos),
            min=[min(v[k] for v in pos) for k in range(3)], max=[max(v[k] for v in pos) for k in range(3)])
    n = add(b"".join(struct.pack("<3f", *turn(v, 1)) for v in mesh.normals), "VEC3", 5126, len(pos))
    by = {}
    for face in mesh.faces:
        by.setdefault(mesh.colors[face[0]], []).append(face)
    for tag, faces in by.items():
        rgb = FINISHES.get(tag) or ATLAS[tag][0]
        colour = [linear(c) for c in rgb]
        mat = {"pbrMetallicRoughness": {"baseColorFactor": colour + [1], "metallicFactor": 0.0, "roughnessFactor": 0.55},
               "doubleSided": True}
        if tag in GLOW:
            mat["emissiveFactor"] = colour
        mats.append(mat)
        i = add(b"".join(struct.pack("<3I", *f) for f in faces), "SCALAR", 5125, len(faces) * 3)
        prims.append({"attributes": {"POSITION": p, "NORMAL": n}, "indices": i, "material": len(mats) - 1})
    while len(blob) % 4:
        blob.append(0)
    doc = {"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"mesh": 0}],
           "meshes": [{"primitives": prims}], "materials": mats, "accessors": accessors, "bufferViews": views,
           "buffers": [{"byteLength": len(blob)}]}
    text = json.dumps(doc).encode()
    text += b" " * (-len(text) % 4)
    return (struct.pack("<4sII", b"glTF", 2, 28 + len(text) + len(blob)) + struct.pack("<I4s", len(text), b"JSON") + text
            + struct.pack("<I4s", len(blob), b"BIN\0") + bytes(blob))


GENERATED = {}


class QuietHandler(http.server.SimpleHTTPRequestHandler):
    def do_GET(self):
        if self.path == "/bake.html":
            data = BAKE_HTML.encode("utf-8")
            self.send_response(200)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)
            return
        if self.path.rsplit("/", 1)[-1] in GENERATED:
            data = GENERATED[self.path.rsplit("/", 1)[-1]]
            self.send_response(200)
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)
            return
        super().do_GET()

    def log_message(self, format, *args):
        pass


def main():
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    wanted = [m for m in MODELS + [(s.replace(".png", ".glb"), s) for s, _, _ in MESHES]
              if len(sys.argv) < 2 or any(a in m[1] for a in sys.argv[1:])]
    for arg in sys.argv[1:]:
        if "=" in arg:
            name, path = arg.split("=", 1)
            GENERATED[f"hero_{name}.glb"] = Path(path).read_bytes()
            wanted.append((f"hero_{name}.glb", f"hero_{name}.png"))
    for sheet, module, index in MESHES:
        if (sheet.replace(".png", ".glb"), sheet) in wanted:
            GENERATED[sheet.replace(".png", ".glb")] = mesh_glb(module, index)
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
            page.goto(f"http://127.0.0.1:{port}/bake.html")
            page.wait_for_function("() => window.__ready === true", timeout=30000)

            for glb, out_name in wanted:
                print(f"Rendering {glb} ({FRAMES} frames @ {FW}x{FH})...", flush=True)
                urls = page.evaluate(f"([f, n]) => window.renderTurntable(f, n)", [glb, FRAMES])
                sheet = Image.new("RGBA", (COLS * OW, ROWS * OH), (0, 0, 0, 0))
                for idx, url in enumerate(urls):
                    raw = base64.b64decode(url.split(",", 1)[1])
                    frame = Image.open(io.BytesIO(raw)).convert("RGBA").resize((OW, OH), Image.LANCZOS)
                    col = idx % COLS
                    row = idx // COLS
                    sheet.paste(frame, (col * OW, row * OH))
                dest = OUT_DIR / out_name
                sheet.save(dest, optimize=True)
                print(f"  Wrote {dest.name}: {dest.stat().st_size:,} bytes", flush=True)
                from bake_radio_sheet import encode_rle
                rle = ROOT / "mod" / "src" / "hero_assets" / out_name.replace(".png", ".rle")
                rle.write_bytes(encode_rle(sheet))
                print(f"  Wrote {rle.name}: {rle.stat().st_size:,} bytes", flush=True)

            browser.close()
        httpd.shutdown()


if __name__ == "__main__":
    main()

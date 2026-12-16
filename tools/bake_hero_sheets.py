"""Bake transparent 24-frame 3D turntable sprite sheets from prototype GLBs for Scaleform MenuPanel.hx.

Usage (from anywhere):
  python tools/bake_hero_sheets.py
Outputs:
  mod/movie/hero_avata2.png
  mod/movie/hero_five.png
  mod/movie/hero_whoop75.png
  mod/movie/hero_whoop65.png
Each sheet is 1920x880 (6x4 grid of 320x220 transparent RGBA frames).
"""

import base64
import functools
import http.server
import io
import os
import socketserver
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

FW, FH = 320, 220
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
        super().do_GET()

    def log_message(self, format, *args):
        pass


def main():
    OUT_DIR.mkdir(parents=True, exist_ok=True)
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

            for glb, out_name in MODELS:
                print(f"Rendering {glb} ({FRAMES} frames @ {FW}x{FH})...", flush=True)
                urls = page.evaluate(f"([f, n]) => window.renderTurntable(f, n)", [glb, FRAMES])
                sheet = Image.new("RGBA", (COLS * FW, ROWS * FH), (0, 0, 0, 0))
                for idx, url in enumerate(urls):
                    raw = base64.b64decode(url.split(",", 1)[1])
                    frame = Image.open(io.BytesIO(raw)).convert("RGBA")
                    col = idx % COLS
                    row = idx // COLS
                    sheet.paste(frame, (col * FW, row * FH))
                dest = OUT_DIR / out_name
                sheet.save(dest, optimize=True)
                print(f"  Wrote {dest.name}: {dest.stat().st_size:,} bytes", flush=True)

            browser.close()
        httpd.shutdown()


if __name__ == "__main__":
    main()

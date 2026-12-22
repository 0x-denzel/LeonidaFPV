"""Convert the Mavic 3 Cine GLB into LeonidaFPV's four native .mesh parts.

Millimetres, X right, Y forward, Z up. The origin is the middle of the four motors; Z = 0 is where
the drone stands. The GLB is in centimetres with X right, Y up and the nose along -Z.

  python tools/quad/bake_mavic3.py --glb wm260_glb_0909.glb [--preview out.png]

The GLB came without a licence or an author, so it is not in the repository. Reads no game files.
"""
import argparse
import io
import math
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
for d in (HERE, HERE.parent / "whoops", HERE.parent / "zdr"):
    sys.path.insert(0, str(d))

from bake import encode
from bake_avata2 import accessor_array, node_world_matrices, read_glb_raw, reduce_fast, _dot, _face
from geometry import Mesh

OUT_DIR = HERE.parents[1] / "loader" / "quad"
NAMES = ("lfpv_mavic3_frame", "lfpv_mavic3_a", "lfpv_mavic3_b", "lfpv_mavic3_static")
# Flat patches of the game's colour atlas, as the ERA uses them.
FINISHES = {"black": (1340, 6428), "grey": (3175, 2767)}
ORIGIN_Z = 2.268   # GLB z of the middle of the motors, cm
GROUND_Y = -4.0    # GLB y of the ground: between the front feet and the rear ones
KEEP = 0.42        # share of the welded corners that stay

# Everything that turns, by motor. The rest of each motor group is its bell and stays on the arm.
TURNING = {3: range(4, 11), 1: (3, 4, 5, 6, 7, 8, 10), 2: range(4, 11), 4: range(4, 11)}
SHAFT = {3: "04", 1: "10", 2: "04", 4: "04"}   # the round ring whose middle is the shaft
BLADES = {3: ("08", "09"), 1: ("05", "07"), 2: ("09", "10"), 4: ("09", "10")}


def load(path):
    from PIL import Image

    gltf, data = read_glb_raw(path)
    mats = node_world_matrices(gltf)

    def picture(material):
        t = gltf["materials"][material]["pbrMetallicRoughness"]["baseColorTexture"]["index"]
        v = gltf["bufferViews"][gltf["images"][gltf["textures"][t]["source"]]["bufferView"]]
        o = v.get("byteOffset", 0)
        return np.array(Image.open(io.BytesIO(data[o : o + v["byteLength"]])).convert("RGB")).astype(int)

    pictures = {}
    parts = {}
    for ni, node in enumerate(gltf["nodes"]):
        if "mesh" not in node:
            continue
        pos, nrm, tri, rgb, base = [], [], [], [], 0
        for prim in gltf["meshes"][node["mesh"]]["primitives"]:
            m = prim["material"]
            if m not in pictures:
                pictures[m] = picture(m)
            a = prim["attributes"]
            p = accessor_array(gltf, data, a["POSITION"]).astype(float)
            n = accessor_array(gltf, data, a["NORMAL"]).astype(float)
            ix = accessor_array(gltf, data, prim["indices"]).reshape(-1, 3).astype(int)
            uv = accessor_array(gltf, data, a["TEXCOORD_0"]).astype(float)[ix].mean(1) % 1
            t = pictures[m]
            M = mats[ni]
            p = p @ M[:3, :3].T + M[:3, 3]
            n = n @ np.linalg.inv(M[:3, :3])
            n /= np.linalg.norm(n, axis=1, keepdims=True) + 1e-12
            pos.append(np.c_[p[:, 0], ORIGIN_Z - p[:, 2], p[:, 1] - GROUND_Y] * 10)
            nrm.append(np.c_[n[:, 0], -n[:, 2], n[:, 1]])
            tri.append(ix + base)
            rgb.append(t[(uv[:, 1] * t.shape[0]).astype(int), (uv[:, 0] * t.shape[1]).astype(int)])
            base += len(p)
        parts[node["name"]] = [np.vstack(pos), np.vstack(nrm), np.vstack(tri), np.vstack(rgb)]
    return parts


def swatch(rgb):
    r, _, b = rgb
    if r - b > 60:
        return "orange"
    level = sum(rgb) / 3
    return "black" if level < 45 else "dark" if level < 80 else "grey"


def shrink(out, part, keep, one_colour):
    """Weld a part, drop the corners that show least, and add it to `out`."""
    pos, nrm, tri, rgb = part
    tags = [swatch(c) for c in rgb]
    if one_colour:
        tags = [max(set(tags), key=tags.count)] * len(tri)
    points, attrs, faces, seen = [], [], [], {}
    for f, tag in zip(tri, tags):
        face = []
        for v in f:
            key = tuple(np.round(pos[v], 3))
            if key not in seen:
                seen[key] = len(points)
                points.append(tuple(pos[v] / 1000))
                attrs.append({})
            attrs[seen[key]][tuple(np.round(nrm[v], 4))] = tag
            face.append(seen[key])
        if len(set(face)) == 3:
            faces.append((tuple(face), tag))
    tag_of = {f: t for f, t in faces}
    left = [f for f, _ in faces]
    if keep < 1:
        left = reduce_fast(points, attrs, left, max(48, int(len(points) * keep)))
    cache = {}
    for f in left:
        fn = _face(*(points[j] for j in f))
        size = math.hypot(*fn)
        if size < 1e-14:
            continue
        unit = tuple(x / size for x in fn)
        tag = tag_of.get(f, tags[0])
        face = []
        for j in f:
            best = max(attrs[j], key=lambda n: _dot(n, unit))
            if _dot(best, unit) < 0.25:
                best = unit
            size = math.hypot(*best)
            best = tuple(x / size for x in best)
            if (j, best, tag) not in cache:
                cache[j, best, tag] = len(out.positions)
                out.positions.append(tuple(x * 1000 for x in points[j]))
                out.normals.append(best)
                out.colors.append(tag)
            face.append(cache[j, best, tag])
        out.faces.append(tuple(face))


def turn(part, about, rows):
    return [(part[0] - about) @ rows.T, part[1] @ rows.T, part[2], part[3]]


def upright(axis):
    """The shortest turn that brings `axis` to +Z, as rows."""
    x, y, z = axis
    k = 1 / (1 + z)
    return np.array([[1 - k * x * x, -k * x * y, -x], [-k * x * y, 1 - k * y * y, -y], [x, y, z]])


def build(path):
    parts = load(path)
    hubs, rotors, used = {}, {}, set()
    for motor in (3, 1, 2, 4):
        group = f"桨叶{motor}_"
        ring = parts[group + SHAFT[motor]][0]
        c = ring - ring.mean(0)
        axis = np.linalg.svd(c, full_matrices=False)[2][2]
        axis = axis if axis[2] > 0 else -axis
        hubs[motor] = (ring.min(0) + ring.max(0)) / 2
        names = [f"{group}{n:02d}" for n in TURNING[motor]]
        used.update(names)
        rotor = Mesh()
        rows = upright(axis)
        pitch = 0.0
        for name in names:
            part = turn(parts[name], hubs[motor], rows)
            blade = name[-2:] in BLADES[motor]
            shrink(rotor, part, 1 if blade else KEEP, not blade)
            if blade:
                # Which way it turns: the top of a blade faces back, away from where it goes.
                q = part[0][part[2]]
                n = np.cross(q[:, 1] - q[:, 0], q[:, 2] - q[:, 0])
                c = q.mean(1)
                r = np.hypot(c[:, 0], c[:, 1])
                top = (n[:, 2] > 0) & (r > 40)
                pitch -= ((n[:, 1] * c[:, 0] - n[:, 0] * c[:, 1]) / r)[top].sum()
        reach = max(math.hypot(x, y) for x, y, _ in rotor.positions)
        print(f"motor {motor}: hub {np.round(hubs[motor], 2)} mm, shaft leans {math.degrees(math.acos(axis[2])):.1f} deg, "
              f"radius {reach:.1f} mm, turns {'counter-clockwise' if pitch > 0 else 'clockwise'}")
        rotors[motor] = rotor
    frame = Mesh()
    for name, part in parts.items():
        if name not in used:
            shrink(frame, part, KEEP, True)
    a, b = rotors[3], rotors[1]   # front left and front right; the rear ones mirror them
    static = Mesh()
    static.instance(frame)
    for motor, blades in ((3, a), (1, b), (2, b), (4, a)):
        static.instance(blades, tuple(hubs[motor]))
    return frame, a, b, static


def preview(mesh, path):
    import bake_avata2 as old
    atlas = dict(old.z.ATLAS)
    old.z.ATLAS.update(black=((24, 24, 26), (0, 0)), grey=((120, 122, 126), (0, 0)))
    half = [tuple(v * 0.00055 for v in p) for p in mesh.positions]
    old.render_preview(half, mesh.normals, mesh.colors, mesh.faces, path)
    old.z.ATLAS.clear()
    old.z.ATLAS.update(atlas)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--glb", type=Path, required=True)
    ap.add_argument("--out", type=Path, default=OUT_DIR)
    ap.add_argument("--preview", type=Path)
    args = ap.parse_args()
    sys.stdout.reconfigure(encoding="utf-8")
    meshes = build(args.glb)
    args.out.mkdir(parents=True, exist_ok=True)
    for name, mesh in zip(NAMES, meshes):
        data = encode(name, mesh, packed_uv=FINISHES)
        (args.out / f"{name}.mesh").write_bytes(data)
        lo, hi = np.min(mesh.positions, 0), np.max(mesh.positions, 0)
        print(name, len(mesh.positions), "vertices", len(mesh.faces), "triangles", len(data), "bytes", np.round(lo, 1), np.round(hi, 1))
    if args.preview:
        preview(meshes[3], args.preview)


if __name__ == "__main__":
    main()

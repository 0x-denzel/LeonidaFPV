"""Convert dji-avata2.glb into LeonidaFPV's four native Avata 2 .mesh parts.

Frame convention (metres, right-handed): X right, Y forward, Z up, belly rests at Z = 0,
and the origin sits at the horizontal center of the four motor hubs.

Offline developer tool only: reads the authored GLB and writes LeonidaFPV/loader/quad/avata2_*.mesh.
Zero GTA VI game files are read or required.
"""
import argparse
import hashlib
import heapq
import json
import math
import struct
import sys
from pathlib import Path

import numpy as np

TOOLS_DIR = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(TOOLS_DIR / "zdr"))
sys.path.insert(0, str(TOOLS_DIR / "whoops"))

import glb2zdr as z
from glb2zdr import cull_words, pad
from geometry import Mesh, rz

DEFAULT_GLB = Path(
    r"C:\Users\user\Projects\DeraFPV\Content\VideoEdits\clean-cut-remotion\public\fpv-tricks\models\dji-avata2.glb"
)
OUT_DIR = Path(__file__).resolve().parents[2] / "loader" / "quad"

# Raw glTF world-space frame offsets (mm) measured from the 4 motor bells and belly floor:
# GLB uses +X = drone left, +Y = up, +Z = forward, scaled 0.001 at root node 10.
X0_MM = -0.7727
Y0_MM = 23.6285
Z0_MM = -42.8567

# Avata 2 motor hubs in metres (X right, Y forward, Z up above resting plane Z = 0).
# Measured in GLB: horizontal half-span 58.75 mm, fore/aft half-span 45.00 mm,
# rotor hub seated inside ducts (duct wall Z in [11.73, 32.15] mm, bell top 24.9 mm).
HUB_X_M = 0.05875
HUB_Y_M = 0.04500
HUB_Z_M = 0.02650
ROTOR_RADIUS_MM = 37.5  # ~3" prop inside 39.25 mm inner duct wall (1.75 mm tip clearance)

SWATCH_NAMES = list(z.ATLAS.keys())

# Per-node target vertex limits (after welding coincident corners) and ATLAS swatches.
# Keep logos/stripes crisp; decimate high-poly plastic shells & ducts cleanly so static (frame + 4 rotors)
# stays comfortably below the 65,536-vertex / 2,048-meshlet RSC8 limit.
NODE_CONFIG = {
    "AVATA2_Text": {"limit": 1400, "swatches": {"AVATA2_Print_Grey": "white", "AVATA2_Print_Orange": "orange"}},
    "DJI_Avata2_Arms_Motors": {"limit": 2600, "swatches": {"Black plastic.002": "dark"}},
    "DJI_Avata2_Body_Main": {"limit": 4800, "swatches": {"Black plastic.001": "dark"}},
    "DJI_Avata2_Body_Secondary": {"limit": 3600, "swatches": {"Black plastic": "dark"}},
    "DJI_Avata2_Gimbal_Housing": {"limit": 2000, "swatches": {"Black matte metal": "dark"}},
    "DJI_Avata2_Hardware_Small": {"limit": 1600, "swatches": {"Scratched Black Metal": "dark"}, "min_shell_mm": 2.0},
    "DJI_Avata2_Lens": {"limit": 500, "swatches": {"Glass": "teal"}},
    "DJI_Avata2_Propeller_Rings": {"limit": 5200, "swatches": {"Procedural pearl black painted plastic": "dark"}},
    "DJI_Avata2_Red_Stripes": {"limit": 500, "swatches": {"Orange Leather": "red"}},
    "DJI_Logo_White": {"limit": 1000, "swatches": {"White fabric": "white"}, "mirror_x": True},
}


def read_glb_raw(path: Path):
    data = path.read_bytes()
    if data[:4] != b"glTF":
        raise ValueError(f"{path}: not a GLB")
    gltf, bin_data, off = None, b"", 12
    while off < len(data):
        clen, ctype = struct.unpack_from("<II", data, off)
        chunk = data[off + 8 : off + 8 + clen]
        if ctype == 0x4E4F534A:
            gltf = json.loads(chunk.decode("utf-8"))
        elif ctype == 0x004E4942:
            bin_data = chunk
        off += 8 + clen
    return gltf, bin_data


def accessor_array(gltf, bin_data, idx):
    a = gltf["accessors"][idx]
    bv = gltf["bufferViews"][a["bufferView"]]
    boff = bv.get("byteOffset", 0) + a.get("byteOffset", 0)
    stride = bv.get("byteStride", 0)
    ct = {5121: "B", 5123: "H", 5125: "I", 5126: "f"}[a["componentType"]]
    nc = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}[a["type"]]
    dt = np.dtype(ct)
    cnt = a["count"]
    if stride and stride != dt.itemsize * nc:
        raw = np.frombuffer(bin_data, dtype=np.uint8, count=cnt * stride, offset=boff)
        return raw.reshape(cnt, stride)[:, : dt.itemsize * nc].copy().view(ct).reshape(cnt, nc)
    return np.frombuffer(bin_data, dtype=ct, count=cnt * nc, offset=boff).reshape(cnt, nc)


def node_world_matrices(gltf):
    def qmat(q):
        x, y, z_, w = q
        return np.array(
            [
                [1 - 2 * (y * y + z_ * z_), 2 * (x * y - z_ * w), 2 * (x * z_ + y * w), 0],
                [2 * (x * y + z_ * w), 1 - 2 * (x * x + z_ * z_), 2 * (y * z_ - x * w), 0],
                [2 * (x * z_ - y * w), 2 * (y * z_ + x * w), 1 - 2 * (x * x + y * y), 0],
                [0, 0, 0, 1],
            ],
            dtype=np.float64,
        )

    def local(n):
        if "matrix" in n:
            return np.array(n["matrix"], dtype=np.float64).reshape(4, 4).T
        m = np.eye(4, dtype=np.float64)
        if "translation" in n:
            m[:3, 3] = n["translation"]
        if "rotation" in n:
            m = m @ qmat(n["rotation"])
        if "scale" in n:
            s = n["scale"]
            m = m @ np.diag([s[0], s[1], s[2], 1.0])
        return m

    parents = {}
    for i, n in enumerate(gltf["nodes"]):
        for ch in n.get("children", []):
            parents[ch] = i

    mats = []
    for i, n in enumerate(gltf["nodes"]):
        m = local(n)
        cur = i
        while cur in parents:
            cur = parents[cur]
            m = local(gltf["nodes"][cur]) @ m
        mats.append(m)
    return mats


def _dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def _face(a, b, c):
    x, y, z_ = b[0] - a[0], b[1] - a[1], b[2] - a[2]
    u, v, w = c[0] - a[0], c[1] - a[1], c[2] - a[2]
    return y * w - z_ * v, z_ * u - x * w, x * v - y * u


def reduce_fast(points, attrs, faces, limit):
    """Heap-based manifold edge-collapse preserving silhouettes and color seams."""
    n_pts = len(points)
    adj = [set() for _ in range(n_pts)]
    for fi, f in enumerate(faces):
        for j in f:
            adj[j].add(fi)

    count = sum(1 for s in adj if s)
    if count <= limit:
        return faces

    fixed = set()
    for axis in range(3):
        live = [i for i, s in enumerate(adj) if s]
        fixed.add(min(live, key=lambda i: points[i][axis]))
        fixed.add(max(live, key=lambda i: points[i][axis]))

    # Keep seam vertices separating distinct swatch tags pinned.
    for a, links in enumerate(adj):
        if len({next(iter(attrs[a].values())) for _ in [0]}) > 0:
            tags = set(attrs[a].values())
            if len(tags) > 1:
                fixed.add(a)

    ver = [0] * n_pts
    heap = []

    def best_edge(a):
        if a in fixed or not adj[a]:
            return None
        p = points[a]
        nrms = list(attrs[a].keys())
        best = math.inf
        target = -1
        tag_a = set(attrs[a].values())
        nbrs = {j for fi in adj[a] for j in faces[fi]} - {a}
        for b in nbrs:
            if b in fixed and not set(attrs[b].values()) <= tag_a:
                pass
            if not (tag_a <= set(attrs[b].values()) or tag_a == set(attrs[b].values())):
                continue
            q = points[b]
            d = (p[0] - q[0], p[1] - q[1], p[2] - q[2])
            cost = _dot(d, d) + 60.0 * max(abs(_dot(d, n)) for n in nrms) ** 2
            if cost < best:
                best = cost
                target = b
        return (best, a, target) if best < math.inf else None

    for a in range(n_pts):
        be = best_edge(a)
        if be is not None:
            heapq.heappush(heap, (be[0], be[1], be[2], ver[be[1]], ver[be[2]]))

    while count > limit and heap:
        cost, a, b, va, vb = heapq.heappop(heap)
        if va != ver[a] or vb != ver[b] or not adj[a] or not adj[b] or a in fixed:
            continue
        shared = adj[a] & adj[b]
        if len(shared) != 2:
            continue
        na = {j for fi in adj[a] for j in faces[fi]} - {a}
        nb = {j for fi in adj[b] for j in faces[fi]} - {b}
        if len(na & nb) != 2 or len(na | nb) <= 4:
            continue
        changes = {}
        ok = True
        for fi in adj[a] - shared:
            f = faces[fi]
            nf = tuple(b if j == a else j for j in f)
            n0 = _face(*(points[j] for j in f))
            m0 = _face(*(points[j] for j in nf))
            ln = math.hypot(*n0)
            lm = math.hypot(*m0)
            if lm < 1e-14 or _dot(n0, m0) <= 0.25 * ln * lm:
                ok = False
                break
            changes[fi] = nf
        if not ok:
            continue

        for fi in shared:
            for j in faces[fi]:
                adj[j].remove(fi)
            faces[fi] = None
        for fi, nf in changes.items():
            faces[fi] = nf
            adj[b].add(fi)
        adj[a].clear()
        ver[a] += 1
        ver[b] += 1
        count -= 1

        # Refresh edges for b and affected neighbors
        affected = {b} | ({j for fi in adj[b] for j in faces[fi]} - {b})
        for v in affected:
            be = best_edge(v)
            if be is not None:
                heapq.heappush(heap, (be[0], be[1], be[2], ver[be[1]], ver[be[2]]))

    return [f for f in faces if f is not None]


def filter_tiny_shells(points, faces, min_extent_m):
    neighbors = [set() for _ in points]
    for a, b, c in faces:
        neighbors[a].update((b, c))
        neighbors[b].update((a, c))
        neighbors[c].update((a, b))
    keep = set()
    visited = set()
    for start in range(len(points)):
        if start in visited or not neighbors[start]:
            continue
        shell = set()
        todo = [start]
        while todo:
            i = todo.pop()
            if i not in shell:
                shell.add(i)
                todo.extend(neighbors[i] - shell)
        visited.update(shell)
        ext = max(max(axis) - min(axis) for axis in zip(*(points[i] for i in shell)))
        if ext >= min_extent_m:
            keep.update(shell)
    return [f for f in faces if f[0] in keep]


def build_frame(glb_path: Path):
    gltf, bin_data = read_glb_raw(glb_path)
    mats = node_world_matrices(gltf)
    materials = gltf.get("materials", [])

    pos, nrm, tags, tris = [], [], [], []
    for ni, node in enumerate(gltf["nodes"]):
        if "mesh" not in node:
            continue
        name = node.get("name", "")
        cfg = NODE_CONFIG[name]
        M = mats[ni]
        LinvT = np.linalg.inv(M[:3, :3]).T
        mirror_x = cfg.get("mirror_x", False)

        points, attrs, faces = [], [], []
        lookup = {}

        for prim in gltf["meshes"][node["mesh"]]["primitives"]:
            mi = prim.get("material")
            mat_name = materials[mi].get("name", "") if mi is not None else ""
            swatch = cfg["swatches"][mat_name]

            p0 = accessor_array(gltf, bin_data, prim["attributes"]["POSITION"]).astype(np.float64)
            n0 = accessor_array(gltf, bin_data, prim["attributes"]["NORMAL"]).astype(np.float64)
            idx = accessor_array(gltf, bin_data, prim["indices"]).reshape(-1, 3)

            pw = (np.hstack([p0, np.ones((len(p0), 1))]) @ M.T)[:, :3] * 1000.0  # mm in GLB frame
            nw = n0 @ LinvT.T
            nw /= np.linalg.norm(nw, axis=1, keepdims=True) + 1e-12

            # Transform (x_glb, y_glb, z_glb) -> (X right, Y fwd, Z up) in metres (det = +1)
            px = -(pw[:, 0] - X0_MM) * 0.001
            py = (pw[:, 2] - Y0_MM) * 0.001
            pz = (pw[:, 1] - Z0_MM) * 0.001
            nx = -nw[:, 0]
            ny = nw[:, 2]
            nz = nw[:, 1]

            if mirror_x:
                px = -px
                nx = -nx
                idx = idx[:, [0, 2, 1]]

            for tri in idx:
                t_pts = []
                for vi in tri:
                    key = (round(float(px[vi]), 6), round(float(py[vi]), 6), round(float(pz[vi]), 6))
                    j = lookup.get(key)
                    if j is None:
                        j = len(points)
                        lookup[key] = j
                        points.append((float(px[vi]), float(py[vi]), float(pz[vi])))
                        attrs.append({})
                    n_key = (round(float(nx[vi]), 4), round(float(ny[vi]), 4), round(float(nz[vi]), 4))
                    attrs[j][n_key] = swatch
                    t_pts.append(j)
                if len(set(t_pts)) == 3:
                    faces.append(tuple(t_pts))

        if "min_shell_mm" in cfg:
            faces = filter_tiny_shells(points, faces, cfg["min_shell_mm"] * 0.001)

        before_v = sum(1 for a in adj_live(points, faces) if a)
        faces = reduce_fast(points, attrs, faces, cfg["limit"])
        after_v = sum(1 for a in adj_live(points, faces) if a)

        cache = {}
        for f in faces:
            fn = _face(*(points[j] for j in f))
            flen = math.hypot(*fn)
            if flen < 1e-14:
                continue
            unit = tuple(x / flen for x in fn)
            tri_out = []
            for j in f:
                best_n = max(attrs[j], key=lambda n_: _dot(n_, unit))
                swatch = attrs[j][best_n]
                if _dot(best_n, unit) < 0.25:
                    best_n = unit
                nlen = math.hypot(*best_n)
                un = tuple(x / nlen for x in best_n)
                vkey = (j, un, swatch)
                if vkey not in cache:
                    cache[vkey] = len(pos)
                    pos.append(points[j])
                    nrm.append(un)
                    tags.append(swatch)
                tri_out.append(cache[vkey])
            tris.append(tuple(tri_out))
        print(f"  {name:30s}: welded {before_v:5d} -> {after_v:5d}, emitted tris={len(faces):5d}")
    return pos, nrm, tags, tris


def adj_live(points, faces):
    used = [False] * len(points)
    for f in faces:
        for j in f:
            used[j] = True
    return used


def build_rotor(hand: int):
    """Ducted 3-blade cinewhoop prop in metres, centered at origin (0,0,0), hand = -1 or +1."""
    m = Mesh()
    r = ROTOR_RADIUS_MM
    root = 4.6
    m.lathe(
        (0, 0, 0),
        [
            (root - 0.35, -2.0),
            (root, -1.6),
            (root, 1.5),
            (root - 0.35, 1.9),
            (1.1, 1.9),
            (0.85, 1.5),
        ],
        ["dark", "dark", "dark", "dark", "lavender"],
        24,
    )
    m.cylinder((0, 0, 1.4), 1.3, 0.35, "lavender", 16)

    blade = Mesh()
    rings = []
    # Broad cinewhoop bullnose chord profile fitting cleanly inside the 39.25 mm duct wall.
    for distance, half_width, sweep, angle, thickness in [
        (0.11, 0.085, 0.000, 36, 0.036),
        (0.22, 0.120, 0.018, 34, 0.032),
        (0.38, 0.155, 0.035, 29, 0.026),
        (0.56, 0.172, 0.038, 25, 0.021),
        (0.74, 0.175, 0.020, 22, 0.017),
        (0.88, 0.165, -0.008, 20, 0.014),
        (0.96, 0.145, -0.028, 19, 0.012),
        (0.992, 0.110, -0.042, 18, 0.010),
    ]:
        theta = math.radians(angle * hand)
        ring = []
        for u, v in [(1, 0), (0.88, 0.6), (0.24, 1), (-0.73, 0.45), (-1, -0.3), (-0.72, -0.57), (0.28, -0.51), (0.93, -0.36)]:
            y, z_ = u * half_width, v * thickness
            ring.append(
                (
                    distance * r,
                    (y * math.cos(theta) - z_ * math.sin(theta) + sweep * hand) * r,
                    (y * math.sin(theta) + z_ * math.cos(theta)) * r,
                )
            )
        rings.append(ring)
    blade.loft(rings, "lavender", caps=True)
    for i in range(3):
        m.instance(blade, frame=rz(math.tau * i / 3 + hand * 0.27))

    pos_m = [tuple(c * 0.001 for c in p) for p in m.positions]
    return pos_m, list(m.normals), list(m.colors), list(m.faces)


def emit_mesh(name: str, pos, nrm, tags, tris, out_dir: Path):
    nv = len(pos)
    nt = len(tris)
    if nv >= 65536 or nt >= 65536:
        raise ValueError(f"{name}: {nv} verts / {nt} tris exceeds 16-bit limit (65536)")
    words, dec, off, scl = z.quantise(pos)
    vd = bytearray()
    for word in words:
        vd.extend(struct.pack("<Q", word))
    for normal in nrm:
        vd.extend(struct.pack("<I", z.octa_encode(normal)))
    vd.extend(bytes([255]) * 4 * nv)
    for swatch in tags:
        uv = z.ATLAS[swatch][1]
        vd.extend(struct.pack("<hh", *(round(q * 8192) for q in uv)))

    ms = z.split_meshlets(tris)
    nref, ntri = sum(len(r) for r, _ in ms), len(tris)
    if len(ms) > 2048:
        raise ValueError(f"{name}: {len(ms)} meshlets exceeds 11-bit limit (2048)")
    wide = nv > 0x10000
    md = bytearray(struct.pack("<III", len(ms) | (0 if wide else 0x80000000), ntri, nref))
    descs, trw, refw, fr, ft = bytearray(), bytearray(), bytearray(), 0, 0
    for k, (refs, ts) in enumerate(ms):
        if fr >= (1 << 17) or ft >= (1 << 17):
            raise ValueError(f"{name}: first ref/tri past 2^17")
        rad, cw = cull_words([dec[r] for r in refs])
        a = (len(refs) - 1) | ((len(ts) - 1) << 7) | ((fr >> 16) << 14) | ((ft >> 16) << 15)
        descs += struct.pack("<HHHHQ", a, rad, fr & 0xFFFF, ft & 0xFFFF, cw)
        trw += b"".join(struct.pack("<I", t[0] | (t[1] << 7) | (t[2] << 14) | (k << 21)) for t in ts)
        refw += struct.pack(("<%dI" if wide else "<%dH") % len(refs), *refs)
        fr, ft = fr + len(refs), ft + len(ts)
    md += descs + trw + refw
    md += bytes(pad(len(md), 16) - len(md))

    lo, hi = z.box_of(dec)
    centre = [(lo[k] + hi[k]) / 2 for k in range(3)]
    bounds = struct.pack("<12f", *centre, math.dist(lo, hi) / 2, *lo, 0, *hi, 0)
    guid = hashlib.blake2b(name.encode(), digest_size=8).digest()
    payload = struct.pack("<I6f", nv, *off, *scl) + bounds + guid + vd + md
    out_path = out_dir / f"{name}.mesh"
    out_path.write_bytes(payload)
    print(f"wrote {out_path.name:20s}: verts={nv:5d}, tris={nt:5d}, meshlets={len(ms):4d}, bytes={len(payload):8d}")
    return payload


def merge_meshes(frame, rotors):
    """Combine frame and 4 posed rotors into avata2_static (matches spin.rs & whoops.py k order)."""
    pos, nrm, tags, tris = [list(x) for x in frame]
    hubs = [
        (-HUB_X_M, HUB_Y_M, HUB_Z_M),   # k=0: FL (-x, +y)
        (HUB_X_M, HUB_Y_M, HUB_Z_M),    # k=1: FR (+x, +y)
        (-HUB_X_M, -HUB_Y_M, HUB_Z_M),  # k=2: RL (-x, -y)
        (HUB_X_M, -HUB_Y_M, HUB_Z_M),   # k=3: RR (+x, -y)
    ]
    rotor_a, rotor_b = rotors
    for k, part in enumerate((rotor_a, rotor_b, rotor_b, rotor_a)):
        rp, rn, rt_tags, rtris = part
        hx, hy, hz = hubs[k]
        flip = -1.0 if k >= 2 else 1.0  # rz(pi) for rear rotors, matching spin.rs & whoops.py
        base = len(pos)
        for p_, n_, tag in zip(rp, rn, rt_tags):
            pos.append((flip * p_[0] + hx, flip * p_[1] + hy, p_[2] + hz))
            nrm.append((flip * n_[0], flip * n_[1], n_[2]))
            tags.append(tag)
        for a, b, c in rtris:
            tris.append((base + a, base + b, base + c))
    return pos, nrm, tags, tris


def render_preview(pos, nrm, tags, tris, out_png: Path):
    """Render a multi-angle shaded orthographic preview of avata2_static to visually verify alignment."""
    from PIL import Image, ImageDraw

    W, H = 1400, 900
    img = Image.new("RGB", (W, H), (22, 24, 29))
    draw = ImageDraw.Draw(img)

    p = np.array(pos, dtype=np.float64)
    idx = np.array(tris, dtype=np.int32)
    tri_swatches = [tags[i] for i in idx[:, 0]]
    rgb = np.array([z.ATLAS[s][0] for s in tri_swatches], dtype=np.float64)

    def rot_view(yaw_deg, pitch_deg):
        y, r = math.radians(yaw_deg), math.radians(pitch_deg)
        cy, sy = math.cos(y), math.sin(y)
        cr, sr = math.cos(r), math.sin(r)
        # Yaw around Z, pitch forward toward camera (-Y is toward viewer before pitch)
        Rz = np.array([[cy, -sy, 0], [sy, cy, 0], [0, 0, 1]])
        Rx = np.array([[1, 0, 0], [0, cr, -sr], [0, sr, cr]])
        return Rx @ Rz

    views = [
        ("TOP (+Y fwd, +X right)", rot_view(0, -90), (0, 0, 700, 450), 2300.0),
        ("REAR-3/4 (AVATA 2)", rot_view(28, -24), (700, 0, 1400, 450), 2300.0),
        ("FRONT-3/4 (LENS & DUCTS)", rot_view(152, -22), (0, 450, 700, 900), 2300.0),
        ("REAR ORTHO (+Z up, +X right)", rot_view(0, 0), (700, 450, 1400, 900), 2500.0),
    ]

    light = np.array([0.35, -0.55, 0.75])
    light /= np.linalg.norm(light)

    for title, R, (x0, y0, x1, y1), scale in views:
        cx, cy = 0.5 * (x0 + x1), 0.5 * (y0 + y1) + 12
        # View frame: X_screen right, Z_screen up, depth = -Y_cam
        pv = p @ R.T
        v0, v1, v2 = pv[idx[:, 0]], pv[idx[:, 1]], pv[idx[:, 2]]
        fn = np.cross(v1 - v0, v2 - v0)
        ln = np.linalg.norm(fn, axis=1, keepdims=True) + 1e-12
        fnu = fn / ln
        # Backface cull in viewer space where viewer looks along +Y_view (eye at -inf Y_view) -> facing has fn_y < 0
        # Wait: in (X right, Y depth_away, Z up): eye looks toward +Y, so outward facing toward eye has fn_y < 0
        front = fn[:, 1] < 0
        ids = np.where(front)[0]
        depth = (v0[ids, 1] + v1[ids, 1] + v2[ids, 1]) / 3.0
        order = ids[np.argsort(-depth)]  # far to near

        # World normal lighting
        v0w, v1w, v2w = p[idx[order, 0]], p[idx[order, 1]], p[idx[order, 2]]
        fnw = np.cross(v1w - v0w, v2w - v0w)
        fnw /= np.linalg.norm(fnw, axis=1, keepdims=True) + 1e-12
        ndotl = np.clip((fnw * light).sum(axis=1), 0.0, 1.0)
        shade = 0.35 + 0.65 * ndotl

        for k_i, ti in enumerate(order):
            pts2d = [
                (cx + pv[vi, 0] * scale, cy - pv[vi, 2] * scale)
                for vi in idx[ti]
            ]
            c_ = tuple(int(max(0, min(255, rgb[ti, c] * shade[k_i]))) for c in range(3))
            draw.polygon(pts2d, fill=c_)
        draw.rectangle([x0 + 4, y0 + 4, x1 - 5, y1 - 5], outline=(60, 66, 78))
        draw.text((x0 + 16, y0 + 14), title, fill=(220, 225, 235))

    out_png.parent.mkdir(parents=True, exist_ok=True)
    img.save(out_png)
    print(f"preview saved -> {out_png}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--glb", type=Path, default=DEFAULT_GLB)
    ap.add_argument("--out", type=Path, default=OUT_DIR)
    ap.add_argument("--preview", type=Path, default=None)
    args = ap.parse_args()

    print(f"Reading {args.glb}...")
    frame = build_frame(args.glb)
    rotor_a = build_rotor(-1)
    rotor_b = build_rotor(1)
    static = merge_meshes(frame, (rotor_a, rotor_b))

    args.out.mkdir(parents=True, exist_ok=True)
    emit_mesh("avata2_frame", *frame, args.out)
    emit_mesh("avata2_rotor_a", *rotor_a, args.out)
    emit_mesh("avata2_rotor_b", *rotor_b, args.out)
    emit_mesh("avata2_static", *static, args.out)

    if args.preview is not None:
        render_preview(*static, args.preview)


if __name__ == "__main__":
    main()

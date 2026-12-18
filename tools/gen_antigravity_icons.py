"""Generate LeonidaFPV/mod/movie/AntigravityIcons.hx from DeraFPV's Antigravity A1 V2.0 manifest.json.

Usage: python tools/gen_antigravity_icons.py
"""
import json
import re
from pathlib import Path

MANIFEST = Path(r"C:\Users\user\Projects\DeraFPV\Content\StreamOverlays\antigravity-a1-osd\icons\manifest.json")
OUT_HX = Path(__file__).resolve().parent.parent / "mod" / "movie" / "AntigravityIcons.hx"

TOKEN_RE = re.compile(r"[MmLlHhVvCcZz]|[-+]?(?:\d*\.\d+|\d+)(?:[eE][-+]?\d+)?")


def cubic_pts(p0, p1, p2, p3, steps=8):
    pts = []
    for i in range(1, steps + 1):
        t = i / steps
        mt = 1.0 - t
        x = (mt**3) * p0[0] + 3 * (mt**2) * t * p1[0] + 3 * mt * (t**2) * p2[0] + (t**3) * p3[0]
        y = (mt**3) * p0[1] + 3 * (mt**2) * t * p1[1] + 3 * mt * (t**2) * p2[1] + (t**3) * p3[1]
        pts.append((x, y))
    return pts


def parse_svg_path(d: str):
    tokens = TOKEN_RE.findall(d)
    rings = []
    cur_ring = []
    cx = cy = sx = sy = 0.0
    cmd = None
    i = 0

    def is_cmd(tok):
        return len(tok) == 1 and tok.isalpha()

    while i < len(tokens):
        if is_cmd(tokens[i]):
            cmd = tokens[i]
            i += 1
            if cmd in ("Z", "z"):
                if cur_ring:
                    rings.append(cur_ring)
                    cur_ring = []
                cx, cy = sx, sy
                continue
        if cmd is None:
            break

        if cmd in ("M", "m"):
            x = float(tokens[i]); y = float(tokens[i + 1]); i += 2
            if cmd == "m":
                x += cx; y += cy
            if cur_ring:
                rings.append(cur_ring)
            cur_ring = [(x, y)]
            cx, cy = x, y
            sx, sy = x, y
            cmd = "L" if cmd == "M" else "l"
        elif cmd in ("L", "l"):
            x = float(tokens[i]); y = float(tokens[i + 1]); i += 2
            if cmd == "l":
                x += cx; y += cy
            cur_ring.append((x, y))
            cx, cy = x, y
        elif cmd in ("H", "h"):
            x = float(tokens[i]); i += 1
            if cmd == "h":
                x += cx
            cur_ring.append((x, cy))
            cx = x
        elif cmd in ("V", "v"):
            y = float(tokens[i]); i += 1
            if cmd == "v":
                y += cy
            cur_ring.append((cx, y))
            cy = y
        elif cmd in ("C", "c"):
            x1 = float(tokens[i]); y1 = float(tokens[i + 1])
            x2 = float(tokens[i + 2]); y2 = float(tokens[i + 3])
            x3 = float(tokens[i + 4]); y3 = float(tokens[i + 5])
            i += 6
            if cmd == "c":
                x1 += cx; y1 += cy; x2 += cx; y2 += cy; x3 += cx; y3 += cy
            cur_ring.extend(cubic_pts((cx, cy), (x1, y1), (x2, y2), (x3, y3), steps=8))
            cx, cy = x3, y3
        else:
            raise ValueError(f"Unsupported SVG path cmd {cmd!r}")

    if cur_ring:
        rings.append(cur_ring)

    # Clean consecutive duplicate points & closing point duplicates
    cleaned = []
    for r in rings:
        pts = []
        for x, y in r:
            if not pts or abs(x - pts[-1][0]) > 1e-3 or abs(y - pts[-1][1]) > 1e-3:
                pts.append((x, y))
        if len(pts) > 2 and abs(pts[0][0] - pts[-1][0]) <= 1e-3 and abs(pts[0][1] - pts[-1][1]) <= 1e-3:
            pts.pop()
        if len(pts) >= 3:
            cleaned.append(pts)
    return cleaned


def dedupe_rings(rings):
    """Remove duplicate subpaths (e.g. gnss-sat arcs) that would cancel in Flash even-odd fill."""
    seen = []
    out = []
    for r in rings:
        xs = [p[0] for p in r]
        ys = [p[1] for p in r]
        sig = (round(min(xs), 1), round(min(ys), 1), round(max(xs), 1), round(max(ys), 1))
        if any(all(abs(sig[k] - s[k]) < 0.25 for k in range(4)) for s in seen):
            continue
        seen.append(sig)
        out.append(r)
    return out


def signed_area(ring):
    area = 0.0
    n = len(ring)
    for i in range(n):
        x0, y0 = ring[i]
        x1, y1 = ring[(i + 1) % n]
        area += x0 * y1 - x1 * y0
    return 0.5 * area


def point_in_ring(pt, ring):
    px, py = pt
    inside = False
    n = len(ring)
    for i in range(n):
        x0, y0 = ring[i]
        x1, y1 = ring[(i + 1) % n]
        if (y0 > py) != (y1 > py):
            x_int = x0 + (py - y0) * (x1 - x0) / (y1 - y0)
            if px < x_int:
                inside = not inside
    return inside


def fix_winding(rings):
    """Enforce opposite winding for holes so Scaleform GFx 4 non-zero fill punches cutouts cleanly.
    Even nesting depth (outer solids) -> positive signed area (CW in screen Y-down coords).
    Odd nesting depth (holes/cutouts) -> negative signed area (CCW in screen Y-down coords).
    """
    areas = [signed_area(r) for r in rings]
    fixed = []
    for i, r in enumerate(rings):
        ai = abs(areas[i])
        # Count how many strictly larger rings contain this ring
        depth = 0
        for j, other in enumerate(rings):
            if i == j or abs(areas[j]) <= ai:
                continue
            # Test up to 3 vertices so a shared-edge point doesn't misfire
            sample_indices = {0, len(r) // 3, (2 * len(r)) // 3}
            hits = sum(1 for k in sample_indices if point_in_ring(r[k], other))
            if hits >= (len(sample_indices) + 1) // 2:
                depth += 1
        want_positive = (depth % 2 == 0)
        cur_positive = (areas[i] >= 0.0)
        fixed.append(list(r) if cur_positive == want_positive else list(reversed(r)))
    return fixed


def format_poly(rings, dx=0.0, dy=0.0):
    ring_strs = []
    for r in rings:
        flat = ",".join(f"{x + dx:.2f},{y + dy:.2f}" for x, y in r)
        ring_strs.append(f"[{flat}]")
    # Put all rings inside one PolyShapes polygon entry so Flash renders with even-odd cutouts
    return "[[" + ",".join(ring_strs) + "]]"


def main():
    data = json.loads(MANIFEST.read_text(encoding="utf-8"))
    mapping = [
        ("rec-dot", "REC_DOT"),
        ("rec-goggles", "REC_GOGGLES"),
        ("home-point", "HOME_POINT"),
        ("nav-point", "NAV_POINT"),
        ("mode-brackets", "MODE_BRACKETS"),
        ("radar-drone", "RADAR_DRONE"),
        ("storage-drone", "STORAGE_DRONE"),
        ("storage-goggles", "STORAGE_GOGGLES"),
        ("battery-drone", "BATTERY_DRONE"),
        ("grip-controller", "GRIP_CONTROLLER"),
        ("vision-goggles", "VISION_GOGGLES"),
        ("gnss-sat", "GNSS_SAT"),
        ("obstacle-avoidance", "OA_ON"),
        ("obstacle-avoidance-off", "OA_OFF"),
        ("cam-video", "CAM_VIDEO"),
        ("cam-ev", "CAM_EV"),
        ("rc-badge", "RC_BADGE"),
        ("hd-badge", "HD_BADGE"),
    ]

    lines = [
        "// Vector polygon icons for Antigravity A1 Vision Goggles OSD, generated from DeraFPV V2.0 manifest.json.",
        "// Generated by tools/gen_antigravity_icons.py. Coordinates are in each icon's SVG viewBox.",
        "",
        "import flash.display.Graphics;",
        "",
        "typedef A1PolyShapes = Array<Array<Array<Float>>>;",
        "",
        "class AntigravityIcons {",
        "\tstatic function fillPolys(g:Graphics, shapes:A1PolyShapes, ox:Float, oy:Float, scale:Float, color:Int, alpha:Float):Void {",
        "\t\tg.beginFill(color, alpha);",
        "\t\tfor (poly in shapes) {",
        "\t\t\tfor (ring in poly) {",
        "\t\t\t\tif (ring.length < 6) continue;",
        "\t\t\t\tg.moveTo(ox + ring[0] * scale, oy + ring[1] * scale);",
        "\t\t\t\tvar i = 2;",
        "\t\t\t\twhile (i < ring.length) {",
        "\t\t\t\t\tg.lineTo(ox + ring[i] * scale, oy + ring[i + 1] * scale);",
        "\t\t\t\t\ti += 2;",
        "\t\t\t\t}",
        "\t\t\t\tg.lineTo(ox + ring[0] * scale, oy + ring[1] * scale);",
        "\t\t\t}",
        "\t\t}",
        "\t\tg.endFill();",
        "\t}",
        "",
        "\tstatic function fillPolysMirrored(g:Graphics, shapes:A1PolyShapes, rx:Float, oy:Float, scale:Float, color:Int, alpha:Float):Void {",
        "\t\tg.beginFill(color, alpha);",
        "\t\tfor (poly in shapes) {",
        "\t\t\tfor (ring in poly) {",
        "\t\t\t\tif (ring.length < 6) continue;",
        "\t\t\t\tg.moveTo(rx - ring[0] * scale, oy + ring[1] * scale);",
        "\t\t\t\tvar i = 2;",
        "\t\t\t\twhile (i < ring.length) {",
        "\t\t\t\t\tg.lineTo(rx - ring[i] * scale, oy + ring[i + 1] * scale);",
        "\t\t\t\t\ti += 2;",
        "\t\t\t\t}",
        "\t\t\t\tg.lineTo(rx - ring[0] * scale, oy + ring[1] * scale);",
        "\t\t\t}",
        "\t\t}",
        "\t\tg.endFill();",
        "\t}",
        "",
        "\tpublic static function draw(g:Graphics, shapes:A1PolyShapes, ox:Float, oy:Float, scale:Float, color:Int, alpha:Float = 1.0, shadow:Bool = true):Void {",
        "\t\tif (alpha <= 0) return;",
        "\t\tif (shadow) {",
        "\t\t\tfillPolys(g, shapes, ox + 1.2, oy + 1.4, scale, 0x000000, alpha * 0.42);",
        "\t\t}",
        "\t\tfillPolys(g, shapes, ox, oy, scale, color, alpha);",
        "\t}",
        "",
        "\tpublic static function drawMirrored(g:Graphics, shapes:A1PolyShapes, rx:Float, oy:Float, scale:Float, color:Int, alpha:Float = 1.0, shadow:Bool = true):Void {",
        "\t\tif (alpha <= 0) return;",
        "\t\tif (shadow) {",
        "\t\t\tfillPolysMirrored(g, shapes, rx + 1.2, oy + 1.4, scale, 0x000000, alpha * 0.42);",
        "\t\t}",
        "\t\tfillPolysMirrored(g, shapes, rx, oy, scale, color, alpha);",
        "\t}",
        "",
    ]

    for key, const_name in mapping:
        entry = data[key]
        rings = fix_winding(dedupe_rings(parse_svg_path(entry["d"])))
        signs = ["+" if signed_area(r) >= 0 else "-" for r in rings]
        lines.append(f"\t// ViewBox {entry['viewBox']} ({len(rings)} contours, winding: {''.join(signs)})")
        lines.append(f"\tpublic static var {const_name}:A1PolyShapes = {format_poly(rings)};")

        if key == "home-point":
            # Circle + H cutout only, centered in 24x24 viewBox at (12, 12)
            circle_rings = rings[:2]
            lines.append("\t// ViewBox 24x24 (centered Home Point circle + cutout H)")
            lines.append(f"\tpublic static var HOME_CIRCLE_H:A1PolyShapes = {format_poly(circle_rings, -14.272, -1.728)};")
            # Circle + upright H cutout at (12, 12) with curved arc + chevron rotated -90 deg pointing down below circle
            down_arrow = [(12.0 + (y - 13.728), 12.0 - (x - 26.272)) for (x, y) in rings[2]]
            down_circle = [[(x - 14.272, y - 1.728) for (x, y) in r] for r in rings[:2]]
            down_rings = fix_winding(down_circle + [down_arrow])
            d_signs = ["+" if signed_area(r) >= 0 else "-" for r in down_rings]
            lines.append(f"\t// ViewBox 24x36 (Home Point circle + downward chevron, winding: {''.join(d_signs)})")
            lines.append(f"\tpublic static var HOME_POINT_DOWN:A1PolyShapes = {format_poly(down_rings)};")

    # Add Warning Triangle (viewBox 20x18) + exclamation cutout for #14 Notification cards
    warn_rings = fix_winding([
        [(10.0, 1.5), (19.0, 16.5), (1.0, 16.5)],
        [(9.15, 6.2), (10.85, 6.2), (10.85, 11.3), (9.15, 11.3)],
        [(9.15, 12.7), (10.85, 12.7), (10.85, 14.4), (9.15, 14.4)],
    ])
    lines.append("\t// ViewBox 20x18 (Warning Triangle with cutout exclamation)")
    lines.append(f"\tpublic static var WARN_TRI:A1PolyShapes = {format_poly(warn_rings)};")
    lines.append("}")
    lines.append("")

    OUT_HX.write_text("\n".join(lines), encoding="utf-8")
    print(f"wrote {OUT_HX} ({OUT_HX.stat().st_size} bytes)")


if __name__ == "__main__":
    main()

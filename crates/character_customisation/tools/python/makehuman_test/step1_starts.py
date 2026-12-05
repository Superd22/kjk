"""Step 1: how far each head's start shape (web/starts_all.bin) lies from the shared base (web/base.bin), zone by zone, in mm.

Two readings per head. "Raw" is the plain distance per vertex. "Posed" first lines the start up on the base with a turn and a shift fitted
on the face skin, so the head's place and pose are taken out and only its shape is left. Sliders must carry the posed part; the pose
belongs to the neck's attachment.

Usage: python -I step1_starts.py <out dir> [sheet heads...]
Writes <out>/step1.json (per head and per zone) and <out>/step1_sheet.png."""
import json, os, sys
import numpy as np
from PIL import Image
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

out = sys.argv[1]
sheet_heads = sys.argv[2:] or ["pmha02", "pmha04", "pmhc04", "p_bastilah", "p_kreiah", "n_terenaadareh"]
os.makedirs(out, exist_ok=True)
B, S, T, names, Z = base(), starts(), tris(), heads(), zones()
face = np.isin(Z, ["forehead", "brows", "around the eyes", "nose", "cheeks", "mouth", "chin", "jaw"])
rows = []
posed_all = []
for i, n in enumerate(names):
    s = S[i]
    R, t = rigid(s[face], B[face])
    p = s @ R.T + t
    raw = np.linalg.norm(s - B, axis=1) * 1000
    pos = np.linalg.norm(p - B, axis=1) * 1000
    posed_all.append(pos)
    row = {"head": n, "turn_deg": float(np.degrees(np.arccos(np.clip((np.trace(R) - 1) / 2, -1, 1)))), "shift_mm": float(np.linalg.norm(t) * 1000)}
    for z in ZONE_ORDER:
        m = Z == z
        row[z] = {"raw_median": float(np.median(raw[m])), "raw_max": float(raw[m].max()),
                  "posed_median": float(np.median(pos[m])), "posed_max": float(pos[m].max())}
    rows.append(row)
json.dump(rows, open(os.path.join(out, "step1.json"), "w"), indent=1)

print(f"{'zone':16s} {'posed median':>14s} {'posed max':>10s} {'raw median':>11s} {'raw max':>8s}   (over 57 heads: median of per-head medians, max of per-head max)")
for z in ZONE_ORDER:
    pm = np.median([r[z]["posed_median"] for r in rows]); px = max(r[z]["posed_max"] for r in rows)
    rm = np.median([r[z]["raw_median"] for r in rows]); rx = max(r[z]["raw_max"] for r in rows)
    print(f"{z:16s} {pm:14.2f} {px:10.2f} {rm:11.2f} {rx:8.2f}")
print("turn: median %.2f deg, max %.2f; shift: median %.2f mm, max %.2f" % (
    np.median([r["turn_deg"] for r in rows]), max(r["turn_deg"] for r in rows),
    np.median([r["shift_mm"] for r in rows]), max(r["shift_mm"] for r in rows)))
worst = sorted(rows, key=lambda r: -np.mean([r[z]["posed_median"] for z in ZONE_ORDER]))
print("largest starts (mean of zone medians, posed):", [(r["head"], round(np.mean([r[z]["posed_median"] for z in ZONE_ORDER]), 2)) for r in worst[:8]])

# the sheet: each head's start, coloured by its posed distance from the base, front and three quarters, 0 to 8 mm
TOP = 8.0
centre = B[face].mean(0) * 1000
tiles = []
vis = np.isin(Z, ZONE_ORDER)
tv = T[vis[T].all(1)]
for n in sheet_heads:
    i = names.index(n)
    R, t = rigid(S[i][face], B[face])
    p = (S[i] @ R.T + t) * 1000
    col = heat(posed_all[i], TOP)
    row = [label(render(p, tv, rot(0), centre, colour=col), f"{n} front"), label(render(p, tv, rot(40), centre, colour=col), "three quarters"),
           label(render(p, tv, rot(90), centre, colour=col), "profile")]
    tiles.append(np.concatenate(row, 1))
# the zones on the base, and the colour key
zc = {z: np.array(c) for z, c in zip(ZONE_ORDER, [(0.75, 0.75, 0.9), (0.9, 0.75, 0.55), (0.55, 0.8, 0.9), (0.3, 0.5, 0.9), (0.95, 0.55, 0.55),
                                                  (0.6, 0.85, 0.6), (0.9, 0.55, 0.8), (0.95, 0.9, 0.5), (0.65, 0.65, 0.65), (0.8, 0.6, 0.4),
                                                  (0.5, 0.7, 0.7), (0.9, 0.9, 0.9)])}
col = np.array([zc.get(z, np.array([1, 1, 1.0])) for z in Z])
zrow = [label(render(B * 1000, tv, rot(0), centre, colour=col), "zones on the base"), label(render(B * 1000, tv, rot(90), centre, colour=col), "zones, profile")]
key = np.full((360, 360, 3), 255, np.uint8)
from PIL import ImageDraw
im = Image.fromarray(key); d = ImageDraw.Draw(im)
for k in range(9):
    c = (heat(np.array([k * TOP / 8]), TOP)[0] * 255).astype(int)
    d.rectangle([20, 20 + 30 * k, 60, 45 + 30 * k], fill=tuple(c)); d.text((70, 27 + 30 * k), f"{k * TOP / 8:.0f} mm from the base", fill=(0, 0, 0))
zrow.append(np.asarray(im))
tiles.append(np.concatenate(zrow, 1))
Image.fromarray(np.concatenate(tiles, 0)).save(os.path.join(out, "step1_sheet.png"))
print("sheet:", os.path.join(out, "step1_sheet.png"))

import sys, json, numpy as np
sys.path.insert(0, sys.argv[1])
from PIL import Image, ImageDraw
from common import load, slice_plane, chain
from draw import render, rot
from edge import cut
from lm import smooth_line, profile_landmarks
from parts import back_start
S, out = sys.argv[2], sys.argv[3]; J = json.load(open(f"{S}/lm.json"))
tiles = []
for h in sys.argv[4:]:
    v, t = load(h, f"{S}/k0", f"{S}/k1all"); xm = J[h]["mirror_x"]
    curves = []  # (points, colour)
    for side in ("left",):
        R = smooth_line(np.array(J[h][f"jaw_ridge_{side}"])[:, :3]); k = back_start(R, J[h][f"ear_bottom_{side}"])
        cum = np.r_[0, np.cumsum(np.linalg.norm(np.diff(R, axis=0), axis=1))]
        curves.append((R, (255, 140, 0)))
        for f in (0.3, 0.45, 0.6, 0.75):
            i = int(np.searchsorted(cum, f * cum[k])); c = cut(v, t, R[i], R[min(i + 4, len(R) - 1)] - R[max(i - 4, 0)])
            if c: L, s = c; curves.append((L[np.abs(s) < 20], (200, 0, 0)))
        for f in (0.2, 0.4, 0.6):
            i = int(np.searchsorted(cum, cum[k] + f * (cum[-1] - cum[k]))); c = cut(v, t, R[i], R[min(i + 4, len(R) - 1)] - R[max(i - 4, 0)])
            if c: L, s = c; curves.append((L[np.abs(s) < 20], (160, 0, 160)))
    p = J[h]; cb, cf = np.array(p["chin_bottom"]), np.array(p["chin_front"]); fold = np.array(p["chin_fold"]) if p["chin_fold"] else cf + [0, 10, 0]
    for f in (0.45, 0.6, 0.75):
        y = cb[1] + f * (fold[1] - cb[1])
        for L in chain(slice_plane(v, t, np.array([0, 1.0, 0]), y))[:2]:
            m = (np.abs(L[:, 0] - xm) < 32) & (L[:, 2] > cb[2] - 5)
            if m.sum() > 3: curves.append((L[m], (0, 90, 255)))
    pts = [(p[k], c) for k, c in (("chin_front", (0, 0, 255)), ("chin_fold", (0, 190, 255)), ("chin_bottom", (255, 0, 255)), ("chin_corner", (0, 160, 0)), ("throat_corner", (255, 120, 0))) if p.get(k)]
    for name, yaw, pitch in (("front", 0, 0), ("three", 40, 0), ("profile", 90, 0), ("threebelow", 40, -35)):
        img, proj = render(v, t, rot(yaw, pitch), np.array([xm, -95.0, -30.0]))
        im = (img if isinstance(img, Image.Image) else Image.fromarray(np.asarray(img).astype(np.uint8))).convert("RGB"); d = ImageDraw.Draw(im)
        for L, col in curves:
            for a in L:
                r = proj(a); xy, vis = (r if len(r) == 2 and not np.isscalar(r[0]) else (r[:2], True))
                if vis: d.point(tuple(np.round(xy).astype(int)), fill=col); d.point((int(xy[0]) + 1, int(xy[1])), fill=col)
        for q, col in pts:
            r = proj(np.array(q)); xy = r[0] if len(r) == 2 and not np.isscalar(r[0]) else r[:2]
            d.ellipse([xy[0] - 4, xy[1] - 4, xy[0] + 4, xy[1] + 4], outline=col, width=2)
        if name == "front": d.text((4, 4), h, fill="black")
        tiles.append(im)
W, Hh = tiles[0].size; o = Image.new("RGB", (W * 4, Hh * (len(tiles) // 4)), "white")
for i, im in enumerate(tiles): o.paste(im, (W * (i % 4), Hh * (i // 4)))
o.save(out)

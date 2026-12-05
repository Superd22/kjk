"""The throat's readings for link 9's coverage check: the neck front's depth below the throat's corner, on cuts along the head at the
middle and 12 and 24 mm out on each side, the neck's half-width on level slices, and the throat's corner itself. The middle readings are
taken again with the cut moved by 0.5 mm, for their noise. `neck_read.py <scratch> <out.json> <head> ...`, on KOTOR's meshes (or on
another stage's with JAW_MESH)."""
import sys, json, numpy as np
from common import load, slice_plane, chain
from lm import profile_landmarks

DROPS = (5, 10, 15, 20, 25, 30, 35)
OUT_X = (12.0, 24.0)
LEVELS = (10, 20, 30)


def front_at(v, t, x, ys, zmin, zmax):
    """The front-most z of the cut along the head at x, at each height in ys, among the skin between zmin and zmax; NaN where it is not reached."""
    out = []
    lines = chain(slice_plane(v, t, np.array([1.0, 0, 0]), x))
    for y in ys:
        best = np.nan
        for L in lines:
            a, b = L[:-1], L[1:]
            m = (a[:, 1] - y) * (b[:, 1] - y) <= 0
            for p, q in zip(a[m], b[m]):
                if p[1] == q[1]: continue
                z = p[2] + (y - p[1]) / (q[1] - p[1]) * (q[2] - p[2])
                if zmin < z < zmax and not (z <= best): best = z
        out.append(float(best))
    return out


def half_widths(v, t, xm, y, zc):
    """The level slice's half-width on each side of the mirror line, among the skin within 30 mm of the throat's depth zc."""
    segs = slice_plane(v, t, np.array([0, 1.0, 0]), y).reshape(-1, 3)
    segs = segs[np.abs(segs[:, 2] - zc) < 30]
    if not len(segs): return [np.nan, np.nan]
    return [float(segs[:, 0].max() - xm), float(xm - segs[:, 0].min())]


S, OUT = sys.argv[1:3]
J = json.load(open(f"{S}/lm.json")); res = {}
for h in sys.argv[3:]:
    v, t = load(h, f"{S}/k0", f"{S}/k1all"); xm = J[h]["mirror_x"]
    p = profile_landmarks(v, t, xm); pm = profile_landmarks(v, t, xm + 0.5)
    tc = p["throat_corner"] if p["throat_corner"] is not None else p["neck_front"]
    tcm = pm["throat_corner"] if pm["throat_corner"] is not None else pm["neck_front"]
    ys = [tc[1] - d for d in DROPS]; zr = (tc[2] - 40, tc[2] + 15)
    r = {"corner": [float(tc[1]), float(tc[2])], "corner_moved": [float(tcm[1]), float(tcm[2])],
         "middle": front_at(v, t, xm, ys, *zr), "middle_moved": front_at(v, t, xm + 0.5, ys, *zr)}
    for o in OUT_X:
        r[f"left_{o:g}"] = front_at(v, t, xm + o, ys, *zr); r[f"right_{o:g}"] = front_at(v, t, xm - o, ys, *zr)
    r["widths"] = [half_widths(v, t, xm, tc[1] - d, tc[2]) for d in LEVELS]
    res[h] = r
    print(h, flush=True)
json.dump(res, open(OUT, "w"))

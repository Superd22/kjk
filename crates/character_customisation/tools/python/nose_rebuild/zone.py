"""Depth maps of the zone between the eyes' inner corners: the front-most skin over a grid from 14 mm left to 14 mm right of the
middle and 10 mm below to 10 mm above the eye line, every 0.5 mm, on KOTOR's skin and on chosen viewer dumps.
KOTOR's skin is read from KOTOR_DIR, by default the .obj files that nose_ceiling wrote beside the targets.
python zone.py <targets dir> <out.npz> name=dump.bin ..."""
import os, sys, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from zonecommon import meta, kotor, skin_triangles, builds

STEP = 0.5
XS = np.arange(-14, 14 + 1e-9, STEP)
YS = np.arange(-10, 10 + 1e-9, STEP)


def depth(P):
    """The largest z of the triangles P (n, 3, 3) at each grid point, NaN where no triangle covers it."""
    Z = np.full((len(YS), len(XS)), -np.inf)
    c = P.mean(1)
    P = P[(np.abs(c[:, 0]) < 20) & (np.abs(c[:, 1]) < 16) & (c[:, 2] > -10)]
    for a, b, c in P:
        lo, hi = np.minimum(np.minimum(a, b), c), np.maximum(np.maximum(a, b), c)
        ix = np.where((XS >= lo[0]) & (XS <= hi[0]))[0]
        iy = np.where((YS >= lo[1]) & (YS <= hi[1]))[0]
        if not len(ix) or not len(iy): continue
        X, Y = np.meshgrid(XS[ix], YS[iy])
        v0, v1 = b[:2] - a[:2], c[:2] - a[:2]
        den = v0[0] * v1[1] - v1[0] * v0[1]
        if abs(den) < 1e-12: continue
        px, py = X - a[0], Y - a[1]
        u = (px * v1[1] - v1[0] * py) / den
        v = (v0[0] * py - px * v0[1]) / den
        inside = (u >= -1e-9) & (v >= -1e-9) & (u + v <= 1 + 1e-9)
        z = a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2])
        sub = Z[np.ix_(iy, ix)]
        Z[np.ix_(iy, ix)] = np.where(inside, np.maximum(sub, z), sub)
    Z[~np.isfinite(Z)] = np.nan
    return Z


if __name__ == "__main__":
    S, out = sys.argv[1], sys.argv[2]
    m, *_ = meta(S)
    B = builds(S, sys.argv[3:])
    n = next(iter(B.values())).shape[1]
    T, _, _ = skin_triangles(n)
    res = {"heads": np.array(m["heads"]), "xs": XS, "ys": YS}
    K = os.environ.get("KOTOR_DIR", f"{S}/obj")
    res["kotor"] = np.array([depth(kotor(K, h)) for h in m["heads"]])
    for name, D in B.items():
        res[name] = np.array([depth(D[i][T]) for i in range(len(m["heads"]))])
    np.savez(out, **res)

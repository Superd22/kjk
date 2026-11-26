"""The bags under the eyes: how deep a trough the skin makes under each eye, seen in profile, against KOTOR's (round 2 of the top of the
face, head-notes/kjk-makehuman-slider-test-2026-11-25.md).

The skin is read on vertical slices 20 to 44 mm from the middle, every 2 mm, on both sides. On each slice, the profile is the front-most
point of the skin every 1 mm from 3 to 28 mm under the eyes' line (head frame, mm). A trough is a place lower than the skin on both
sides of it: its depth is the smaller of the highest point above it and the highest point below it, less its own depth. KOTOR's skin under
the eye climbs steadily to the cheek, so its troughs are near 0. A ledge under the lid that falls back to a cheek left behind reads as a
trough. A head's value is the median over its slices of the deepest trough, in mm.

Usage: python -I top_bags.py <out.json> <label=full build dir> ...   (KOTOR is added as "kotor"). Prints the median over the heads, and
how many heads have troughs deeper than KOTOR's by more than MARGIN (0.5) mm."""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
from top_lib import LOCAL, THEADS
from top_mesh import load
from top_rough import objf, sample, K0

MARGIN = float(os.environ.get("MARGIN", "0.5"))
XS = [s * x for s in (1, -1) for x in range(20, 45, 2)]
YS = np.arange(-28, -2.5, 1.0)


def troughs(P):
    out = []
    for x in XS:
        m = (np.abs(P[:, 0] - x) < 0.5) & (P[:, 2] > 0)
        Q = P[m]
        z = np.array([Q[np.abs(Q[:, 1] - y) < 0.5, 2].max(initial=-np.inf) for y in YS])
        if not np.isfinite(z).all():
            continue
        above = np.maximum.accumulate(z[::-1])[::-1]
        below = np.maximum.accumulate(z)
        out.append(float((np.minimum(above, below) - z).max()))
    return float(np.median(out)) if out else None


if __name__ == "__main__":
    out_f = sys.argv[1]
    srcs = [a.split("=", 1) for a in sys.argv[2:]]
    mesh = {d: load(d) for _, d in srcs}
    rows = {}
    for h in THEADS:
        kv, kt = objf(os.path.join(K0, f"{h}_kotor.obj"))
        r = {"kotor": troughs(sample(kv, kt, 0.4)[0])}
        for lab, d in srcs:
            T, skin = mesh[d]
            V = LOCAL(f32(os.path.join(d, f"{h}.full.bin")))
            r[lab] = troughs(sample(V, T[skin[T].all(1)], 0.4)[0])
        rows[h] = r
    json.dump(rows, open(out_f, "w"))
    print("| Build | Deepest trough under the eye, mm (median of heads) | Heads deeper than KOTOR by more than %.1f mm |" % MARGIN)
    print("|---|---|---|")
    for lab in ["kotor"] + [s[0] for s in srcs]:
        v = [rows[h][lab] for h in rows if rows[h][lab] is not None]
        n = sum(1 for h in rows if rows[h][lab] is not None and rows[h]["kotor"] is not None and rows[h][lab] > rows[h]["kotor"] + MARGIN)
        print(f"| {lab} | {np.median(v):.2f} | {'' if lab == 'kotor' else n} |")

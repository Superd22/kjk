"""The eye's opening on viewer builds against KOTOR's, seen from the front, as link 8 read it (top_v4/eye_read.py reads the native
builds of eye_ceiling; this reads the viewer's own builds, mhbuild.mjs with FULL=1).

Seen from the front, the opening is where the eyeball stands in front of the skin. The skin is sampled every 0.3 mm. On a grid of
0.25 mm cells round each eye, a cell is open when the eyeball's front lies ahead of the front-most skin there. The eyeball is the sphere
through its ring of 8 eyeball-centre vertices (hq/lids/data/lid_edges.json), with the radius viewer 2 reads from that ring. The opening's
outline is the open cells next to a closed one. KOTOR's outline is link 4's rim (lm.json). The distance is the mean, over both outlines, of
each point's distance to the other outline, in mm, with no line-up, since the opening's place counts. Width and height are our opening's
less KOTOR's.

Usage: python -I top_opening.py <out.json> <label=full build dir> ...   Prints the median over the eyes."""
import json, os, sys
import numpy as np
from scipy.spatial import cKDTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
from top_lib import LOCAL, THEADS
from top_mesh import load
from top_rough import sample
from top_standoff import E, LM

CELL = 0.25


def dense(poly, step=0.1):
    out = []
    for a, b in zip(poly, np.roll(poly, -1, 0)):
        k = max(1, int(np.ceil(np.linalg.norm(b - a) / step)))
        out.append(a + np.linspace(0, 1, k, endpoint=False)[:, None] * (b - a))
    return np.concatenate(out)


def read(bdir, h, F):
    V = LOCAL(f32(os.path.join(bdir, f"{h}.full.bin")))
    P = sample(V, F, 0.3)[0]
    out = {}
    for k in "LR":
        ring = V[E[k]["eyeball_centre_vertices"]]
        c = ring.mean(0)
        r = 12.3 / 6.907 * np.sqrt(((ring - c) ** 2).sum(1).mean())
        s = "left" if c[0] > LM[h]["mirror_x"] else "right"
        if f"rim_{s}" not in LM[h]:
            continue
        kr = np.array(LM[h][f"rim_{s}"])[:, :2]
        lo, hi = kr.min(0) - 6, kr.max(0) + 6
        Q = P[(P[:, 0] > lo[0]) & (P[:, 0] < hi[0]) & (P[:, 1] > lo[1]) & (P[:, 1] < hi[1])]
        nx, ny = np.ceil((hi - lo) / CELL).astype(int)
        ij = np.floor((Q[:, :2] - lo) / CELL).astype(int)
        top = np.full((nx, ny), -np.inf)
        np.maximum.at(top, (ij[:, 0], ij[:, 1]), Q[:, 2])
        gx, gy = np.meshgrid(lo[0] + (np.arange(nx) + 0.5) * CELL, lo[1] + (np.arange(ny) + 0.5) * CELL, indexing="ij")
        d2 = r * r - (gx - c[0]) ** 2 - (gy - c[1]) ** 2
        ball = np.where(d2 > 0, c[2] + np.sqrt(np.maximum(d2, 0)), -np.inf)
        # a cell with no skin sample in it takes its neighbours' highest skin, so a gap between samples does not read as open
        from scipy.ndimage import maximum_filter
        top = np.where(np.isfinite(top), top, maximum_filter(top, size=3))
        open_ = ball > top
        # the opening is the open region that holds the eyeball's centre seen from the front
        from scipy.ndimage import label as cc, binary_erosion
        lab, _ = cc(open_)
        ci, cj = np.floor((c[:2] - lo) / CELL).astype(int)
        if not (0 <= ci < nx and 0 <= cj < ny) or lab[ci, cj] == 0:
            continue
        reg = lab == lab[ci, cj]
        edge = reg & ~binary_erosion(reg)
        ours = np.c_[gx[edge], gy[edge]]
        kd = dense(kr)
        d = 0.5 * (cKDTree(kd).query(ours)[0].mean() + cKDTree(ours).query(kd)[0].mean())
        out[s] = {"dist": float(d), "width": float(np.ptp(ours[:, 0]) - np.ptp(kd[:, 0])), "height": float(np.ptp(ours[:, 1]) - np.ptp(kd[:, 1]))}
    return out


if __name__ == "__main__":
    out_f = sys.argv[1]
    srcs = [a.split("=", 1) for a in sys.argv[2:]]
    res = {}
    print("| Build | Mean distance to KOTOR's outline, mm (median / 90th percentile of the eyes) | Width, mm | Height, mm | Eyes read |")
    print("|---|---|---|---|---|")
    for lab, bdir in srcs:
        T, skin = load(bdir)
        F = T[skin[T].all(1)]
        res[lab] = {h: read(bdir, h, F) for h in THEADS if h in LM}
        x = [e for r in res[lab].values() for e in r.values()]
        d = np.array([e["dist"] for e in x])
        print(f"| {lab} | {np.median(d):.2f} / {np.percentile(d, 90):.2f} | {np.median([e['width'] for e in x]):+.2f} | "
              f"{np.median([e['height'] for e in x]):+.2f} | {len(x)} |", flush=True)
    json.dump(res, open(out_f, "w"))

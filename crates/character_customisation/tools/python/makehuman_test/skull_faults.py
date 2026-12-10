"""Faults of finished skull builds on the viewer's own mesh (mhbuild.mjs FULL=1): turned triangles against the same head with the skull's sets at rest, and the rise of
the angle between two neighbouring triangles (the crease) against the same head with the skull's sets at rest. Read on the skin the skull
solves and within 15 mm of it, in three places: below the ears (the skin behind the back of the jaw, jaw_faultsplit.py's box), the ear's
flap, and everywhere else.

Usage: python -I skull_faults.py <build dir> <rest dir> <base build dir: any FULL=1 build of a head at rest, for the turn's reference>
       [out.json]   (out.json gets each head's faults)"""
import json, os, sys
import numpy as np
from scipy.spatial import cKDTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skull_lib import *
from skull_solve_masks import SOLVED

bdir, rdir = sys.argv[1:3]
names = heads()
V0, TT = build_full(rdir, names[0])
hid = np.zeros(len(V0), bool)
hid[:VC] = ~u8("skin").astype(bool)[group]
ref_m = LOCAL(base()[first])
near = cKDTree(ref_m[SOLVED]).query(LOCAL(base())[group[np.arange(VC)]])[0] <= 15
use = np.zeros(len(V0), bool); use[:VC] = near
# a new vertex of the finer triangles counts where its triangle's old vertices count
TT = TT[~hid[TT].any(1)]
TT = TT[(use[TT] | (TT >= VC)).all(1) & use[TT].any(1)]
edges = {}
for t, tri in enumerate(TT):
    for a, b in ((0, 1), (1, 2), (2, 0)):
        edges.setdefault(tuple(sorted((tri[a], tri[b]))), []).append(t)
PAIRS = np.array([v for v in edges.values() if len(v) == 2])


def normals(V):
    n = np.cross(V[TT[:, 1]] - V[TT[:, 0]], V[TT[:, 2]] - V[TT[:, 0]])
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-15)


def angles(n):
    return np.degrees(np.arccos(np.clip((n[PAIRS[:, 0]] * n[PAIRS[:, 1]]).sum(1), -1, 1)))


Vb = build_full(sys.argv[3], names[0])[0] if len(sys.argv) > 3 else V0
c = Vb[TT].mean(1)
x, y, z = np.abs(c[:, 0]), c[:, 1], c[:, 2]
below = (x > 58) & (y > -62) & (y < -38) & (z > -95) & (z < -50)
ear = (x > 50) & (y >= -38) & (y < 22) & (z > -118) & (z < -62)
place = np.where(below, "below the ears", np.where(ear, "ear", "elsewhere"))
out = {}
tot = {p: [0, 0] for p in ("below the ears", "ear", "elsewhere")}
crease = {p: 0 for p in tot}
for h in names:
    V = build_full(bdir, h)[0]
    R = build_full(rdir, h)[0]
    n, nr = normals(V), normals(R)
    turned = (n * nr).sum(1) < 0
    rise = angles(n) - angles(nr)
    rp = place[PAIRS[:, 0]]
    o = {}
    for p in tot:
        k = int((turned & (place == p)).sum())
        tot[p][0] += k; tot[p][1] += k > 0
        cr = float(rise[rp == p].max()) if (rp == p).any() else 0.0
        crease[p] += cr > 45
        o[p] = {"turned": k, "crease": cr}
    out[h] = o
print(f"{bdir}: " + "; ".join(f"{p}: turned {tot[p][0]} on {tot[p][1]} heads, crease rise over 45 degrees on {crease[p]} heads" for p in tot))
worst = sorted(names, key=lambda h: -max(out[h][p]["turned"] * 100 + out[h][p]["crease"] for p in tot))[:8]
for h in worst:
    print(f"  {h:22s} " + ", ".join(f"{p} {out[h][p]['turned']} / {out[h][p]['crease']:.0f}" for p in tot))
if len(sys.argv) > 4:
    json.dump(out, open(sys.argv[4], "w"))

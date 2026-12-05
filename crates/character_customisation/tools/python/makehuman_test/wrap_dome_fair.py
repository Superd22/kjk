"""Fairs the "Skull wrap" sliders' movement over the dome, so that no slider comes to a point at the top of the head, and solves each
head's wrap values again so that its skull keeps the same shape away from the top.

The movement is smoothed on the merged skin (one value per welded vertex), by ROUNDS rounds of Laplacian smoothing, over the vertices less
than DOME mm under the head's top on the shared base; the smoothed movement is blended in fully down to FULL mm under the top and fades to
the slider's own movement at DOME mm. Each head's four wrap values are then refitted by least squares, so that the four fields' sum matches
the old sum on every field vertex more than CAP mm under the top. The ranges are set from the new values.

Usage: python -I wrap_dome_fair.py <makehuman_test dir> <sliders in> <values in> <sliders out> <values out>
   env DOME (45), FULL (30), ROUNDS (60), CAP (12)"""
import sys, os, json, numpy as np
sys.path.insert(0, sys.argv[1])
from skull_lib import *
sin, vin, sout, vout = sys.argv[2:6]
DOME, FULL, ROUNDS, CAP = (float(os.environ.get(k, d)) for k, d in (("DOME", 45), ("FULL", 30), ("ROUNDS", 60), ("CAP", 12)))
d = json.load(open(sin)); V = json.load(open(vin))
B = LOCAL(base()); depth = B[:, 1].max() - B[:, 1]
M = group.max() + 1
T = merged_tris()
nb = [set() for _ in range(M)]
for a, b, c in T:
    nb[a] |= {b, c}; nb[b] |= {a, c}; nb[c] |= {a, b}
mdepth = np.full(M, np.inf)
np.minimum.at(mdepth, group, depth)
region = mdepth < DOME
w = np.clip((DOME - mdepth) / (DOME - FULL), 0, 1)
wraps = [s for s in d["sliders"] if s["name"].startswith("Skull wrap")]
old = {}
for s in wraps:
    v = np.array(s["vertices"]); m = np.array(s["moves"]).reshape(-1, 3)
    full = np.zeros((d["vertex_count"], 3)); full[v] = m
    old[s["name"]] = full.copy()
    mm = np.zeros((M, 3)); cnt = np.zeros(M)
    np.add.at(mm, group, full); np.add.at(cnt, group, 1); mm /= np.maximum(cnt, 1)[:, None]
    sm = mm.copy()
    idx = np.nonzero(region)[0]
    nbl = [np.array(sorted(nb[i])) for i in idx]
    for _ in range(int(ROUNDS)):
        new = sm.copy()
        for i, n in zip(idx, nbl):
            if len(n): new[i] = 0.5 * sm[i] + 0.5 * sm[n].mean(0)
        sm = new
    out = mm + w[:, None] * (sm - mm)
    kit = out[group]
    keep = np.nonzero(np.linalg.norm(kit, axis=1) > 0)[0]
    s["vertices"] = keep.tolist(); s["moves"] = kit[keep].reshape(-1).round(9).tolist()
    s["_new"] = kit
names = [s["name"] for s in wraps]
fv = np.unique(np.concatenate([np.array(s["vertices"]) for s in wraps]))
sel = fv[depth[fv] > CAP]
A = np.stack([s["_new"][sel].reshape(-1) for s in wraps], 1)
Ao = np.stack([old[n][sel].reshape(-1) for n in names], 1)
res = {}
for h, vals in V.items():
    x0 = np.array([vals.get("skull:" + n, 0.0) for n in names])
    x, *_ = np.linalg.lstsq(A, Ao @ x0, rcond=None)
    for n, xv in zip(names, x): vals["skull:" + n] = float(xv)
    res[h] = (x0, x, float(np.linalg.norm(A @ x - Ao @ x0) / np.sqrt(len(sel)) * 1000))
for s in wraps:
    del s["_new"]
    xs = [V[h]["skull:" + s["name"]] for h in V]
    s["low"], s["high"] = round(min(xs), 3), round(max(xs), 3)
json.dump(d, open(sout, "w")); json.dump(V, open(vout, "w"))
rms = sorted((r[2], h) for h, r in res.items())
print("refit gap away from the top, RMS per vertex (mm): median %.3f, worst %s" % (np.median([r[0] for r in rms]), rms[-3:]))
for h in ["pfha05", "pmha04", "mod_narve_canderous", "sith_app"]:
    print(h, np.round(res[h][0], 2), "->", np.round(res[h][1], 2))

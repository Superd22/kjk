"""What each slider does to a head at the two ends of its range: `extremes_check.py <set.npz> <head> [low% high%]`, with JAW_SPLIT as for the set. The
range is the panel's (the lowest and highest value of any head, with 0 inside it), or the given percentiles of the heads' values. The head keeps its own
values for every other slider. Two numbers per end:
- crease: the largest angle (degrees) by which two neighbouring triangles in the jaw bend more than on the head's own build;
- bump: the largest distance (mm) by which a vertex's movement stands out of the mean movement of its neighbours, which is a dip or a bulge.
The sliders are listed worst first."""
import sys
from collections import defaultdict
import numpy as np
from jaw_design_frame import TRIS, HIDDEN

z = np.load(sys.argv[1]); h = list(z["heads"]).index(sys.argv[2])
pct = [float(a) for a in sys.argv[3:5]] if len(sys.argv) > 4 else None
M, V, names, ref = z["M"], z["values"], list(z["names"]), z["ref"]
VALL = V.copy()
vis = ~HIDDEN[TRIS].any(1)
E = defaultdict(list)
for i, t in enumerate(TRIS):
    if vis[i]:
        for a, b in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0])): E[(min(a, b), max(a, b))].append(i)
E = [(e, ts) for e, ts in E.items() if len(ts) == 2]
A, B = np.array([ts[0] for _, ts in E]), np.array([ts[1] for _, ts in E])
mid = np.array([ref[list(e)].mean(0) for e, _ in E])
box = (np.abs(mid[:, 0]) < 60) & (mid[:, 1] < -60) & (mid[:, 2] > -90)
nb = defaultdict(set)
for (a, b), _ in E: nb[a].add(b); nb[b].add(a)
vv = np.array(sorted(nb)); NB = [np.array(sorted(nb[v])) for v in vv]


def dihedral(v):
    n = np.cross(v[TRIS[:, 1]] - v[TRIS[:, 0]], v[TRIS[:, 2]] - v[TRIS[:, 0]]); n /= np.linalg.norm(n, axis=1, keepdims=True) + 1e-12
    return np.degrees(np.arccos(np.clip((n[A] * n[B]).sum(1), -1, 1)))


# NEUTRAL=1 starts from the head with every slider at 0 and only the base, as a player starts, instead of the head's own values
if __import__("os").environ.get("NEUTRAL"):
    V = V.copy(); V[h] = [1.0 if n == "Jaw base" else 0.0 for n in names]
own = z["rest"][h] + np.tensordot(V[h], M, 1); d0 = dihedral(own)
rows = []
for k in range(len(M)):
    if names[k] == "Jaw base": continue
    lo, hi = (np.percentile(VALL[:, k], pct) if pct else (min(VALL[:, k].min(), 0), max(VALL[:, k].max(), 0)))
    out = []
    for x in (lo, hi):
        dm = (x - V[h, k]) * M[k]
        crease = float((dihedral(own + dm) - d0)[box].max())
        lap = np.array([np.linalg.norm(dm[v] - dm[n].mean(0)) for v, n in zip(vv, NB)])
        out += [x, crease, float(lap.max()), ref[vv[lap.argmax()]]]
    rows.append((max(out[1], out[5]), names[k], out))
rows.sort(key=lambda r: -r[0])
print(f"{'slider':34s} {'low':>6s} {'crease':>6s} {'bump':>5s}   {'high':>6s} {'crease':>6s} {'bump':>5s}  worst bump at")
for _, n, o in rows:
    at = o[3] if o[2] > o[6] else o[7]
    print(f"{n:34s} {o[0]:6.1f} {o[1]:6.0f} {o[2]:5.2f}   {o[4]:6.1f} {o[5]:6.0f} {o[6]:5.2f}  {np.round(at).astype(int).tolist()}")

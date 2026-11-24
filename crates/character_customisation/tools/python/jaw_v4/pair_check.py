"""Creases and bumps of several sliders set at once, from the neutral head (every slider at 0 and the base): `pair_check.py <set.npz> <head>
"<slider>=<min|max|value>,<slider>=<...>" ...`, with JAW_SPLIT as for the set. Each argument after the head is one combination. The crease is the
largest angle (degrees) by which two neighbouring triangles in the jaw bend more than on the neutral head, the bump the largest distance (mm) by which
a vertex's movement stands out of its neighbours' mean."""
import sys
from collections import defaultdict
import numpy as np
from jaw_design_frame import TRIS, HIDDEN

z = np.load(sys.argv[1]); h = list(z["heads"]).index(sys.argv[2])
M, V, names, ref = z["M"], z["values"], list(z["names"]), z["ref"]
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


v0 = np.array([1.0 if n == "Jaw base" else 0.0 for n in names])
own = z["rest"][h] + np.tensordot(v0, M, 1); d0 = dihedral(own)
for combo in sys.argv[3:]:
    v = v0.copy(); label = []
    for part in combo.split(","):
        n, x = part.rsplit("=", 1); k = names.index(n)
        val = V[:, k].max() if x == "max" else V[:, k].min() if x == "min" else float(x)
        v[k] = val; label.append(f"{n} {val:.1f}")
    dm = np.tensordot(v - v0, M, 1)
    crease = (dihedral(own + dm) - d0)[box]
    lap = np.array([np.linalg.norm(dm[a] - dm[n].mean(0)) for a, n in zip(vv, NB)])
    print(f"{' + '.join(label):60s} crease {crease.max():5.0f}  bump {lap.max():5.2f} at {np.round(ref[vv[lap.argmax()]]).astype(int).tolist()}")

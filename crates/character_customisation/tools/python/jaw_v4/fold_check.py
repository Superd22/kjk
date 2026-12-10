"""Folds that a slider set makes in the jaw and are not in the targets: `fold_check.py <set.npz> ...`, with JAW_SPLIT as for the set. For every head, the
angle between neighbouring triangles is compared with the same angle on the head's target, over the edges within 50 mm of the middle, below 90 mm under
the eyes and in front of 70 mm behind them. A fold is an edge that turns more than 40 degrees beyond its target. Prints the heads with a fold and the worst."""
import sys
from collections import defaultdict
import numpy as np
from jaw_design_frame import TRIS, HIDDEN

vis = ~HIDDEN[TRIS].any(1)
E = defaultdict(list)
for i, t in enumerate(TRIS):
    if vis[i]:
        for a, b in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0])): E[(min(a, b), max(a, b))].append(i)
E = [(e, ts) for e, ts in E.items() if len(ts) == 2]
A, B = np.array([ts[0] for _, ts in E]), np.array([ts[1] for _, ts in E])


def dihedral(v):
    n = np.cross(v[TRIS[:, 1]] - v[TRIS[:, 0]], v[TRIS[:, 2]] - v[TRIS[:, 0]]); n /= np.linalg.norm(n, axis=1, keepdims=True) + 1e-12
    return np.degrees(np.arccos(np.clip((n[A] * n[B]).sum(1), -1, 1)))


for path in sys.argv[1:]:
    z = np.load(path); heads = list(z["heads"]); ref = z["ref"]
    mid = np.array([ref[list(e)].mean(0) for e, _ in E])
    box = (np.abs(mid[:, 0]) < 50) & (mid[:, 1] < -90) & (mid[:, 2] > -70)
    worst = []
    for i, h in enumerate(heads):
        d = dihedral(z["rest"][i] + np.tensordot(z["values"][i], z["M"], 1))[box] - dihedral(z["rest"][i] + z["Ts"][i])[box]
        k = int(np.argmax(d)); worst.append((float(d[k]), h, mid[box][k].round(0).tolist()))
    worst.sort(reverse=True)
    print(f"{path.split('/')[-1]}: {sum(w[0] > 40 for w in worst)} heads with a fold; worst " + ", ".join(f"{h} {a:.0f} at {p}" for a, h, p in worst[:4]))

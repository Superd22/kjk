"""How rough a slider set leaves the skin, part by part, against the targets: `rough_check.py <coverage_targets.json> <set.npz> ...`, with JAW_SPLIT as
for the set. For every head, each edge's angle between its two triangles is compared with the same angle on the head's target, and the mean of the
absolute differences (degrees) over the edges of each part is read. The number is the median over the heads. Ripples that stay under `fold_check.py`'s
40 degrees show here."""
import sys, json
from collections import defaultdict
import numpy as np
from jaw_design_frame import TRIS, HIDDEN
from parts import PARTS

lab = np.array(json.load(open(sys.argv[1]))["label"])
vis = ~HIDDEN[TRIS].any(1)
E = defaultdict(list)
for i, t in enumerate(TRIS):
    if vis[i]:
        for a, b in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0])): E[(min(a, b), max(a, b))].append(i)
E = [(e, ts) for e, ts in E.items() if len(ts) == 2]
A, B = np.array([ts[0] for _, ts in E]), np.array([ts[1] for _, ts in E])
ep = np.array([lab[e[0]] if lab[e[0]] == lab[e[1]] else -1 for e, _ in E])


def dihedral(v):
    n = np.cross(v[TRIS[:, 1]] - v[TRIS[:, 0]], v[TRIS[:, 2]] - v[TRIS[:, 0]]); n /= np.linalg.norm(n, axis=1, keepdims=True) + 1e-12
    return np.degrees(np.arccos(np.clip((n[A] * n[B]).sum(1), -1, 1)))


print(f"{'set':10s} " + " ".join(f"{PARTS[p][:14]:>14s}" for p in range(1, 7)))
for path in sys.argv[2:]:
    z = np.load(path)
    D = np.array([np.abs(dihedral(z["rest"][i] + np.tensordot(z["values"][i], z["M"], 1)) - dihedral(z["rest"][i] + z["Ts"][i])) for i in range(len(z["heads"]))])
    print(f"{path.split('design_')[-1][:-4]:10s} " + " ".join(f"{np.median(D[:, ep == p].mean(1)):14.2f}" for p in range(1, 7)))

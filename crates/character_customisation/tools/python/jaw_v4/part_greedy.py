"""Searches for the next handles of the whole jaw on the leftover of a slider set, part by part: `part_greedy.py <coverage_targets.json> <targets design.npz>
<set.npz> <steps> <radius> <part number> ...` (the part numbers of `parts.PARTS`). Each candidate is a vertex of the right half of the given parts (a mirrored pair,
or alone on the middle) with the axis x, y or z. Its value on a head is the leftover's movement there along the axis, and its field at each vertex within the
radius is the ridge regression of the leftover on that value, faded to zero at the edge. The other sliders are not refitted, so the gain is a little low. The
best candidate is added to the leftover and the search goes on."""
import sys, json, numpy as np
from scipy.spatial import cKDTree
from parts import PARTS

lab = np.array(json.load(open(sys.argv[1]))["label"])
d = np.load(sys.argv[2]); z = np.load(sys.argv[3])
STEPS, RAD = int(sys.argv[4]), float(sys.argv[5]); want = [int(a) for a in sys.argv[6:]]
ref = d["ref"]; R = d["Ts"] - np.tensordot(z["values"], z["M"], 1)
area = np.isin(lab, want); idx = np.flatnonzero(area)
H = len(R)
score = lambda R: float(np.median(np.linalg.norm(R[:, idx], axis=2).mean(1)))
print(f"parts {[PARTS[k] for k in want]}, {len(idx)} vertices, start {score(R):.3f} mm")
tree = cKDTree(ref); mir = tree.query(ref * [-1, 1, 1])[1]
cands = [(v, a) for v in idx if ref[v, 0] >= -2.5 for a in range(3) if not (abs(ref[v, 0]) < 2.5 and a == 0)]
for step in range(STEPS):
    best = None
    for v, a in cands:
        pts = [v] if abs(ref[v, 0]) < 2.5 else [v, mir[v]]
        sg = [1, -1 if a == 0 else 1]
        x = np.mean([R[:, p, a] * s for p, s in zip(pts, sg)], 0)
        if x @ x < 1e-9: continue
        dist = np.min([np.linalg.norm(ref[idx] - ref[p], axis=1) for p in pts], 0)
        inn = dist < RAD; vi = idx[inn]; fade = (1 - (dist[inn] / RAD) ** 2) ** 2
        m = np.einsum("h,hvc->vc", x, R[:, vi]) / (x @ x * 1.02) * fade[:, None]
        Rn = R.copy(); Rn[:, vi] -= x[:, None, None] * m[None]
        s = score(Rn)
        if best is None or s < best[0]: best = (s, v, a, Rn)
    s, v, a, R = best
    print(f"step {step + 1}: {s:.3f} mm, at {ref[v].round(1).tolist()} along {'xyz'[a]}", flush=True)

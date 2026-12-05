"""Link 9's second coverage count, on the targets instead of the descriptors: for each part, how far a plain PCA of the heads' targets with k
modes leaves each vertex from its target, which is the bound for any set of k controls on that part, next to the leftover of given slider
sets. A design vertex takes the part that KOTOR's parts (`parts.split`) give its fitted place on most heads. Only the fit's free vertices
count, because outside them the targets are viewer 2's build.

`coverage_targets.py <scratch> <targets design.npz> <out.json> [<tag>=<set.npz> ...]`. Run with JAW_SPLIT as for the design."""
import sys, json, numpy as np
from scipy.spatial import cKDTree
from parts import split, PARTS
from common import frame
from jaw_design_frame import WORLD

S, DES, OUT = sys.argv[1:4]
sets = [a.split("=", 1) for a in sys.argv[4:]]
d = np.load(DES)
heads, fit, Ts, free = list(d["heads"]), d["fit"], d["Ts"], d["free"]
votes = np.zeros((len(free), len(PARTS)), int)
for i, h in enumerate(heads):
    kv, _, part = split(h, S)
    dist, j = cKDTree(kv).query(frame(h, f"{S}/k0")(WORLD(fit[i])))
    ok = free & (dist < 4)
    np.add.at(votes, (np.flatnonzero(ok), part[j[ok]]), 1)
label = np.where(votes.sum(1) >= len(heads) // 2, votes.argmax(1), -1)


def leftover(R, m):
    """The median over heads of each head's mean distance (mm) from target, over the vertices in m."""
    return float(np.median(np.linalg.norm(R[:, m], axis=2).mean(1)))


def pca_curve(m, kmax=12):
    X = Ts[:, m].reshape(len(heads), -1)
    Xc = X - X.mean(0)
    u, s, vt = np.linalg.svd(Xc, full_matrices=False)
    out = []
    for k in range(kmax + 1):
        R = Xc - (u[:, :k] * s[:k]) @ vt[:k]
        out.append(leftover(R.reshape(len(heads), -1, 3), slice(None)))
    return out


res = {"parts": {}}
masks = {PARTS[k]: label == k for k in range(1, len(PARTS))}
masks["whole feature"] = label >= 1
loaded = {tag: np.load(p) for tag, p in sets}
print("vertices per part:", {k: int(m.sum()) for k, m in masks.items()})
print(f"{'part':16s} " + " ".join(f"k={k:<3d}" for k in (0, 1, 2, 3, 4, 5, 6, 8, 10, 12)) + "  " + "  ".join(f"{t:>6s}" for t in loaded))
for name, m in masks.items():
    if m.sum() < 3: continue
    c = pca_curve(m, 30 if name == "whole feature" else 12)
    row = {"vertices": int(m.sum()), "pca": c}
    for tag, z in loaded.items():
        row[tag] = leftover(Ts - np.tensordot(z["values"], z["M"], 1), m)
    res["parts"][name] = row
    print(f"{name:16s} " + " ".join(f"{c[k]:5.2f}" for k in (0, 1, 2, 3, 4, 5, 6, 8, 10, 12)) + "  " + "  ".join(f"{row[t]:6.2f}" for t in loaded))
c = res["parts"]["whole feature"]["pca"]
print("whole feature, modes for a leftover of 0.5, 0.4, 0.3 mm:", [next((k for k, x in enumerate(c) if x <= q), None) for q in (0.5, 0.4, 0.3)])
res["label"] = label.tolist()
json.dump(res, open(OUT, "w"))

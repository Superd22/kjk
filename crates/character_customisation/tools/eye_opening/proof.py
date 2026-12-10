# The four checks' numbers for the visible-opening outline: outline distance aligned on the eyeball's centre (position counts), and
# shape distance with position and size taken out (centroids together, areas equal, reported at a length of 24 mm).
import json, sys, itertools
import numpy as np
from scipy import ndimage
sys.path.insert(0, sys.argv[1] + "/tools")
from outline import load, EXCLUDED, shift
d = sys.argv[2]; var = sys.argv[3]
meta = json.load(open(f"{d}/meta.json"))
heads = sorted({k.rsplit("_", 1)[0] for k in meta} - EXCLUDED)
FRAME = sys.argv[5] if len(sys.argv) > 5 else "ball"
def contour(a, mm, off=(0.0, 0.0)):
    er = ndimage.binary_erosion(a)
    ys, xs = np.nonzero(a & ~er); c = a.shape[0] / 2 - 0.5
    return np.stack([(xs - c) * mm + off[0], (c - ys) * mm + off[1]], 1), a.sum() * mm * mm
def sym(p, q):
    from scipy.spatial import cKDTree
    return 0.5 * (cKDTree(q).query(p)[0].mean() + cKDTree(p).query(q)[0].mean())
def norm(p, area):
    return (p - p.mean(0)) / np.sqrt(area) * 11.3   # every eye scaled to the area of a typical KOTOR eye (128 mm2)
C = {}
for h in heads:
    for who in ("k", "o"):
        for side in ("pos", "neg"):
            a, mm = load(d, h, who, side, var, meta)
            C[(h, who, side)] = contour(a, mm, shift(meta, h, who, side, var) if FRAME == "head" else (0.0, 0.0))
def dist(x, y, shape):
    (p, ap), (q, aq) = C[x], C[y]
    return sym(norm(p, ap), norm(q, aq)) if shape else sym(p, q)
res = {}
for shape in (False, True):
    nm = "shape" if shape else "outline"
    lr = [dist((h, "k", "pos"), (h, "k", "neg"), shape) for h in heads]
    M = np.array([[dist((a, "k", "neg"), (b, "k", "pos"), shape) for b in heads] for a in heads])
    off = M[~np.eye(len(heads), dtype=bool)]
    own = sum(int(np.argmin(M[i]) == i) for i in range(len(heads)))
    ours = [np.mean([dist((h, "o", s), (h, "k", s), shape) for s in ("pos", "neg")]) for h in heads]
    res[nm] = dict(lr=np.median(lr), between=np.median(off), ratio=np.median(off) / np.median(lr), own=own, n=len(heads),
                   ours=np.median(ours), ours_list=dict(zip(heads, map(float, ours))), lr_list=dict(zip(heads, map(float, lr))),
                   nearest={heads[i]: heads[int(np.argmin(M[i]))] for i in range(len(heads))})
    print(f"{var} {nm}: KOTOR left against right {np.median(lr):.2f} mm, two heads {np.median(off):.2f} mm ({np.median(off)/np.median(lr):.1f} times), own head nearest {own}/{len(heads)}, ours against KOTOR {np.median(ours):.2f} mm")
    iu = np.triu_indices(len(heads), 1); Ms = (M + M.T) / 2
    order = np.argsort(Ms[iu])
    res[nm]["alike"] = [(heads[iu[0][i]], heads[iu[1][i]], float(Ms[iu][i])) for i in order[:3]]
    res[nm]["apart"] = [(heads[iu[0][i]], heads[iu[1][i]], float(Ms[iu][i])) for i in order[-3:]]
json.dump(res, open(sys.argv[4], "w"), default=float)

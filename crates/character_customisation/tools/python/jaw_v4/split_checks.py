"""Two checks of the split jaw against the unsplit one, on every head: the jaw edge's turn (as `edge.py`, read at the head's own landmarks of
`ours_s/lm.json` for every stage, so the stages differ only in the skin) against KOTOR's flat-mesh reading, and the ripple along the seam
(as `seam_ripple.py`, the bump reading's 95th percentile within 12 mm of the shared seam row, with `ROUNDS` of smoothing: 1 for the 4,553
mesh and 2 for the split one, whose edges are half as long).
`split_checks.py <scratch> <out.json> <tag>=<path with {h}> ... -- <head> ...`; a path starting with `live:` is viewer 2's build."""
import sys, json, numpy as np
from scipy.sparse import coo_matrix, diags
from scipy.spatial import cKDTree
from common import obj, frame
import edge
from edge import read
edge.MAXD = 8.0
import relief as R

S, OUT = sys.argv[1:3]
cut = sys.argv.index("--")
stages = [a.split("=", 1) for a in sys.argv[3:cut]]
heads = sys.argv[cut + 1:]
J = json.load(open(f"{S}/ours_s/lm.json"))
K = json.load(open(f"{S}/flatread/edge_k.json"))
row = json.load(open(f"{S}/pins/row.json"))
ref = np.load(f"{S}/design_s18.npz")["ref"]
n0 = len(R.HIDDEN)


def smoother(t, n):
    e = np.r_[t[:, [0, 1]], t[:, [1, 2]], t[:, [2, 0]]]
    e = np.r_[e, e[:, ::-1]]
    A = coo_matrix((np.ones(len(e)), (e[:, 0], e[:, 1])), shape=(n, n)).tocsr(); A.data[:] = 1
    return diags(1 / np.maximum(A.sum(1).A1, 1)) @ A


def ripple_of(v, t, hidden, rounds, band):
    W = smoother(t, len(v)); s = v.copy()
    for _ in range(rounds):
        s = s + 0.5 * (W @ s - s); s = s - 0.53 * (W @ s - s)
    nn = np.zeros_like(v); f = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    for k in range(3): np.add.at(nn, t[:, k], f)
    nn /= np.linalg.norm(nn, axis=1, keepdims=True) + 1e-12
    r = np.abs(((v - s) * nn).sum(1))
    return float(np.percentile(r[band(v) & ~hidden], 95))


out = {}
for h in heads:
    to = frame(h, f"{S}/k0")
    kt = np.array(K[h]["left"] + K[h]["right"])
    out[h] = {}
    for tag, tpl in stages:
        path = tpl.format(h=h)
        if path.startswith("live:"):
            v, t = R.load(h, path, S), R.TRIS
        else:
            v, t = obj(path); v = to(v)
        r = np.array([read(v, t, J[h], s) for s in ("left", "right")]).reshape(-1, 2)
        gap = np.abs(r - kt)
        hidden = np.zeros(len(v), bool); hidden[:n0] = R.HIDDEN
        if len(v) > n0:
            from jaw_design_frame import PARENTS
            hidden[n0:] = R.HIDDEN[PARENTS].any(1)
        tree = cKDTree(v[row["left"] + row["right"]])
        band = lambda p: (tree.query(p)[0] < 12) & (p[:, 1] < -75) & (np.abs(p[:, 0]) < 50)
        out[h][tag] = {"turn": np.nanmedian(r[:, 0]), "sharp": np.nanmedian(r[:, 1]), "turn_gap": np.nanmedian(gap[:, 0]), "sharp_gap": np.nanmedian(gap[:, 1]),
                       "ripple": ripple_of(v, t, hidden, 2 if len(v) > n0 else 1, band)}
        out[h][tag] = {k: float(x) for k, x in out[h][tag].items()}
json.dump(out, open(OUT, "w"))
print("KOTOR turn", np.nanmedian([np.nanmedian(np.array(K[h]["left"] + K[h]["right"])[:, 0]) for h in heads]), "sharp", np.nanmedian([np.nanmedian(np.array(K[h]["left"] + K[h]["right"])[:, 1]) for h in heads]))
print("stage           turn  sharp  turn_gap sharp_gap ripple")
for tag, _ in stages:
    m = lambda k: np.nanmedian([out[h][tag][k] for h in heads])
    print(f"{tag:14s} {m('turn'):5.1f} {m('sharp'):6.1f} {m('turn_gap'):8.1f} {m('sharp_gap'):9.1f} {m('ripple'):7.3f}")

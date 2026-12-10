"""Gives one local slider of a brow set a new shape and writes the set again under a new name, with every other slider as it was (round 5).

Round 5 found that "Hollow under the inner brow" folds the skin over the inner corner of the eye at its low end: its movement climbs from
nothing to its full size within about 4 mm of skin above the opening, so at -5 and below it brings the inner brow forward over the lid as a
ledge (fold.py). The movement is faired again here, as top_add.py's FAIR_MM does, but only on this slider and only FAIR_MM (default 10) mm
along the skin, with the opening's edge, the still skin and the socket's lining held at zero. LID_FADE_MM (0: none) also fades it off the
opening's edge over that many mm. One unit then moves its largest point by 1 mm again. The heads' values and the range are not carried
over: they come from solving the new set again (top_guard.sh), as for every slider.

The ends on the shared base are read as top_add.py reads them (crease rise between neighbouring triangles, turned triangles), at the old
range scaled to the new unit.

Usage: python -I top_reshape.py <set> <new set> <slider name>   (env TOPSET=<set> TOPDIR=<toptest folder>, as top_lib.py)"""
import json, os, shutil, sys
import numpy as np
from scipy.sparse import coo_matrix, diags
from scipy.sparse.linalg import spsolve
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from top_lib import *

src, dst, name = sys.argv[1:4]
FAIR = float(os.environ.get("FAIR_MM", "10"))
LFADE = float(os.environ.get("LID_FADE_MM", "0"))

T = triangles()
FT = T[~HIDDEN[T].any(1)]
e = np.unique(np.sort(np.r_[FT[:, [0, 1]], FT[:, [1, 2]], FT[:, [2, 0]]], 1), axis=0)
ref = ext_all(base(), np.zeros((NS, 3)))

k = [s["name"] for s in top_sliders].index(name)
s = top_sliders[k]
w = np.zeros((4750, 3)); w[s["vertices"]] = np.array(s["moves"]).reshape(-1, 3)
m = ext_move_all(w, EXTRA[f"brow:{name}"])
moving = np.linalg.norm(m, axis=1) > 1e-9

if LFADE > 0:
    x = np.clip(D_MARGIN / LFADE, 0, 1)
    m = m * (x * x * (3 - 2 * x))[:, None]

if FAIR > 0:
    free = moving & ~MARGIN & ~LINING & ~HIDDEN
    pos = -np.ones(N, int); pos[free] = np.arange(free.sum())
    fw = 1 / np.maximum(np.linalg.norm(ref[e[:, 0]] - ref[e[:, 1]], axis=1), 0.2) ** 2
    both = (pos[e[:, 0]] >= 0) & (pos[e[:, 1]] >= 0)
    a, b, wt = pos[e[both, 0]], pos[e[both, 1]], fw[both]
    n = int(free.sum())
    Wm = coo_matrix((np.r_[wt, wt], (np.r_[a, b], np.r_[b, a])), shape=(n, n)).tocsr()
    # the degree counts every edge, also those to held vertices, which hold their neighbours toward zero
    deg = np.bincount(np.r_[pos[e[:, 0]][pos[e[:, 0]] >= 0], pos[e[:, 1]][pos[e[:, 1]] >= 0]],
                      weights=np.r_[fw[pos[e[:, 0]] >= 0], fw[pos[e[:, 1]] >= 0]], minlength=n)
    A = (diags(np.ones(n)) + 0.5 * FAIR ** 2 * (diags(deg) - Wm)).tocsc()
    out = np.zeros_like(m)
    out[free] = spsolve(A, m[free])
    m = out

pk = float(np.linalg.norm(m, axis=1).max())
m = m / pk


def normals(V):
    nn = np.cross(V[FT[:, 1]] - V[FT[:, 0]], V[FT[:, 2]] - V[FT[:, 0]])
    return nn / (np.linalg.norm(nn, axis=1, keepdims=True) + 1e-15)


_edges = {}
for t, tri in enumerate(FT):
    for i, j in ((0, 1), (1, 2), (2, 0)):
        _edges.setdefault(tuple(sorted((tri[i], tri[j]))), []).append(t)
PAIRS = np.array([v for v in _edges.values() if len(v) == 2])
n_ref = normals(ref)
a_ref = np.degrees(np.arccos(np.clip((n_ref[PAIRS[:, 0]] * n_ref[PAIRS[:, 1]]).sum(1), -1, 1)))
_ar = 0.5 * np.linalg.norm(np.cross(ref[FT[:, 1]] - ref[FT[:, 0]], ref[FT[:, 2]] - ref[FT[:, 0]]), axis=1)
big_t = _ar >= 0.05
big_p = big_t[PAIRS].all(1)


def ends(v):
    nn = normals(ref + v * m)
    rise = np.degrees(np.arccos(np.clip((nn[PAIRS[:, 0]] * nn[PAIRS[:, 1]]).sum(1), -1, 1))) - a_ref
    rise[~big_p] = 0
    return round(float(rise.max()), 1), int((((nn * n_ref).sum(1) < 0) & big_t).sum())


lo, hi = s["low"] * pk, s["high"] * pk
print(f"{name}: faired {FAIR} mm, lid fade {LFADE} mm; the old shape's peak is {pk:.2f} of the new one's; "
      f"the old range is {lo:.2f} to {hi:.2f} in the new unit; ends (crease, turned) {ends(lo)}, {ends(hi)}")

wm = m @ FR / FSC
s = {**s, "vertices": [], "moves": []}
mv = wm[group]
v = np.nonzero(np.abs(mv).max(1) > 1e-9)[0]
s["vertices"] = v.tolist(); s["moves"] = [round(float(x), 9) for x in mv[v].ravel()]
s["low"], s["high"] = round(lo, 3), round(hi, 3)
ex = wm[N0:] - 0.5 * (wm[PARM[:, 0]] + wm[PARM[:, 1]])
j = np.nonzero(np.abs(ex).max(1) > 1e-9)[0]

sl = json.load(open(os.path.join(TOPDIR, f"sliders_{src}.json")))
sl["sliders"][k] = s
json.dump(sl, open(os.path.join(TOPDIR, f"sliders_{dst}.json"), "w"))
sp = json.load(open(os.path.join(TOPDIR, f"split_{src}.json")))
sp["extra"][k] = {"j": j.tolist(), "d": [round(float(x), 9) for x in ex[j].ravel()]}
json.dump(sp, open(os.path.join(TOPDIR, f"split_{dst}.json"), "w"))
shutil.copy(os.path.join(TOPDIR, f"page_{src}.json"), os.path.join(TOPDIR, f"page_{dst}.json"))
print(f"wrote the brow set {dst}")

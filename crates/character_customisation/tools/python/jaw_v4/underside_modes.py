"""The underside's sliders as rotated modes (link 9, after David's look at `?jaw=v4y`: the underside's named handles overlapped and were hard to use).
The leftover of a set without the underside's handles is taken under the chin and under the jaw, faded to zero over FADE mm (15) into the parts
around them. Its first k principal modes over the heads are rotated by varimax, so that each one moves one compact patch, and they stay orthogonal,
so no two of them overlap. Each field is scaled to move its peak by 1 mm per unit. The new vertices of the chin's split stay at their parents'
midpoint, as `SPLIT_EXTRAS=0` does.

`underside_modes.py <coverage_targets.json> <targets design.npz> <set.npz> <k> <out.npz> [names.json]`, with JAW_SPLIT as for the set. Without
names it prints what each mode does, so that it can be named; names.json is a list of [name, hint] in the modes' printed order."""
import sys, json, os
import numpy as np
from scipy.spatial import cKDTree
from jaw_design_frame import N0, PARENTS

lab = np.array(json.load(open(sys.argv[1]))["label"])
d = np.load(sys.argv[2]); z = np.load(sys.argv[3]); k = int(sys.argv[4]); OUT = sys.argv[5]
NAMES = json.load(open(sys.argv[6])) if len(sys.argv) > 6 else None
ref = d["ref"]; H = len(d["Ts"])
R = d["Ts"] - np.tensordot(z["values"], z["M"], 1)
# CORE=<part numbers joined by ","> (default 4,5) are the parts the modes cover in full
core = np.isin(lab, [int(a) for a in os.environ.get("CORE", "4,5").split(",")])
fade = float(os.environ.get("FADE", 15))
dist = cKDTree(ref[core]).query(ref)[0]
w = np.clip(1 - dist / fade, 0, 1); w = w * w * (3 - 2 * w) * (lab >= 1)
# AWAY=<mm> keeps the modes that far from every other part, faded in over the next 10 mm: the neck's sliders built after v4ze's smoothing stay off the
# seam, where the smoothing removed the bumps
if os.environ.get("AWAY"):
    _a = float(os.environ["AWAY"]); _d = cKDTree(ref[~core & (lab >= 1)]).query(ref)[0]
    _f = np.clip((_d - _a) / 10, 0, 1); w = w * _f * _f * (3 - 2 * _f)
# VISIBLE_ONLY=1 leaves out the hidden vertices, which no fit controls: their targets are noise, and smoothing carried it onto the skin beside the
# hidden patch under the jaw, a 6 to 7.6 mm bump at Throat corner height's far ends
from jaw_design_frame import HIDDEN, TRIS as _T
if os.environ.get("VISIBLE_ONLY"): w = w * ~HIDDEN
X = (R * w[None, :, None]).reshape(H, -1)
# the short neck stubs (common.STUBS) have no neck to fit, so their rows are left out when the neck is among the parts
if 6 in [int(a) for a in os.environ.get("CORE", "4,5").split(",")]:
    from common import STUBS
    X = X[[h not in STUBS for h in d["heads"]]]
X = X - X.mean(0)
u, s, vt = np.linalg.svd(X, full_matrices=False)
L = vt[:k].T * s[:k]           # loadings, (3N, k)


def varimax(L, iters=200, tol=1e-8):
    p, m = L.shape; Rm = np.eye(m); last = 0
    for _ in range(iters):
        A = L @ Rm
        U, S, Vt = np.linalg.svd(L.T @ (A ** 3 - A @ np.diag((A ** 2).sum(0)) / p))
        Rm = U @ Vt
        if S.sum() < last * (1 + tol): break
        last = S.sum()
    return Rm


def vertex_varimax(L, iters=500, tol=1e-9):
    """Varimax on each vertex's movement as a whole (its three axes together), which gathers each mode into one patch rather than spreading it over
    spots that move one axis each."""
    p, m = L.shape; Rm = np.eye(m); last = 0
    for _ in range(iters):
        A = L @ Rm; E = (A.reshape(-1, 3, m) ** 2).sum(1)
        # POWER=<q> (default 2) maximises the sum of each vertex's movement to the power q, so a higher q gathers each mode more tightly
        q = float(os.environ.get("POWER", 2)); G = E ** (q - 1)
        B = (A.reshape(-1, 3, m) * (G - G.mean(0))[:, None, :]).reshape(p, m)
        U, S, Vt = np.linalg.svd(L.T @ B)
        Rm = U @ Vt
        if S.sum() < last * (1 + tol): break
        last = S.sum()
    return Rm


# ROTATE=vertex uses vertex_varimax, the default the plain varimax over every coordinate
Rm = vertex_varimax(L) if os.environ.get("ROTATE") == "vertex" else varimax(L)
F = (vt[:k].T @ Rm).T.reshape(k, -1, 3)      # orthonormal fields
# SMOOTH=<rounds> smooths each field over the mesh (Taubin's method, as FIELD_SMOOTH in jaw_local.py): the modes of 57 fits are jagged from one
# vertex to the next, which folded the neck's 9 mm triangles on 11 heads
if os.environ.get("SMOOTH"):
    from scipy.sparse import coo_matrix, diags
    from jaw_design_frame import TRIS
    _t = TRIS[~HIDDEN[TRIS].any(1)] if os.environ.get("VISIBLE_ONLY") else TRIS
    e = np.r_[_t[:, [0, 1]], _t[:, [1, 2]], _t[:, [2, 0]]]; e = np.r_[e, e[:, ::-1]]; Nv = F.shape[1]
    Am = coo_matrix((np.ones(len(e)), (e[:, 0], e[:, 1])), shape=(Nv, Nv)).tocsr(); Am.data[:] = 1
    Wm = diags(1 / np.maximum(Am.sum(1).A1, 1)) @ Am
    for j in range(k):
        for _ in range(int(os.environ["SMOOTH"])):
            sm = F[j] + 0.5 * (Wm @ F[j] - F[j]); F[j] = sm - 0.53 * (Wm @ sm - sm)
        F[j] *= (w > 0)[:, None]
F[:, N0:] = F[:, PARENTS].mean(2)
peak = np.linalg.norm(F, axis=2).max(1)
F = F / peak[:, None, None]
# the sign that makes a mode move its peak up, forward or outward, whichever its movement is mostly along
groups, hints, names = [], [], []
for j in range(k):
    n = np.linalg.norm(F[j], axis=1); at = ref[n.argmax()]
    mean = (F[j] * n[:, None] ** 2).sum(0) / (n ** 2).sum()
    mean[0] = (F[j, :, 0] * np.sign(ref[:, 0]) * n ** 2).sum() / (n ** 2).sum()
    ax = int(np.abs(mean).argmax())
    if mean[ax] < 0: F[j] = -F[j]
    big = n > 0.5
    share = {p: float((n[lab == p] ** 2).sum() / (n ** 2).sum()) for p in range(1, 7)}
    print(f"mode {j + 1}: peak at {np.abs(at).round(0).tolist()} (|x|, y, z), mostly along {'x (outward)' if ax == 0 else 'yz'[ax - 1]}, "
          f"over half its peak on {big.sum()} vertices spanning y {ref[big, 1].min():.0f} to {ref[big, 1].max():.0f}, z {ref[big, 2].min():.0f} to {ref[big, 2].max():.0f}, "
          f"|x| up to {np.abs(ref[big, 0]).max():.0f}; parts " + ", ".join(f"{p}:{100 * v:.0f}%" for p, v in share.items() if v > 0.05))
    names.append(NAMES[j][0] if NAMES else f"Underside {j + 1}"); hints.append(NAMES[j][1] if NAMES else ""); groups.append("jaw")
# how compact each mode is: the share of its movement within 25 mm of its peak or of the peak's mirror
compact = []
for j in range(k):
    n2 = (F[j] ** 2).sum(1); pk = ref[n2.argmax()]
    near = np.minimum(np.linalg.norm(ref - pk, axis=1), np.linalg.norm(ref - pk * [-1, 1, 1], axis=1)) < 25
    compact.append(n2[near].sum() / n2.sum())
print("share of each mode's movement within 25 mm of its peak:", " ".join(f"{100 * c:.0f}%" for c in compact))
cos = np.array([[F[a].ravel() @ F[b].ravel() / np.linalg.norm(F[a]) / np.linalg.norm(F[b]) for b in range(k)] for a in range(k)])
print("largest overlap between two modes:", round(float(np.abs(cos - np.eye(k)).max()), 3))
np.savez(OUT, M=F, names=np.array(names), hints=np.array(hints), groups=np.array(groups))

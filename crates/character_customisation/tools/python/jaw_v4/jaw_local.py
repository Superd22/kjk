"""Named local chin sliders (link 9 of the jaw, version 4 section 9.4 steps 2 and 4). Each slider is a handle: one point of the chin (or a mirrored pair)
moved along one axis, named for the one descriptor of the chin's slider map that it sets. A head's value for a handle is the handle's own movement on
that head's target. The field of a slider is fitted, at each vertex inside the handle's support, by ridge regression on the values of the handles whose
supports cover that vertex, with a penalty that grows toward the edge of each support, and is then faded to zero at the edge. The sliders of the old
18 whose movement lies mostly outside the chin are kept for the rest of the jaw, and every head's values are solved together.

`jaw_local.py <scratch> <design.npz of jaw_design.py (its Ts, rest, live and heads are used)> <out.npz> <old design.npz whose sliders are kept>`
With JAW_SPLIT set, the design's mesh is the one with the chin's new vertices."""
import json, os, sys
import numpy as np
from scipy.spatial import cKDTree
from jaw_design_frame import N0, N, TRIS, HIDDEN, PARENTS

S, DESIGN, OUT, OLD = sys.argv[1:5]
z = np.load(DESIGN); Ts, rest, ref, heads, evalv, free = z["Ts"], z["rest"], z["ref"], list(z["heads"]), z["evalv"], z["free"]
H = len(heads)
o = np.load(OLD); assert list(o["heads"]) == heads
J = json.load(open(f"{S}/ours_s/lm.json"))
mean = lambda k: np.mean([np.array(J[h][k])[:3] - [J[h]["mirror_x"], 0, 0] for h in J if J[h].get(k) is not None], 0)
F, B, C = mean("chin_front"), mean("chin_bottom"), mean("chin_corner")
tree = cKDTree(ref)
near = lambda p: int(tree.query(p)[1])
unit = lambda v: np.array(v, float) / np.linalg.norm(v)

# name, [points] (a mirrored pair gets one value), direction of "more" at the first point (x flips for the mirrored one), support radius in mm
HANDLES = [
    ("Chin height", [B], unit([0, -1, 0]), 22.0),
    ("Chin depth", [B], unit([0, 0, -1]), 16.0),
    ("Chin corner angle", [C], unit([0, -1, 1]), 10.0),
    ("Chin projection", [F], unit([0, 0, 1]), 14.0),
    ("Chin pointedness from below", [np.array([9, -104, 27.0]), np.array([-9, -104, 27.0])], unit([0, 0, -1]), 12.0),
    ("Chin side corner sharpness", [np.array([17, -106, 20.0]), np.array([-17, -106, 20.0])], unit([1, 0, 1]), 11.0),
    ("Chin width", [np.array([25, -108, 8.0]), np.array([-25, -108, 8.0])], unit([1, 0, 0]), 14.0),
    # named from the leftover of the first seven (2026-11-24): the underside of the chin and its sides moved mostly along z
    ("Chin sides forward", [np.array([22, -100, 15.0]), np.array([-22, -100, 15.0])], unit([0, 0, 1]), 15.0),
    ("Chin underside forward", [np.array([14, -112, 0.0]), np.array([-14, -112, 0.0])], unit([0, 0, 1]), 14.0),
    ("Chin underside height", [np.array([0, -118, -15.0])], unit([0, 1, 0]), 16.0),
]
# RSCALE=<factor> widens the support of the ten handles above, and EXTRA_HANDLES=<json file of [name, [points], [direction], radius]> adds named handles (the chin loop's round 2).
# RSCALE_EXTRA=<factor> widens the extra handles' supports. An extra handle may carry a fifth item, [points] on each side of an edge: its value is then the movement of its points along the direction less the mean movement
# of those, which reads how sharp the edge is rather than where it is. The direction points out of a convex edge and into a concave one.
if os.environ.get("RSCALE"): HANDLES = [(n, p, d, r * float(os.environ["RSCALE"])) for n, p, d, r in HANDLES]
MINUS = [[] for _ in HANDLES]
if os.environ.get("EXTRA_HANDLES"):
    for e in json.load(open(os.environ["EXTRA_HANDLES"])):
        HANDLES.append((e[0], [np.array(q, float) for q in e[1]], np.array(e[2], float) / np.linalg.norm(e[2]), float(e[3]) * float(os.environ.get("RSCALE_EXTRA", 1))))
        MINUS.append([np.array(q, float) for q in e[4]] if len(e) > 4 else [])
K = len(HANDLES)
hv, hd, hm = [], [], []     # handle vertices per slider, their directions, the vertices on each side of an edge with their directions
for (name, pts, d, R), mp in zip(HANDLES, MINUS):
    vs = [near(p) for p in pts]
    ds = [d * np.array([1 if (len(pts) == 1 or i == 0) else -1, 1, 1]) for i in range(len(pts))]
    # the side points of a mirrored pair: the first half belong to the first point, the second half to the mirrored one
    hm.append([(near(q), d * np.array([1 if (len(pts) == 1 or i < len(mp) // 2) else -1, 1, 1])) for i, q in enumerate(mp)])
    hv.append(vs); hd.append(ds)
# a head's value: the mean over the handle's points of the target's movement along the direction, less that of its side points
V = np.array([[np.mean([Ts[h, v] @ d for v, d in zip(hv[k], hd[k])]) - (np.mean([Ts[h, v] @ d for v, d in hm[k]]) if hm[k] else 0) for k in range(K)] for h in range(H)])
print("handle values over the heads (mm, mean and spread):", ", ".join(f"{HANDLES[k][0]} {V[:, k].mean():+.1f}/{V[:, k].std():.1f}" for k in range(K)))
# supports: distance from the nearest handle point
dist = np.stack([np.min([np.linalg.norm(ref - ref[v], axis=1) for v in hv[k]], 0) for k in range(K)])    # K x N
M = np.zeros((K, N, 3))
zone = np.zeros(N, bool)
for v in range(N):
    cov = [k for k in range(K) if dist[k, v] < HANDLES[k][3]]
    if not cov or HIDDEN[v]: continue
    zone[v] = True
    X = V[:, cov]; Y = Ts[:, v, :]
    lam0 = float(os.environ.get('RIDGE', 0.02)) * np.trace(X.T @ X) / len(cov)
    pen = np.diag([lam0 * (1 + 4 * (dist[k, v] / HANDLES[k][3]) ** 2) for k in cov])
    m = np.linalg.solve(X.T @ X + pen, X.T @ Y)
    for j, k in enumerate(cov):
        r = dist[k, v] / HANDLES[k][3]
        M[k, v] = m[j] * (1 - r * r) ** 2
# FIELD_SMOOTH=<rounds>: each field is smoothed over the mesh (Taubin's method), inside its own support and faded to zero at its edge, so that neighbouring
# vertices do not take unrelated values from fits on 57 heads
if os.environ.get("FIELD_SMOOTH"):
    from scipy.sparse import coo_matrix, diags
    e = np.r_[TRIS[:, [0, 1]], TRIS[:, [1, 2]], TRIS[:, [2, 0]]]; e = np.r_[e, e[:, ::-1]]
    Am = coo_matrix((np.ones(len(e)), (e[:, 0], e[:, 1])), shape=(N, N)).tocsr(); Am.data[:] = 1
    Wm = diags(1 / np.maximum(Am.sum(1).A1, 1)) @ Am
    for k in range(K):
        sup = (dist[k] < HANDLES[k][3])[:, None]
        for _ in range(int(os.environ["FIELD_SMOOTH"])):
            sm = M[k] + 0.5 * (Wm @ M[k] - M[k]); sm = sm - 0.53 * (Wm @ sm - sm)
            M[k] = np.where(sup, sm, 0)
# mirror: average each vertex's field with its mirror's
FLIP = np.array([-1.0, 1, 1]); mt = cKDTree(ref); mir = mt.query(ref * FLIP)[1]
M = 0.5 * (M + M[:, mir] * FLIP)
# the old sliders that are kept: all but the four that the chin rows replace
cx, cy, cz = ref[:, 0], ref[:, 1], ref[:, 2]
chin = (np.abs(cx) < 34) & (cy < -82) & (cz > -6)
Mo = o["M"]
share = np.array([(np.linalg.norm(Mo[k][evalv], axis=1) ** 2)[chin[evalv]].sum() / (np.linalg.norm(Mo[k][evalv], axis=1) ** 2).sum() for k in range(len(Mo))])
names_all = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "jaw_names.json")))
oh = o["handles"]; old_names = [names_all[f"{i},{a}"][0] for i, a in oh]
# the four old handles that the new chin rows replace; the others stay, including those at the jaw line's start under the chin, which belong to the jaw line
REPLACED = {"Chin projection", "Chin length", "Chin side projection", "Chin bottom projection"}
keep = [k for k in range(len(Mo)) if old_names[k] not in REPLACED]
# KEEP_OLD=<comma list of old names, or "none"> keeps only those old sliders, as the whole feature's new rows take over their jobs
if os.environ.get("KEEP_OLD") is not None:
    want = set(os.environ["KEEP_OLD"].split(",")) - {"none", ""}
    keep = [k for k in range(len(Mo)) if old_names[k] in want]
print("old sliders kept:", [(old_names[k], round(float(share[k]), 2)) for k in keep])
print("old sliders replaced by the chin rows:", [(old_names[k], round(float(share[k]), 2)) for k in range(len(Mo)) if k not in keep])
Mall = np.concatenate([M, Mo[keep]]); names = [h[0] for h in HANDLES] + [old_names[k] for k in keep]
Kt = len(Mall)

# values for every head by least squares on the jaw's evaluated vertices, guarded against turned triangles as `jaw_design.py` (weights first, pull last)
A = Mall[:, evalv].reshape(Kt, -1).T
E = Ts[:, evalv].reshape(H, -1)
vis = ~HIDDEN[TRIS].any(1)


def flipped(v, r):
    n0 = np.cross(r[TRIS[:, 1]] - r[TRIS[:, 0]], r[TRIS[:, 2]] - r[TRIS[:, 0]])
    n1 = np.cross(v[TRIS[:, 1]] - v[TRIS[:, 0]], v[TRIS[:, 2]] - v[TRIS[:, 0]])
    return ((n0 * n1).sum(1) <= 0) & vis


flip_list = lambda v, r, h: np.where(flipped(v, r) & ~flipped(r + Ts[h], r))[0]
Aall = Mall.reshape(Kt, -1).T
values, pulls = [], []
for h in range(H):
    done = False
    for pull in (0, 0.3, 1, 3, 10, 30):
        wts = {}
        for attempt in range(8):
            rows, tgt = [A], [E[h]]
            for i, w in wts.items():
                rows.append(np.sqrt(w) * Aall[3 * i:3 * i + 3]); tgt.append(np.sqrt(w) * Ts[h][i])
            Aw, Ew = np.vstack(rows), np.concatenate(tgt)
            v = np.linalg.solve(Aw.T @ Aw + (pull + 1e-9) * np.eye(Kt), Aw.T @ Ew)
            bad = flip_list(rest[h] + np.tensordot(v, Mall, 1), rest[h], h)
            if len(bad) == 0: done = True; break
            for t in bad:
                for i in TRIS[t]: wts[i] = wts.get(i, 0) + 200
        if done: break
    values.append(v); pulls.append(pull)
values = np.array(values)
print("heads that needed a pull:", {heads[h]: p for h, p in enumerate(pulls) if p})
miss = np.linalg.norm(Ts[:, evalv], axis=2).mean(1)
left = np.array([np.linalg.norm((E[h] - A @ values[h]).reshape(-1, 3), axis=1).mean() for h in range(H)])
print(f"mean missing move per head {np.median(miss):.2f} mm; left after the sliders {np.median(left):.2f} mm (median)")
# locality and overlap of the new sliders
zones = {"chin": chin, "under the chin": (np.abs(cx) < 34) & (cy < -100) & (cz <= -6) & (cz > -50), "jaw side": (np.abs(cx) >= 30) & (cz > -40) & ~chin, "back of the jaw": (np.abs(cx) >= 30) & (cz <= -40)}
print(f"\n{'slider':30s} peak mm  " + "  ".join(f"{k:>14s}" for k in zones))
for k in range(Kt):
    e = np.linalg.norm(Mall[k][evalv], axis=1) ** 2; tot = e.sum() + 1e-12
    print(f"{names[k]:30s} {np.linalg.norm(Mall[k][evalv], axis=1).max():6.2f}  " + "  ".join(f"{100 * e[zones[q][evalv]].sum() / tot:13.0f}%" for q in zones))
F_ = Mall[:K][:, evalv].reshape(K, -1); F_ = F_ / np.linalg.norm(F_, axis=1, keepdims=True); Cc = F_ @ F_.T
print("\nnew sliders' overlap (cosine of their movement fields), pairs over 0.3:", [(names[i], names[j], round(float(Cc[i, j]), 2)) for i in range(K) for j in range(i) if abs(Cc[i, j]) > 0.3] or "none")
HINTS = dict(json.load(open(os.environ['EXTRA_HINTS']))) if os.environ.get('EXTRA_HINTS') else {}
HINTS.update({'Chin height': 'How tall the chin is, from the fold above it to its bottom.', 'Chin depth': 'How far back the bottom of the chin sits from its front.', 'Chin corner angle': 'How sharp the bend between the front of the chin and its underside is, seen from the side.', 'Chin projection': 'How far the front of the chin stands out from the fold above it.', 'Chin pointedness from below': 'How narrow and pointed the chin is seen from below, a V against a U.', 'Chin side corner sharpness': 'How sharply the front of the chin turns into its sides.', 'Chin width': 'How wide the chin is at the start of the jaw line.', 'Chin sides forward': 'How far forward the sides of the chin sit.', 'Chin underside forward': 'How far forward the underside of the chin sits, between its middle and the jaw line.', 'Chin underside height': 'How high the underside of the chin sits behind the chin.'})
# EXTRA_GROUPS=<json file of {name: group}> puts a new slider in another group of viewer 2's panel than the chin
GROUPS = json.load(open(os.environ["EXTRA_GROUPS"])) if os.environ.get("EXTRA_GROUPS") else {}
signs = np.ones(Kt); groups = [GROUPS.get(n, "chin") for n in names[:K]] + [names_all[f"{i},{a}"][2] for (i, a), k in zip(oh, range(len(Mo))) if k in keep]
hints = [HINTS.get(n, "") for n in names[:K]] + [names_all[f"{i},{a}"][3] for (i, a), k in zip(oh, range(len(Mo))) if k in keep]
signs[K:] = [names_all[f"{i},{a}"][1] for (i, a), k in zip(oh, range(len(Mo))) if k in keep]
np.savez(OUT, M=Mall, values=values, names=np.array(names), signs=signs, groups=np.array(groups), hints=np.array(hints), evalv=evalv, free=free, ref=ref, rest=rest, live=z["live"], fit=z["fit"], Ts=Ts, heads=np.array(heads), handle_values=V)

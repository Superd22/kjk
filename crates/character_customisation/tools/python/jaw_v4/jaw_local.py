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
# CENTRE=1 moves the targets' mean over the heads into a base movement that every head has, saved as the first slider "Jaw base" at 1 on every head,
# so the sliders only carry what differs between heads
Ts_all = Ts
BASE = Ts.mean(0) if os.environ.get("CENTRE") else np.zeros_like(Ts[0])
Ts = Ts - BASE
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
# CHIN_LINE=<half-width mm> makes Chin height and Chin depth pull the chin's bottom as a line, its middle and two points that far out on each side, which
# move together; one point pulled far made the chin's bottom a cone (David: "chin height max + chin depth causes a peak wayy too peaky")
if os.environ.get("CHIN_LINE"):
    _w = float(os.environ["CHIN_LINE"])
    _line = [B, B + np.array([_w, 1.5, -2.0]), B + np.array([-_w, 1.5, -2.0])]
    HANDLES = [(n, _line if n in ("Chin height", "Chin depth") else p, d, r) for n, p, d, r in HANDLES]
    # CHIN_DEPTH_CORNER=1 also moves the chin's corner with Chin depth, so the corner follows the bottom and the profile stays round instead of a beak
    if os.environ.get("CHIN_DEPTH_CORNER"): HANDLES = [(n, p + [C] if n == "Chin depth" else p, d, r) for n, p, d, r in HANDLES]
# RSCALE=<factor> widens the support of the ten handles above, and EXTRA_HANDLES=<json file of [name, [points], [direction], radius]> adds named handles (the chin loop's round 2).
# RSCALE_EXTRA=<factor> widens the extra handles' supports. An extra handle may carry a fifth item, [points] on each side of an edge: its value is then the movement of its points along the direction less the mean movement
# of those, which reads how sharp the edge is rather than where it is. The direction points out of a convex edge and into a concave one.
if os.environ.get("RSCALE"): HANDLES = [(n, p, d, r * float(os.environ["RSCALE"])) for n, p, d, r in HANDLES]
MINUS = [[] for _ in HANDLES]
# RADIUS=<json of {name: radius}> sets those handles' support radius (mm) after every scaling, such as a wider Chin depth whose block-like movement
# folded the chin's bottom corners at its far ends
if os.environ.get("RADIUS"):
    _rad = json.load(open(os.environ["RADIUS"]))
    HANDLES = [(n, p, d, float(_rad.get(n, r))) for n, p, d, r in HANDLES]
if os.environ.get("EXTRA_HANDLES"):
    for e in json.load(open(os.environ["EXTRA_HANDLES"])):
        HANDLES.append((e[0], [np.array(q, float) for q in e[1]], np.array(e[2], float) / np.linalg.norm(e[2]), float(e[3]) * float(os.environ.get("RSCALE_EXTRA", 1))))
        MINUS.append([np.array(q, float) for q in e[4]] if len(e) > 4 else [])
# DROP_HANDLES=<names joined by "|"> leaves those handles out (the underside's, which `underside_modes.py` replaces)
if os.environ.get("DROP_HANDLES"):
    _drop = set(os.environ["DROP_HANDLES"].split("|"))
    MINUS = [m for h, m in zip(HANDLES, MINUS) if h[0] not in _drop]; HANDLES = [h for h in HANDLES if h[0] not in _drop]
if os.environ.get("RADIUS"): HANDLES = [(n, p, d, float(_rad.get(n, r))) for n, p, d, r in HANDLES]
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
# rr[k, v] is where a vertex lies in handle k's support: 0 at its heart, 1 and more outside it. The field is faded by (1 - rr^2)^2.
rr = dist / np.array([h[3] for h in HANDLES])[:, None]
# SUPPORT_PARTS=<coverage_targets.json> also limits each handle to its own part and the parts that touch it (the chin with jaw to cheek and under the
# chin, never with the neck or the back of the jaw), and to the fit's free vertices, faded over FADE mm (10) inside that region's edge
TOUCH = {1: {2, 4}, 2: {1, 3, 5}, 3: {2, 5, 6}, 4: {1, 5, 6}, 5: {2, 3, 4, 6}, 6: {3, 4, 5}}
# CHIN_TOUCHES_UNDER_JAW=1 lets the chin's handles reach under the jaw, which touches the chin's bottom corners at the jaw line's start: the 10 mm fade at
# that border ran through the corners and made Chin height with Chin depth a 5.5 mm peak there (David, 2026-11-24)
if os.environ.get("CHIN_TOUCHES_UNDER_JAW"): TOUCH[1] = {2, 4, 5}; TOUCH[5] = TOUCH[5] | {1}
if os.environ.get("SUPPORT_PARTS"):
    lab = np.array(json.load(open(os.environ["SUPPORT_PARTS"]))["label"])
    # a vertex with no part takes the part of its nearest labelled vertex
    lt = cKDTree(ref[lab >= 1]); lab = np.where(lab >= 1, lab, lab[lab >= 1][lt.query(ref)[1]])
    fw = float(os.environ.get("FADE", 10))
    for k in range(K):
        own = int(np.bincount(lab[hv[k]]).argmax()); region = np.isin(lab, list({own} | TOUCH[own])) & free
        inside = np.minimum(cKDTree(ref[~region]).query(ref)[0] / fw, 1) * region
        w = (1 - np.minimum(rr[k], 1) ** 2) ** 2 * (3 * inside ** 2 - 2 * inside ** 3)
        rr[k] = np.where(w > 1e-6, np.sqrt(np.clip(1 - np.sqrt(w), 0, 1)), 1.0)
M = np.zeros((K, N, 3))
zone = np.zeros(N, bool)
for v in range(N):
    cov = [k for k in range(K) if rr[k, v] < 1]
    if not cov or HIDDEN[v]: continue
    zone[v] = True
    X = V[:, cov]; Y = Ts[:, v, :]
    lam0 = float(os.environ.get('RIDGE', 0.02)) * np.trace(X.T @ X) / len(cov)
    pen = np.diag([lam0 * (1 + 4 * rr[k, v] ** 2) for k in cov])
    m = np.linalg.solve(X.T @ X + pen, X.T @ Y)
    for j, k in enumerate(cov):
        M[k, v] = m[j] * (1 - rr[k, v] ** 2) ** 2
# FIELD_SMOOTH=<rounds>: each field is smoothed over the mesh (Taubin's method), inside its own support and faded to zero at its edge, so that neighbouring
# vertices do not take unrelated values from fits on 57 heads
if os.environ.get("FIELD_SMOOTH"):
    from scipy.sparse import coo_matrix, diags
    e = np.r_[TRIS[:, [0, 1]], TRIS[:, [1, 2]], TRIS[:, [2, 0]]]; e = np.r_[e, e[:, ::-1]]
    Am = coo_matrix((np.ones(len(e)), (e[:, 0], e[:, 1])), shape=(N, N)).tocsr(); Am.data[:] = 1
    Wm = diags(1 / np.maximum(Am.sum(1).A1, 1)) @ Am
    for k in range(K):
        sup = (rr[k] < 1)[:, None]
        for _ in range(int(os.environ["FIELD_SMOOTH"])):
            sm = M[k] + 0.5 * (Wm @ M[k] - M[k]); sm = sm - 0.53 * (Wm @ sm - sm)
            M[k] = np.where(sup, sm, 0)
# SPLIT_EXTRAS=0 keeps every new vertex of the chin's split at its parents' midpoint in every field. Their own movement folded the split's 4 mm triangles under
# the chin by 40 to 60 degrees on pmha02, sith_app, comm_a_m and pmha04 when many wide fields add up (2026-11-24)
if os.environ.get("SPLIT_EXTRAS") == "0" and PARENTS is not None:
    M[:, N0:] = M[:, PARENTS].mean(2)
# SPLIT_EXTRAS=smooth:<rounds> keeps the new vertices' own movement (beyond their parents' midpoint) but moves it that many rounds toward the mean of
# their neighbours', the old vertices holding none, so the chin's bottom can bend over the split's 4 mm triangles instead of creasing on the old 9 mm ones
elif os.environ.get("SPLIT_EXTRAS", "").startswith("smooth:") and PARENTS is not None:
    from scipy.sparse import coo_matrix, diags
    _e = np.r_[TRIS[:, [0, 1]], TRIS[:, [1, 2]], TRIS[:, [2, 0]]]; _e = np.r_[_e, _e[:, ::-1]]
    _A = coo_matrix((np.ones(len(_e)), (_e[:, 0], _e[:, 1])), shape=(N, N)).tocsr(); _A.data[:] = 1
    _W = diags(1 / np.maximum(_A.sum(1).A1, 1)) @ _A
    for k in range(K):
        x = np.zeros((N, 3)); x[N0:] = M[k, N0:] - M[k, PARENTS].mean(1)
        for _ in range(int(os.environ["SPLIT_EXTRAS"].split(":")[1])):
            y = _W @ x; x[N0:] = y[N0:]
        M[k, N0:] = M[k, PARENTS].mean(1) + x[N0:]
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
# EXTRA_FIELDS=<npz of underside_modes.py> adds ready-made fields (M, names, groups, hints) after the handles, solved with them
EF = np.load(os.environ["EXTRA_FIELDS"]) if os.environ.get("EXTRA_FIELDS") else None
if EF is not None:
    Mall = np.concatenate([M, EF["M"], Mo[keep]]); names = [h[0] for h in HANDLES] + list(EF["names"]) + [old_names[k] for k in keep]
    K += len(EF["M"]); HINTS_EF = dict(zip(EF["names"], EF["hints"])); GROUPS_EF = dict(zip(EF["names"], EF["groups"]))
Kt = len(Mall)
# FIELD_FIX=<ratio>:<rounds> smooths each finished field only where it is sharp: a vertex whose movement stands out of its visible neighbours' mean by more
# than <ratio> of the field's peak, and the vertices around it, are moved toward that mean, round after round. A field is linear, so a small V or bump
# in it at 1 unit became a large one at a slider's far end (David's look at v4zc: Underside sides forward at its top, Underside sides height at its
# bottom). The heads' values are solved afterwards, so the fit is solved again around the smoothed fields.
if os.environ.get("FIELD_FIX"):
    from scipy.sparse import coo_matrix, diags
    _r, _n = os.environ["FIELD_FIX"].split(":"); _r = float(_r); _n = int(_n)
    _vt = TRIS[~HIDDEN[TRIS].any(1)]
    _e = np.r_[_vt[:, [0, 1]], _vt[:, [1, 2]], _vt[:, [2, 0]]]; _e = np.r_[_e, _e[:, ::-1]]
    _A = coo_matrix((np.ones(len(_e)), (_e[:, 0], _e[:, 1])), shape=(N, N)).tocsr(); _A.data[:] = 1
    _deg = _A.sum(1).A1; _W = diags(1 / np.maximum(_deg, 1)) @ _A; _on = _deg > 0
    # FIELD_FIX_BAND=<mm> keeps the skipped parts' vertices within that distance of the other parts in the smoothing (the seam, where the bumps sit)
    if os.environ.get("FIELD_FIX_SKIP") and os.environ.get("SUPPORT_PARTS"):
        _sk = np.isin(lab, [int(a) for a in os.environ["FIELD_FIX_SKIP"].split(",")])
        _band = float(os.environ.get("FIELD_FIX_BAND", 0))
        _skip = _sk & (cKDTree(ref[~_sk & (lab >= 1)]).query(ref)[0] > _band) if _band > 0 else _sk
    for k in range(Kt):
        pk = np.linalg.norm(Mall[k], axis=1).max()
        if pk < 1e-9 or names[k] == "Jaw base": continue
        # FIELD_FIX_ONLY=<names joined by "|"> limits the smoothing to those sliders
        if os.environ.get("FIELD_FIX_ONLY") and names[k] not in os.environ["FIELD_FIX_ONLY"].split("|"): continue
        for _ in range(_n):
            avg = _W @ Mall[k]; out = np.linalg.norm(Mall[k] - avg, axis=1) / pk
            w = np.clip(out / _r - 1, 0, 1); w = np.maximum(w, 0.5 * (_W @ w)) * _on
            # FIELD_FIX_SKIP=<part numbers joined by ","> leaves those parts' vertices as they are (the neck, whose fit the smoothing cost)
            if os.environ.get("FIELD_FIX_SKIP") and os.environ.get("SUPPORT_PARTS"):
                w = w * ~_skip
            Mall[k] = Mall[k] + 0.5 * w[:, None] * (avg - Mall[k])
        if PARENTS is not None and os.environ.get("SPLIT_EXTRAS") == "0": Mall[k, N0:] = Mall[k, PARENTS].mean(1)
# FINAL_SMOOTH=<rounds> smooths every finished field over the visible mesh (Taubin's method), after the mirroring and the split's midpoints, which put
# single-vertex spikes of a quarter to half a field's peak back in; at a slider's far end those creased the skin by 40 to 90 degrees (2026-11-24).
# Each field stays zero where it was zero.
if os.environ.get("FINAL_SMOOTH"):
    from scipy.sparse import coo_matrix, diags
    _vt = TRIS[~HIDDEN[TRIS].any(1)]
    _e = np.r_[_vt[:, [0, 1]], _vt[:, [1, 2]], _vt[:, [2, 0]]]; _e = np.r_[_e, _e[:, ::-1]]
    _A = coo_matrix((np.ones(len(_e)), (_e[:, 0], _e[:, 1])), shape=(N, N)).tocsr(); _A.data[:] = 1
    _deg = _A.sum(1).A1; _W = diags(1 / np.maximum(_deg, 1)) @ _A; _on = _deg > 0
    for k in range(Kt):
        keepz = (np.abs(Mall[k]).max(1) > 1e-9)[:, None]
        for _ in range(int(os.environ["FINAL_SMOOTH"])):
            sm = Mall[k] + 0.5 * (_W @ Mall[k] - Mall[k]); sm = sm - 0.53 * (_W @ sm - sm)
            Mall[k] = np.where(_on[:, None] & keepz, sm, Mall[k])
        if PARENTS is not None and os.environ.get("SPLIT_EXTRAS") == "0": Mall[k, N0:] = Mall[k, PARENTS].mean(1)
    Mall = 0.5 * (Mall + Mall[:, mir] * FLIP) if os.environ.get("FINAL_MIRROR") else Mall

# values for every head by least squares on the jaw's evaluated vertices, guarded against turned triangles as `jaw_design.py` (weights first, pull last)
A = Mall[:, evalv].reshape(Kt, -1).T
E = Ts[:, evalv].reshape(H, -1)
vis = ~HIDDEN[TRIS].any(1)


def flipped(v, r):
    n0 = np.cross(r[TRIS[:, 1]] - r[TRIS[:, 0]], r[TRIS[:, 2]] - r[TRIS[:, 0]])
    n1 = np.cross(v[TRIS[:, 1]] - v[TRIS[:, 0]], v[TRIS[:, 2]] - v[TRIS[:, 0]])
    return ((n0 * n1).sum(1) <= 0) & vis


# a triangle that the base movement alone turns is not the values' doing, so the guard leaves it and it is reported
flip_list = lambda v, r, h: np.where(flipped(v, r) & ~flipped(r + BASE + Ts[h], r) & ~flipped(r + BASE, r))[0]
base_turned = {heads[h]: int((flipped(rest[h] + BASE, rest[h]) & ~flipped(rest[h] + BASE + Ts[h], rest[h])).sum()) for h in range(H)} if os.environ.get("CENTRE") else {}
print("triangles the base alone turns:", {h: n for h, n in base_turned.items() if n} or "none")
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
            bad = flip_list(rest[h] + BASE + np.tensordot(v, Mall, 1), rest[h], h)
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
if EF is not None: GROUPS.update(GROUPS_EF); HINTS.update(HINTS_EF)
signs = np.ones(Kt); groups = [GROUPS.get(n, "chin") for n in names[:K]] + [names_all[f"{i},{a}"][2] for (i, a), k in zip(oh, range(len(Mo))) if k in keep]
hints = [HINTS.get(n, "") for n in names[:K]] + [names_all[f"{i},{a}"][3] for (i, a), k in zip(oh, range(len(Mo))) if k in keep]
signs[K:] = [names_all[f"{i},{a}"][1] for (i, a), k in zip(oh, range(len(Mo))) if k in keep]
if os.environ.get("CENTRE"):
    Mall = np.concatenate([BASE[None], Mall]); values = np.c_[np.ones(H), values]; names = ["Jaw base"] + names
    signs = np.r_[1, signs]; groups = ["jaw"] + groups; hints = ["The movement every head shares. It is not a slider."] + hints
np.savez(OUT, M=Mall, values=values, names=np.array(names), signs=signs, groups=np.array(groups), hints=np.array(hints), evalv=evalv, free=free, ref=ref, rest=rest, live=z["live"], fit=z["fit"], Ts=Ts_all, heads=np.array(heads), handle_values=V)

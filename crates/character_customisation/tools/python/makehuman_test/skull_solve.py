"""Solves the skull's slider sets for all 57 heads from the shared base, against KOTOR's real skin (head-notes/kjk-makehuman-slider-test-
2026-11-25.md, "The skull, the cheeks and the back of the head").

A head is <rest dir>/<head>.bin (mhbuild.mjs with every solved set at rest, so the nose, the top of the face, the jaw and the fixed bases
apply) plus the sets' movements, read from the kit's builds of one slider end at a time (<resp dir>, with jobs_resp.json beside it).

The skin solved is the skull's: the cheeks, the sides of the head and the skin below the ears, the temples, the top and the back of the
head, without the ear's flap. Its target is KOTOR's surface (skull_measure.kotor_surface), read point to plane: each vertex is pulled along
KOTOR's normal at its closest point, which is found again after each of ITER rounds. Skin that a bald reference filled counts FILL_W
(0.2 by default) because the fill is 3 to 6 mm off a real skull, and it is never pulled outward past the fill. A vertex further than MATCH_MM
(12 mm) from KOTOR's surface, or whose normal is more than 60 degrees from KOTOR's there, is not read.

The held skin is the nose, the top of the face (the brows, the skin round the eyes, and the forehead within 45 mm of the middle), the
mouth, the chin, the jaw's six parts and the neck. Its movement counts HOLD_W times as much as the gap (10 by default), with no line-up,
because the builds share KOTOR's frame. BEND keeps each head's summed movement smooth, as jaw_solve.py does.

Sets: mh_head (MakeHuman's head shape, 17), mh_cheeks (8, each left and right pair solved as one value), skull and cheeks (the old tabs),
skull_add (a set made by skull_add.py). MakeHuman's are in -RANGE..RANGE, ours in their own ranges, FREE=1 lifts the limits of skull_add.
HEADS=a,b solves only those heads, and SAVE_P=<dir> keeps each solved head's skin (the linear sum, before the page's build) as <head>.npy.

Usage: python -I skull_solve.py <sets> <rest dir> <resp dir> <out.json>"""
import json, os, sys
import numpy as np
from scipy.optimize import lsq_linear
from scipy.spatial import cKDTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skull_measure import *

sets_s, rest_dir, resp_dir, out_f = sys.argv[1:5]
sets = sets_s.split(",")
RANGE = float(os.environ.get("RANGE", "1"))
RIDGE_MH = float(os.environ.get("RIDGE_MH", "0.01"))
RIDGE_OURS = float(os.environ.get("RIDGE_OURS", "0.001"))
FILL_W = float(os.environ.get("FILL_W", "0.2"))
HOLD_W = float(os.environ.get("HOLD_W", "10"))
BEND = float(os.environ.get("BEND", "0"))
ITER = int(os.environ.get("ITER", "3"))
FREE = os.environ.get("FREE") == "1"
MATCH_MM = float(os.environ.get("MATCH_MM", "12"))
names = os.environ["HEADS"].split(",") if os.environ.get("HEADS") else heads()
SAVE_P = os.environ.get("SAVE_P")


from skull_solve_masks import SOLVED, HELD, EAR
sv, hv = np.nonzero(SOLVED)[0], np.nonzero(HELD)[0]

jobs = json.load(open(need(os.path.join(resp_dir, "..", "jobs_resp.json"))))
meta = {f"{m['feature']}:{m['name']}": m for m in json.load(open(need(os.path.join(resp_dir, "meta.json"))))["meta"]}
zero = build(resp_dir, "j0000")
cols = []  # (key or keys, sign, movement (N0, 3) mm, low, high)
for j in jobs:
    if j["label"] == "zero":
        continue
    f, name, v = j["label"].split("__")
    if f not in sets:
        continue
    key = f"{f}:{name}"
    mv = build(resp_dir, j["name"]) - zero
    if f.startswith("mh"):
        cols.append([key, int(float(v)), mv, 0.0, RANGE])
    else:
        lo, hi = meta[key]["low"], meta[key]["high"]
        if FREE and f == "skull_add":
            lo, hi = -60.0, 60.0
        cols.append([key, 1, mv, lo, hi])
# MakeHuman's cheeks: a left and right pair is one value, its movement the sum of both sides'
if "mh_cheeks" in sets:
    tied = {}
    for c in cols:
        if c[0].startswith("mh_cheeks:"):
            base_key = c[0].replace(" (left)", "").replace(" (right)", "")
            k = (base_key, c[1])
            if k in tied:
                tied[k][2] = tied[k][2] + c[2]
            else:
                tied[k] = [base_key, c[1], c[2].copy(), c[3], c[4]]
    cols = [c for c in cols if not c[0].startswith("mh_cheeks:")] + list(tied.values())
if not cols:
    raise SystemExit(f"no sliders for {sets}")
keys = sorted(set(c[0] for c in cols))
A = np.stack([c[2] for c in cols], -1)  # (N0, 3, k)
lo = np.array([c[3] for c in cols]); hi = np.array([c[4] for c in cols])
ridge = np.array([RIDGE_MH if c[0].startswith("mh") else RIDGE_OURS for c in cols])
print(f"skull: {len(keys)} sliders, {len(cols)} columns, {len(sv)} solved vertices, {len(hv)} held")

T = merged_tris()
hid = u8("hidden").astype(bool)
T = T[~hid[T].any(1)]
E = np.unique(np.sort(np.r_[T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]], 1), axis=0)
nb = [[] for _ in range(N0)]
for a, b in E:
    nb[a].append(b); nb[b].append(a)
NB = [np.array(x, int) for x in nb]
ROUGH_AT = np.nonzero(SOLVED | (np.isin(np.arange(N0), np.concatenate([NB[i] for i in sv]))))[0]
Lap = np.stack([(A[i] - A[NB[i]].mean(0)) if len(NB[i]) else A[i] * 0 for i in ROUGH_AT])  # (r, 3, k)
bend_rows = np.sqrt(BEND) * Lap.reshape(-1, len(cols)) / np.sqrt(len(ROUGH_AT))
hold_rows = np.sqrt(HOLD_W) * A[hv].reshape(-1, len(cols)) / np.sqrt(len(hv))
cache = {}


def ksurf(h):
    v, t, fl = kotor_surface(h)
    S = Surface(v, t, 0.7)
    c = np.array([0.0, -20.0, -70.0])
    S.n = S.n * np.sign(np.einsum("ij,ij->i", S.n, S.p - c))[:, None]
    filled = fl[cKDTree(v).query(S.p)[1]] if fl is not None else np.zeros(len(S.p), bool)
    return S, filled


out, stats = {}, []
for h in names:
    S, sfill = ksurf(h)
    B0 = build(rest_dir, h)
    x = np.zeros(len(cols))
    for it in range(ITER):
        P = B0 + A @ x
        d, i = S.tree.query(P[sv])
        cp, n, fl = S.p[i], S.n[i], sfill[i]
        vn = np.zeros_like(P)
        fn = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
        for k in range(3):
            np.add.at(vn, T[:, k], fn)
        vn /= np.linalg.norm(vn, axis=1, keepdims=True) + 1e-12
        w = np.where(fl, FILL_W, 1.0) * (d < MATCH_MM) * (np.einsum("ij,ij->i", vn[sv], n) > 0.5)
        sw = np.sqrt(w / max(w.sum(), 1))
        # n . (B0 + A x - cp) = 0
        rows = np.einsum("ij,ijk->ik", n, A[sv]) * sw[:, None]
        rhs = -np.einsum("ij,ij->i", n, B0[sv] - cp) * sw
        Am = np.vstack([rows, bend_rows, hold_rows, np.diag(np.sqrt(ridge))])
        bm = np.r_[rhs, np.zeros(len(bend_rows) + len(hold_rows) + len(cols))]
        fixed = np.zeros(len(cols), bool)
        for _ in range(10):
            l2, h2 = lo.copy(), hi.copy(); l2[fixed] = 0; h2[fixed] = 1e-12
            x = lsq_linear(Am, bm, bounds=(l2, h2)).x
            clash = False
            for key in keys:
                ks = [k for k, c in enumerate(cols) if c[0] == key]
                if len(ks) == 2 and x[ks[0]] > 1e-6 and x[ks[1]] > 1e-6:
                    fixed[ks[int(np.argmin(x[ks]))]] = True; clash = True
            if not clash:
                break
    P = B0 + A @ x
    d0 = S.tree.query(B0[sv])[0]; d1, i1 = S.tree.query(P[sv])
    real = ~sfill[i1]
    vals = {}
    for k, c in enumerate(cols):
        if c[0].startswith("mh_cheeks:"):
            for side in (" (left)", " (right)"):
                nm = c[0].split(":", 1)[1]
                vals[f"mh_cheeks:{nm}{side}"] = vals.get(f"mh_cheeks:{nm}{side}", 0.0) + c[1] * float(x[k])
        else:
            vals[c[0]] = vals.get(c[0], 0.0) + c[1] * float(x[k])
    out[h] = vals
    if SAVE_P:
        np.save(os.path.join(SAVE_P, f"{h}.npy"), P)
    stats.append({"head": h, "gap_before": float(np.mean(d0[real & (d0 < MATCH_MM)])), "gap": float(np.mean(d1[real & (d1 < MATCH_MM)])),
                  "held_move": float(np.linalg.norm((A @ x)[hv], axis=1).mean())})
    print(f"{h}: {stats[-1]['gap_before']:.2f} -> {stats[-1]['gap']:.2f} mm, held skin moves {stats[-1]['held_move']:.2f}", flush=True)
json.dump({"values": out, "stats": stats, "sets": sets}, open(out_f, "w"), indent=1)
g = [s["gap"] for s in stats]; g0 = [s["gap_before"] for s in stats]
print(f"gap to KOTOR's real skin on the skull: {np.median(g0):.2f} mm at rest, {np.median(g):.2f} mm solved (median), worst {max(g):.2f}; "
      f"held skin moves {np.median([s['held_move'] for s in stats]):.2f} mm (median)")

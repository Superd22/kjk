"""The jaw's port to the MakeHuman method: solves one slider set's values for all 57 heads from the shared base, against the jaw's targets.

The targets are those the jaw's version 4 sets were fitted to (jaw_v4/jaw_design.py, design_h5_3.npz): each head's free fit, as the
design's rest build plus its target movement, on our merged vertices and the 241 new vertices of the jaw's finer triangles, in the head frame
of `Frame::head` (mm). The parts are those of jaw_v4/coverage_targets.py (chin, jaw to cheek, back of the jaw, under the chin, under the jaw
and neck), and only their vertices are solved and read.

A head is <rest dir>/<head>.bin (mhbuild.mjs with this set's sliders at rest, so the fixed bases and every other feature apply) plus this
set's movements, read from the kit's builds of one slider at a time (<resp dir>, jobs_resp.json beside it). A new vertex of the finer
triangles lies at its two parents' midpoint, and each jaw slider moves it further by its "extra" (jaw_lib.py; JAWSET and JAWDIR pick the
jaw set, such as one made by jaw_add.py). MakeHuman's sliders have no extra.

The head is lined up by a tilt and a shift fitted on the forehead, the brows, around the eyes and the cheeks (jaw_lib.line_up), which takes
out only where the whole head sits. It is lined up on today's build with the old start shapes (POSE, a mhbuild.mjs folder made with ?starts=own), not on the
design's rest build, because the top of the face changed after the jaw's design; on the jaw that build lies within 0.1 mm of the design's own
prediction. For the same reason each slider's movement loses the turn and shift that best explain its movement of that face skin, and the
solve prints how much the solved values change the face's shape there.

Ranges: ours (feature jaw) in their own range, MakeHuman's in -RANGE to RANGE, or 0 to RANGE when its low end is 0. MakeHuman's are pulled
toward 0 by RIDGE_MH per unit^2, ours by RIDGE_OURS per mm^2, as in solve.py. FREE=1 lifts the limits of the jaw's local sliders (group
"local"), and FREE_OURS=1 those of every jaw slider, to read what the heads ask of them.

Usage: python -I jaw_solve.py <sets: e.g. jaw,mh_chin> <rest dir> <resp dir> <out.json>
Writes the values, and per head the mean distance to the target on each part.
python -I jaw_solve.py read <build dir> reads finished builds (mhbuild.mjs with its meta.json) without a solve."""
import json, os, sys
import numpy as np
from scipy.optimize import lsq_linear
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

if sys.argv[1] == "read":
    sets_s, rest_dir = sys.argv[1:3]
else:
    sets_s, rest_dir, resp_dir, out_f = sys.argv[1:5]
sets = sets_s.split(",")
RANGE = float(os.environ.get("RANGE", "1"))
RIDGE_MH = float(os.environ.get("RIDGE_MH", "0.01"))
RIDGE_OURS = float(os.environ.get("RIDGE_OURS", "0.001"))
FREE = os.environ.get("FREE") == "1"
from jaw_lib import *
POSE = os.environ.get("POSE") or sys.exit("set POSE to a build folder with ?starts=own")
names = heads()
LOCAL_SL = {f"jaw:{s['name']}" for s in jaw_sliders if s.get("group") == "local"}


if sets_s == "read":
    # sys.argv: read <build dir>
    bdir = rest_dir
    bm = json.load(open(need(os.path.join(bdir, "meta.json"))))
    keys_m = [f"{m['feature']}:{m['name']}" for m in bm["meta"]]
    per = {p: [] for p in PARTS}; whole = []
    for h in names:
        tg = target(h)[vid]
        vals = dict(zip(keys_m, bm["values"][h]))
        vals.update({f"{m['feature']}:{m['name']}": 1.0 for m in bm["meta"] if m.get("fixed")})
        extra = sum((vals[k] * e for k, e in EXTRA.items() if k in vals), np.zeros((NS, 3)))
        B = f32(os.path.join(bdir, f"{h}.bin"))
        gap = np.linalg.norm(tg - aligned(B, extra, POSE, h), axis=1)
        whole.append(gap[JAW6].mean())
        for k, p in enumerate(PARTS): per[p].append(gap[plab == k + 1].mean())
    print(f"{bdir}: whole feature {np.median(whole):.2f} mm (worst {max(whole):.2f}); " + ", ".join(f"{p} {np.median(v):.2f}" for p, v in per.items()))
    sys.exit(0)
jobs = json.load(open(need(os.path.join(resp_dir, "..", "jobs_resp.json"))))
meta = {f"{m['feature']}:{m['name']}": m for m in json.load(open(need(os.path.join(resp_dir, "meta.json"))))["meta"]}
zero = f32(os.path.join(resp_dir, "j0000.bin"))
PC = LOCAL(zero[first])[pose]
QV = ext(zero, FIXED_EXTRA)
# BEND (mm^2 of mean squared gap per mm^2 of roughness, 0 by default) keeps each head's summed movement smooth: it penalises the movement's
# difference from the mean of its neighbours (its Laplacian) over the skin of the parts and within 20 mm of them. Each slider passes at its
# own ends, but several stacked on one head fold the skin.
BEND = float(os.environ.get("BEND", "0"))
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import dijkstra
_T = triangles()
_e = np.unique(np.sort(np.r_[_T[:, [0, 1]], _T[:, [1, 2]], _T[:, [2, 0]]], 1), axis=0)
_ref = ext_all(base(), np.zeros((NS, 3)))
_G = coo_matrix((np.linalg.norm(_ref[_e[:, 0]] - _ref[_e[:, 1]], axis=1), (_e[:, 0], _e[:, 1])), shape=(N, N)).tocsr()
_skin = np.r_[u8("skin").astype(bool)[first], np.zeros(NS, bool)]; _skin[N0:] = _skin[PARM].all(1)
ROUGH_AT = np.nonzero((dijkstra(_G + _G.T, indices=np.nonzero(lab >= 1)[0], min_only=True) <= 20) & _skin)[0]
_nb = [[] for _ in range(N)]
for _a, _b in _e:
    _nb[_a].append(_b); _nb[_b].append(_a)
NBR = [np.array(x, int) for x in _nb]
ROUGH = []
FACE = []  # each column's movement of the face skin used for lining up, once its turn and shift are taken out (mm per unit)
cols = []  # (key, sign, movement (n, 3) in head-frame mm, low, high)
for j in jobs:
    if j["label"] == "zero":
        continue
    f, name, v = j["label"].split("__")
    if f not in sets:
        continue
    key = f"{f}:{name}"
    if os.environ.get("KEEP") is not None and not f.startswith("mh") and key not in os.environ["KEEP"].split(","):
        continue
    # MH_KEEP="mh_asym:Jaw,mh_asym:Chin": of MakeHuman's sliders of those tabs, only the ones whose name starts so are kept
    # MH_DROP="mh_neck:Position (back / forward);mh_chin:Bones": those sliders are left out (names joined by semicolons)
    if key in [x for x in os.environ.get("MH_DROP", "").split(";") if x]:
        continue
    mk = [x for x in os.environ.get("MH_KEEP", "").split(",") if x]
    if mk and any(key.startswith(x.split(":")[0] + ":") for x in mk) and not any(key.startswith(x) for x in mk):
        continue
    raw = f32(os.path.join(resp_dir, j["name"] + ".bin")) - zero
    mall = ext_move_all(raw, float(v) * EXTRA.get(key, np.zeros((NS, 3))))
    mv = mall[vid]
    ROUGH.append((mall - np.array([mall[k].mean(0) if len(k) else mall[i] for i, k in enumerate(NBR)]))[ROUGH_AT])
    # a slider that moves the whole head moves the jaw for nothing, because the head is lined up on the face again: take out the tilt and
    # the shift that the line-up allows (jaw_lib.line_up: a tilt forward or back, a shift up, down, forward or back; small angles) that
    # best explain its movement of the face skin used for lining up, and keep what is left there as its change of the face's shape
    mp = (raw[first][pose] @ FR.T) * FSC
    p0 = PC - PC.mean(0)
    G = np.zeros((len(pose), 3, 3)); G[:, 1, 0] = 1; G[:, 2, 1] = 1; G[:, 1, 2], G[:, 2, 2] = -p0[:, 2], p0[:, 1]
    if os.environ.get("ALIGN") == "free":
        G = np.zeros((len(pose), 3, 6)); G[:, :, :3] = np.eye(3)
        G[:, 0, 4], G[:, 0, 5], G[:, 1, 3], G[:, 1, 5], G[:, 2, 3], G[:, 2, 4] = p0[:, 2], -p0[:, 1], -p0[:, 2], p0[:, 0], p0[:, 1], -p0[:, 0]
    r = np.linalg.lstsq(G.reshape(len(pose) * 3, -1), mp.ravel(), rcond=None)[0]
    q0 = QV - PC.mean(0)
    if len(r) == 3:
        mv = mv - np.c_[np.zeros(len(q0)), r[0] - r[2] * q0[:, 2], r[1] + r[2] * q0[:, 1]]
    else:
        mv = mv - (r[:3] + np.cross(r[3:], q0))
    face = mp - (G.reshape(len(pose) * 3, -1) @ r).reshape(-1, 3)
    if f.startswith("mh"):
        cols.append((key, int(v), mv, 0.0, RANGE)); FACE.append(face)
    else:
        lo, hi = meta[key]["low"], meta[key]["high"]
        if (FREE and key in LOCAL_SL) or (os.environ.get("FREE_OURS") == "1" and f == "jaw"):
            lo, hi = -60.0, 60.0
        cols.append((key, 1, mv, lo, hi)); FACE.append(face)
if not cols:
    raise SystemExit(f"no sliders for {sets}")
keys = sorted(set(c[0] for c in cols))
print(f"jaw: {len(keys)} sliders, {len(cols)} columns, {len(vid)} target vertices")
ridge = np.array([RIDGE_MH if c[0].startswith("mh") else RIDGE_OURS for c in cols])
lo = np.array([c[3] for c in cols]); hi = np.array([c[4] for c in cols])
A = np.stack([c[2] for c in cols], -1)  # (n, 3, k)
rows = A.reshape(-1, len(cols)) / np.sqrt(len(vid))
# BEND_AT=<jaw_faults.py out.json> and BEND_AT_W: the roughness counts BEND_AT_W times more at the vertices where solved heads folded and
# their neighbours, so each head avoids the fold there without the sliders' shapes being flattened for every head
_bw = np.ones(len(ROUGH_AT))
if os.environ.get("BEND_AT"):
    _at = set(json.load(open(need(os.environ["BEND_AT"]))))
    _at |= set(np.concatenate([NBR[u] for u in _at]).tolist())
    _bw[np.isin(ROUGH_AT, sorted(_at))] = float(os.environ.get("BEND_AT_W", "30"))
bend_rows = np.sqrt(BEND) * (np.stack(ROUGH, -1) * np.sqrt(_bw)[:, None, None]).reshape(-1, len(cols)) / np.sqrt(len(ROUGH_AT))
# FACE_W (1 by default) holds the face skin used for lining up still: its change of shape counts FACE_W times as much as the jaw's gap.
# The jaw's sliders must not reshape the forehead, the brows, the eyes or the cheeks, which other features own.
FACE_W = float(os.environ.get("FACE_W", "1"))
face_rows = np.sqrt(FACE_W) * np.stack(FACE, -1).reshape(-1, len(cols)) / np.sqrt(len(pose))
bend_rows = np.vstack([bend_rows, face_rows])
Am = np.vstack([rows, bend_rows, np.diag(np.sqrt(ridge))])

out, stats = {}, []
for h in names:
    tg = target(h)[vid]
    B0 = f32(os.path.join(rest_dir, f"{h}.bin"))
    R, t = line_up(LOCAL(B0[first])[pose], pose_ref(POSE, h))
    b = ext(B0, FIXED_EXTRA) @ R.T + t
    Ah = np.einsum("ij,njk->nik", R, A)
    Am[: len(rows)] = Ah.reshape(-1, len(cols)) / np.sqrt(len(vid))
    bm = np.r_[((tg - b) / np.sqrt(len(vid))).ravel(), np.zeros(len(bend_rows)), np.zeros(len(cols))]
    fixed = np.zeros(len(cols), bool)
    for _ in range(10):
        l2, h2 = lo.copy(), hi.copy(); l2[fixed] = 0; h2[fixed] = 1e-12
        x = lsq_linear(Am, bm, bounds=(l2, h2)).x
        clash = False
        for key in keys:
            ks = [i for i, c in enumerate(cols) if c[0] == key]
            if len(ks) == 2 and x[ks[0]] > 1e-6 and x[ks[1]] > 1e-6:
                fixed[ks[int(np.argmin(x[ks]))]] = True; clash = True
        if not clash:
            break
    vals = {}
    for i, c in enumerate(cols):
        vals[c[0]] = vals.get(c[0], 0.0) + c[1] * float(x[i])
    gap0 = np.linalg.norm(tg - b, axis=1)
    gap = np.linalg.norm(tg - b - Ah @ x, axis=1)
    at_lim = 0
    for k, v in vals.items():
        i = [n for n, c in enumerate(cols) if c[0] == k]
        if v != 0 and any(abs(x[n] - hi[n]) < 1e-3 * max(1, abs(hi[n])) or (lo[n] < 0 and abs(x[n] - lo[n]) < 1e-3 * max(1, abs(lo[n]))) for n in i):
            at_lim += 1
    out[h] = vals
    face = float(np.linalg.norm(np.tensordot(np.array(FACE), x, (0, 0)), axis=1).mean())
    stats.append({"head": h, "gap_before": float(gap0[JAW6].mean()), "gap": float(gap[JAW6].mean()), "at_limit": at_lim, "face": face,
                  "parts": {p: float(gap[plab == k + 1].mean()) for k, p in enumerate(PARTS)}})
json.dump({"values": out, "stats": stats, "sets": sets}, open(out_f, "w"), indent=1)
g = np.array([s["gap"] for s in stats]); g0 = np.array([s["gap_before"] for s in stats]); L = np.array([s["at_limit"] for s in stats])
print(f"gap to the target: {np.median(g0):.2f} mm at rest, {np.median(g):.2f} mm solved (median of heads), worst {g.max():.2f}; "
      f"values at a limit per head: median {np.median(L):.0f}, max {L.max()} of {len(keys)}")
print(f"the solved values change the face's shape (forehead, brows, around the eyes, cheeks) by {np.median([s['face'] for s in stats]):.2f} mm (median), worst {max(s['face'] for s in stats):.2f}")
print("per part (median over heads, mm): " + ", ".join(f"{p} {np.median([s['parts'][p] for s in stats]):.2f}" for p in PARTS))

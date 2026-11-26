"""The top of the face's port to the MakeHuman method: solves one slider set's values for the 56 heads with a target, from the shared base,
against the old chain's targets (top_lib.py). Made from jaw_solve.py.

A head is <rest dir>/<head>.bin (mhbuild.mjs with this set's sliders at rest and the head's eyes placed by top_eyes.py, so the fixed bases,
the eye construction and every other feature apply) plus this set's movements, read from the kit's builds of one slider at a time on one
head (<resp dir>, jobs_resp.json beside it). A new vertex of the brow's finer triangles lies at its two parents' midpoint, and each brow
slider moves it further by its "extra" (top_lib.py; TOPSET and TOPDIR pick the brow set). MakeHuman's sliders have no extra.

There is no line-up: the targets and the builds share the world frame, and the eyeballs sit at KOTOR's own centres, so the skin round
them must too. Each head is read only below its own hairline (top_lib.below_hairline).

MakeHuman's eye sliders come in a left and a right one. Both eyes are the same by default, so each pair is solved as one value, given
to both (TIE=0 solves them apart). A slider must not move the validated nose or the cheeks and the mouth below it: STILL_W (1 by
default) counts their movement there as much as the gap on the feature, and the solve prints how much the solved values move them.

Ranges: ours (feature brow) in their own range, MakeHuman's in -RANGE to RANGE, or 0 to RANGE when its low end is 0. MakeHuman's are
pulled toward 0 by RIDGE_MH per unit^2, ours by RIDGE_OURS per mm^2. FREE=1 lifts the limits of the brow's local sliders (group "local"),
and FREE_OURS=1 those of every brow slider, to read what the heads ask of them. WIDE="key=r,..." gives MakeHuman sliders their own range.

Usage: python -I top_solve.py <sets: e.g. brow,mh_brow,mh_eyes> <rest dir> <resp dir> <out.json>
python -I top_solve.py read <build dir> reads finished builds (mhbuild.mjs with its meta.json) without a solve."""
import json, os, re, sys
import numpy as np
from scipy.optimize import lsq_linear
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
from top_lib import *

ZN = {1: "forehead", 2: "brows", 3: "around the eyes", 5: "cheeks", 0: "above the zones"}
names = THEADS
LAB = LABEL[vid]


def report(stats):
    g = np.array([s["gap"] for s in stats])
    print(f"gap to the target (median of heads): whole {np.median(g):.2f} mm, worst {g.max():.2f}; "
          + ", ".join(f"{ZN[z]} {np.median([s['zones'][ZN[z]] for s in stats]):.2f}" for z in ZN))


def zone_gaps(gap, m):
    return {ZN[z]: float(gap[m & (LAB == z)].mean()) for z in ZN}


if sys.argv[1] == "read":
    bdir = sys.argv[2]
    bm = json.load(open(need(os.path.join(bdir, "meta.json"))))
    km = [f"{m['feature']}:{m['name']}" for m in bm["meta"]]
    stats = []
    for h in names:
        vals = dict(zip(km, bm["values"][h]))
        b = ext_all(f32(os.path.join(bdir, f"{h}.bin")), extra_for(vals))[vid]
        gap = np.linalg.norm(target(h)[vid] - b, axis=1)
        m = below_hairline(h)
        stats.append({"head": h, "gap": float(gap[m].mean()), "zones": zone_gaps(gap, m)})
    print(bdir)
    report(stats)
    # identity: which KOTOR head's target each build lies nearest to, on the feature below both heads' hairlines, once a plain shift
    # between the two is taken out, so only the shape counts
    BL = {s["head"]: None for s in stats}
    for h in names:
        vals = dict(zip(km, bm["values"][h]))
        BL[h] = ext_all(f32(os.path.join(bdir, f"{h}.bin")), extra_for(vals))[vid]
    MK = {h: below_hairline(h) for h in names}
    D = np.zeros((len(names), len(names)))
    for i, h in enumerate(names):
        for j, g in enumerate(names):
            k = MK[h] & MK[g]
            d = target(g)[vid][k] - BL[h][k]
            D[i, j] = np.linalg.norm(d - d.mean(0), axis=1).mean()
    rank = np.array([(D[i] < D[i, i]).sum() + 1 for i in range(len(names))])
    print(f"own KOTOR top of the face nearest on {int((rank == 1).sum())} of {len(names)} heads, in the nearest 3 on {int((rank <= 3).sum())}, "
          f"median rank {np.median(rank):.0f}")
    for s, r in zip(stats, rank):
        s["rank"] = int(r)
    if len(sys.argv) > 3:
        json.dump(stats, open(sys.argv[3], "w"), indent=1)
    sys.exit(0)

sets_s, rest_dir, resp_dir, out_f = sys.argv[1:5]
sets = sets_s.split(",")
RANGE = float(os.environ.get("RANGE", "1"))
WIDE = {k: float(v) for k, v in (x.split("=") for x in os.environ.get("WIDE", "").split(",") if x)}
RIDGE_MH = float(os.environ.get("RIDGE_MH", "0.01"))
RIDGE_OURS = float(os.environ.get("RIDGE_OURS", "0.001"))
FREE = os.environ.get("FREE") == "1"
TIE = os.environ.get("TIE", "1") == "1"
STILL_W = float(os.environ.get("STILL_W", "1"))
LOCAL_SL = {f"brow:{s['name']}" for s in top_sliders if s.get("group") == "local"}
# MakeHuman's eye sliders that reshape the opening itself are left out (MH_OPENING=1 keeps them): the opening is link 8's curve on
# KOTOR's openings and the eye position sliders place the eyeball, and at their ends these crease the eye's corners on our construction
OPENING = re.compile(r"^(Size|Height[123]|Corner[12] |Push[12] |Position )" if os.environ.get("MH_OPENING") != "1" else r"^$^")
# GUARD="key=low:high,...": a solve guard (version 4, section 11.2), the values a head may take, inside the slider's own range
GUARD = {k: tuple(float(x) for x in v.split(":")) for k, v in (x.split("=") for x in os.environ.get("GUARD", "").split(",") if x)}
# PIN="key=<json {head: value}>[:a:b],...": each head's value of that slider stays between a and b times its own value in the file (1 and
# 1 by default, a fixed value); heads the file does not name are solved freely. Round 4 pins the brow bar to the bar measured on each head's KOTOR skin: solved freely, the heads asked
# for 4.5 times the measured bar, because the bar was the one narrow shape that could chase the brow's other leftovers.
PIN = {}
for x in (x for x in os.environ.get("PIN", "").split(",") if x):
    k, v = x.split("=")
    p = v.split(":")
    PIN[k] = (json.load(open(need(p[0]))), float(p[1]) if len(p) > 1 else 1.0, float(p[2]) if len(p) > 2 else 1.0)

jobs = json.load(open(need(os.path.join(resp_dir, "..", "jobs_resp.json"))))
meta = {f"{m['feature']}:{m['name']}": m for m in json.load(open(need(os.path.join(resp_dir, "meta.json"))))["meta"]}
zero = f32(os.path.join(resp_dir, "j0000.bin"))
# the still skin: the nose, the cheeks and the mouth of the merged mesh, outside the feature
Zm = zones()[first]
still = np.nonzero(np.isin(Zm, ["nose", "cheeks", "mouth"]) & ~np.isin(np.arange(N0), vid))[0]
# BEND (0 by default, as jaw_solve.py) keeps each head's summed movement smooth: it penalises the movement's difference from the mean of
# its neighbours (its Laplacian) over the feature's visible skin and within 10 mm of it, the lining left out. Each slider passes at its
# own ends, but several stacked on one head fold the skin.
BEND = float(os.environ.get("BEND", "0"))
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import dijkstra
_T = triangles()
_T = _T[~HIDDEN[_T].any(1)]
_e = np.unique(np.sort(np.r_[_T[:, [0, 1]], _T[:, [1, 2]], _T[:, [2, 0]]], 1), axis=0)
_ref = ext_all(base(), np.zeros((NS, 3)))
_G = coo_matrix((np.linalg.norm(_ref[_e[:, 0]] - _ref[_e[:, 1]], axis=1), (_e[:, 0], _e[:, 1])), shape=(N, N)).tocsr()
ROUGH_AT = np.nonzero((dijkstra(_G + _G.T, indices=vid, min_only=True) <= 10) & ~HIDDEN & ~LINING)[0]
_deg = np.bincount(np.r_[_e[:, 0], _e[:, 1]], minlength=N).astype(float)
_AVG = coo_matrix((1 / np.maximum(_deg[np.r_[_e[:, 0], _e[:, 1]]], 1), (np.r_[_e[:, 0], _e[:, 1]], np.r_[_e[:, 1], _e[:, 0]])), shape=(N, N)).tocsr()
# CREASE (0 by default, round 5) is the same penalty on the skin where the nose meets the brow only: within CREASE_X (12) mm of the middle
# and from CREASE_Y (-12,16) mm round the eyes' line, on the mean target, visible. Round 4's crease there came from a stack of sliders (the
# brow bar, the glabella's sliders, MakeHuman's eyebrows and Epicanthus), each adding a few degrees, so the guard holds their sum smooth there.
CREASE = float(os.environ.get("CREASE", "0"))
_cx = float(os.environ.get("CREASE_X", "12")); _cy = [float(x) for x in os.environ.get("CREASE_Y", "-12,16").split(",")]
CREASE_AT = np.nonzero((np.abs(MEAN[:, 0]) < _cx) & (MEAN[:, 1] > _cy[0]) & (MEAN[:, 1] < _cy[1]) & (MEAN[:, 2] > 0) & ~HIDDEN & ~LINING)[0]
ROUGH, CRS = [], []
cols = []  # (key, sign, movement on vid (n, 3) mm, movement of the still skin, low, high)
for j in jobs:
    if j["label"] == "zero":
        continue
    f, name, v = j["label"].split("__")
    if f not in sets:
        continue
    key = f"{f}:{name}"
    if os.environ.get("KEEP") and not f.startswith("mh") and key not in os.environ["KEEP"].split(","):
        continue
    if f == "mh_eyes" and OPENING.match(name):
        continue
    raw = f32(os.path.join(resp_dir, j["name"] + ".bin")) - zero
    mall = ext_move_all(raw, float(v) * EXTRA.get(key, np.zeros((NS, 3))))
    mv = mall[vid]
    ms = mall[still]
    ROUGH.append((mall - _AVG @ mall)[ROUGH_AT])
    CRS.append((mall - _AVG @ mall)[CREASE_AT])
    if f.startswith("mh"):
        if TIE and f == "mh_eyes":
            key = re.sub(r" \((left|right)\)$", "", key)
        r = WIDE.get(key, RANGE)
        if key in GUARD:
            r = GUARD[key][1] if int(v) > 0 else -GUARD[key][0]
        cols.append((key, int(v), mv, ms, 0.0, r))
    else:
        lo, hi = meta[key]["low"], meta[key]["high"]
        if (FREE and key in LOCAL_SL) or (os.environ.get("FREE_OURS") == "1" and f == "brow"):
            lo, hi = -60.0, 60.0
        cols.append((key, 1, mv / float(v), ms / float(v), lo, hi))
if not cols:
    raise SystemExit(f"no sliders for {sets}")
# a tied MakeHuman pair: its left and right columns of the same sign add up into one
merged, rough, crs = {}, {}, {}
for c, r, q in zip(cols, ROUGH, CRS):
    k = (c[0], c[1])
    if k in merged:
        o = merged[k]; merged[k] = (o[0], o[1], o[2] + c[2], o[3] + c[3], o[4], o[5]); rough[k] = rough[k] + r; crs[k] = crs[k] + q
    else:
        merged[k] = c; rough[k] = r; crs[k] = q
cols = list(merged.values())
ROUGH = [rough[(c[0], c[1])] for c in cols]
CRS = [crs[(c[0], c[1])] for c in cols]
keys = sorted(set(c[0] for c in cols))
print(f"top of the face: {len(keys)} sliders, {len(cols)} columns, {len(vid)} target vertices, {len(still)} still vertices")
ridge = np.array([RIDGE_MH if c[0].startswith("mh") else RIDGE_OURS for c in cols])
lo = np.array([c[4] for c in cols]); hi = np.array([c[5] for c in cols])
A = np.stack([c[2] for c in cols], -1)  # (n, 3, k)
S = np.stack([c[3] for c in cols], -1)
still_rows = np.sqrt(STILL_W) * S.reshape(-1, len(cols)) / np.sqrt(len(still))
if BEND > 0:
    still_rows = np.vstack([still_rows, np.sqrt(BEND) * np.stack(ROUGH, -1).reshape(-1, len(cols)) / np.sqrt(len(ROUGH_AT))])
if CREASE > 0:
    still_rows = np.vstack([still_rows, np.sqrt(CREASE) * np.stack(CRS, -1).reshape(-1, len(cols)) / np.sqrt(len(CREASE_AT))])

out, stats = {}, []
for h in names:
    tg = target(h)[vid]
    m = below_hairline(h)
    nm = max(1, m.sum())
    B0 = f32(os.path.join(rest_dir, f"{h}.bin"))
    b = ext_all(B0, FIXED_EXTRA)[vid]
    rows = (A * m[:, None, None]).reshape(-1, len(cols)) / np.sqrt(nm)
    Am = np.vstack([rows, still_rows, np.diag(np.sqrt(ridge))])
    bm = np.r_[(((tg - b) * m[:, None]) / np.sqrt(nm)).ravel(), np.zeros(len(still_rows)), np.zeros(len(cols))]
    fixed = np.zeros(len(cols), bool)
    for _ in range(10):
        l2, h2 = lo.copy(), hi.copy(); l2[fixed] = 0; h2[fixed] = 1e-12
        for i, c in enumerate(cols):
            if c[0] in PIN and h in PIN[c[0]][0]:
                pv, a, bb = PIN[c[0]]
                q = sorted((a * pv.get(h, 0.0), bb * pv.get(h, 0.0)))
                l2[i], h2[i] = q[0] - 1e-9, q[1] + 1e-9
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
    gap = np.linalg.norm(tg - b - A @ x, axis=1)
    at_lim = 0
    for k, v in vals.items():
        i = [n for n, c in enumerate(cols) if c[0] == k]
        if v != 0 and any(abs(x[n] - hi[n]) < 1e-3 * max(1, abs(hi[n])) or (lo[n] < 0 and abs(x[n] - lo[n]) < 1e-3 * max(1, abs(lo[n]))) for n in i):
            at_lim += 1
    # a tied MakeHuman eye pair goes back to its left and right sliders
    full = {}
    for k, v in vals.items():
        if TIE and k.startswith("mh_eyes:"):
            full[k + " (left)"] = v; full[k + " (right)"] = v
        else:
            full[k] = v
    out[h] = full
    moved = float(np.linalg.norm(S @ x, axis=1).mean())
    stats.append({"head": h, "gap_before": float(gap0[m].mean()), "gap": float(gap[m].mean()), "at_limit": at_lim, "still": moved,
                  "zones": zone_gaps(gap, m)})
json.dump({"values": out, "stats": stats, "sets": sets}, open(out_f, "w"), indent=1)
g = np.array([s["gap"] for s in stats]); g0 = np.array([s["gap_before"] for s in stats]); L = np.array([s["at_limit"] for s in stats])
print(f"gap to the target: {np.median(g0):.2f} mm at rest, {np.median(g):.2f} mm solved (median of heads), worst {g.max():.2f}; "
      f"values at a limit per head: median {np.median(L):.0f}, max {L.max()} of {len(keys)}")
print(f"the solved values move the nose, the cheeks and the mouth by {np.median([s['still'] for s in stats]):.2f} mm (median), worst {max(s['still'] for s in stats):.2f}")
report(stats)

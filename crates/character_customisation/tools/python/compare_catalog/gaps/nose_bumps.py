"""Two hard-edged nose faults (reading 128): the ridge across the tip and the notch at the root.

What a person sees when it fails:
- "tip ridge": a ridge across the tip of the nose, bent into a V on a narrow tip, seen from below (Male A6 in viewer 2 on 2026-11-27).
- "root notch": a sharp notch at the root of the nose, between the eyes, so that the bridge just under it reads as a bump at three quarters
  (Bastila in viewer 2).
Both come from slider movements with a hard edge (head-notes/kjk-makehuman-slider-test-2026-11-25.md, "The nose's hard edges"): the edge of
"Tip shape" near its low end leaves a ridge, and MakeHuman's "Greek" near -1 pushes back a narrow band at the root.

KOTOR's raw meshes are faceted, so a bend read on them drowns these faults (readings 112 and 113). Both readings compare our build with the
nose solve's target for the same head instead: KOTOR's skin fitted with our own mesh (makehuman_test/inputs/rebuild3/targets), so both sides
have the same triangles and the same scale. Builds and targets are in the head frame, in mm.
- "tip ridge": each vertex's relief is its offset from the skin smoothed by 12 rounds of Laplacian smoothing, along the normal. The reading
  is the 98th percentile of |ours - KOTOR's| over the tip: the nose zone within 11 mm of KOTOR's median tip and no more than 6 mm under it.
- "root notch": the middle profile and the lines 4 mm to each side are cast every 0.25 mm and smoothed at 1 mm. The reading is the sharpest
  concave bend z'' (1/mm) from 10 mm under the eyes' line to 4 mm over it, ours minus KOTOR's.
Marks as readings 105 to 109 (marks.py): "off" is the gap from the head's KOTOR target to its nearest other KOTOR target (floors 0.3 mm and
0.02/mm), "broken" the median gap between two KOTOR targets.

Usage: python -I nose_bumps.py <label=build dir> ...   env OUT (json), PROOF=1
KOTOR's side is cached in <catalog>/_kotor/nose_bumps_kotor.json."""
import json, os, sys
WT = os.path.join(os.path.dirname(os.path.abspath(__file__)).split("/.claude/worktrees/")[0], ".claude", "worktrees")
sys.path.insert(0, os.environ.get("SKULL_DIR") or os.path.join(WT, "mh-skull-2", "crates/character_customisation/tools/python/makehuman_test"))
from skull_lib import *
import scipy.sparse as sp
from scipy.ndimage import gaussian_filter1d
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from marks import broken_marks, report

CAT = os.path.join(DATA, "catalog")
R3 = os.path.join(DATA, "makehuman_test", "inputs", "rebuild3", "targets")
ZONES = ["tip ridge", "root notch"]
FLOOR = {"tip ridge": 0.3, "root notch": 0.02}
T = merged_tris()
META = json.load(open(need(os.path.join(R3, "meta.json"))))
NM = META["merged"]


def smoother(n):
    i = np.r_[T[:, 0], T[:, 1], T[:, 2], T[:, 1], T[:, 2], T[:, 0]]
    j = np.r_[T[:, 1], T[:, 2], T[:, 0], T[:, 0], T[:, 1], T[:, 2]]
    A = sp.coo_matrix((np.ones(len(i)), (i, j)), shape=(n, n)).tocsr(); A.data[:] = 1
    d = np.asarray(A.sum(1)).ravel(); d[d == 0] = 1
    return sp.diags(1 / d) @ A


W = smoother(NM)


def relief(v, rounds=12):
    """Each vertex's offset from the skin smoothed by `rounds` rounds, along the vertex normal (a ridge > 0), mm."""
    s = v.copy()
    for _ in range(rounds):
        s = s + 0.5 * (W @ s - s)
    fn = np.cross(v[T[:, 1]] - v[T[:, 0]], v[T[:, 2]] - v[T[:, 0]])
    n = np.zeros_like(v)
    for k in range(3):
        np.add.at(n, T[:, k], fn)
    n /= np.linalg.norm(n, axis=1, keepdims=True) + 1e-12
    return np.einsum("ij,ij->i", v - s, n)


def profile(v, x0, ys):
    """z of the frontmost skin at x = x0 for each height y, by casting rays along -z."""
    A, B, C = v[T[:, 0]], v[T[:, 1]], v[T[:, 2]]
    d = (B[:, 1] - C[:, 1]) * (A[:, 0] - C[:, 0]) + (C[:, 0] - B[:, 0]) * (A[:, 1] - C[:, 1])
    ok = np.abs(d) > 1e-9
    d = np.where(ok, d, 1)
    out = np.full(len(ys), np.nan)
    for k, y in enumerate(ys):
        w0 = ((B[:, 1] - C[:, 1]) * (x0 - C[:, 0]) + (C[:, 0] - B[:, 0]) * (y - C[:, 1])) / d
        w1 = ((C[:, 1] - A[:, 1]) * (x0 - C[:, 0]) + (A[:, 0] - C[:, 0]) * (y - C[:, 1])) / d
        m = ok & (w0 >= 0) & (w1 >= 0) & (1 - w0 - w1 >= 0)
        if m.any():
            out[k] = (w0 * A[:, 2] + w1 * B[:, 2] + (1 - w0 - w1) * C[:, 2])[m].max()
    return out


def notch(v, ey):
    ys = np.arange(ey - 14, ey + 8, 0.25)
    best = -9.0
    for x0 in (0, -4, 4):
        z = profile(v, x0, ys)
        if np.isnan(z).all():
            continue
        z = np.interp(ys, ys[~np.isnan(z)], z[~np.isnan(z)])
        c = np.gradient(np.gradient(gaussian_filter1d(z, 4), 0.25), 0.25)
        m = (ys >= ey - 10) & (ys <= ey + 4)
        best = max(best, float(c[m].max()))
    return best


def targets(names):
    X = {h: np.fromfile(need(os.path.join(R3, f"{h}.f32")), "<f4").reshape(-1, NM, 3).astype(float) for h in names}
    root = np.mean([X[h][1] for h in names], 0)
    w = np.clip((root[:, 1] + 8) / 6, 0, 1); w = (w * w * (3 - 2 * w))[:, None]
    return {h: w * X[h][0] + (1 - w) * np.fromfile(need(os.path.join(R3, f"{h}.clean.f32")), "<f4").reshape(NM, 3).astype(float) for h in names}


def landmarks(h):
    return json.load(open(need(os.path.join(CAT, "_kotor", f"{h}.json"))))["mm"]


def setup(names):
    """KOTOR's side: per head its target's relief and notch, the tip zone, and the marks."""
    TG = targets(names)
    mean = np.mean([TG[h] for h in names], 0)
    tip = np.median([landmarks(h)["nose tip"] for h in names], 0)
    zone = (np.array(META["zone"], float) > 0.5) & (np.linalg.norm(mean - tip, axis=1) < 11) & (mean[:, 1] > tip[1] - 6)
    RK = {h: relief(TG[h]) for h in names}
    f = os.path.join(CAT, "_kotor", "nose_bumps_kotor.json")
    if os.path.exists(f):
        K = json.load(open(f))
    else:
        NK = {h: notch(TG[h], landmarks(h)["eyes"][1]) for h in names}
        pairs = {z: [] for z in ZONES}
        near = {z: {} for z in ZONES}
        for h in names:
            d_tip = [float(np.percentile(np.abs(RK[h][zone] - RK[o][zone]), 98)) for o in names if o != h]
            d_root = [abs(NK[h] - NK[o]) for o in names if o != h]
            near["tip ridge"][h] = max(FLOOR["tip ridge"], min(d_tip)); near["root notch"][h] = max(FLOOR["root notch"], min(d_root))
            pairs["tip ridge"] += d_tip; pairs["root notch"] += d_root
        K = {"notch": NK, "marks": near, "pairs": pairs}
        json.dump(K, open(f, "w"))
    return TG, RK, zone, K


def main():
    names = heads()
    TG, RK, zone, K = setup(names)
    MK, BR = K["marks"], broken_marks(K["pairs"])
    if os.environ.get("PROOF"):
        print(f"KOTOR: tip zone {int(zone.sum())} vertices; notch median {np.median(list(K['notch'].values())):.3f}/mm; "
              f"off marks median {np.median(list(MK['tip ridge'].values())):.2f} mm and {np.median(list(MK['root notch'].values())):.3f}/mm; "
              f"broken marks {BR['tip ridge']:.2f} mm and {BR['root notch']:.3f}/mm")
    out = {"broken_mark": BR}
    for arg in sys.argv[1:]:
        lab, d = arg.split("=", 1)
        R, flags, broken = {}, {}, {}
        for h in names:
            v = build(d, h)
            g = {"tip ridge": float(np.percentile(np.abs(relief(v)[zone] - RK[h][zone]), 98)),
                 "root notch": notch(v, landmarks(h)["eyes"][1]) - K["notch"][h]}
            unit = {"tip ridge": "mm", "root notch": "/mm"}
            why = [f"{z} {g[z]:.2f} {unit[z]} past KOTOR's (mark {MK[z][h]:.2f})" for z in ZONES if g[z] > MK[z][h]]
            bad = [f"{z} {g[z]:.2f} {unit[z]} past KOTOR's (broken mark {BR[z]:.2f})" for z in ZONES if g[z] > BR[z]]
            R[h] = {"gap": g, "flags": why, "broken": bad}
            if why:
                flags[h] = why
            if bad:
                broken[h] = bad
        out[lab] = R
        out[lab + "/summary"] = {z: {"median": float(np.median([R[h]["gap"][z] for h in names])),
                                     "off": sum(1 for h in names if any(w.startswith(z + " ") for w in R[h]["flags"])),
                                     "broken": sum(1 for h in names if any(w.startswith(z + " ") for w in R[h]["broken"]))} for z in ZONES}
        print(f"{lab}:")
        for z in ZONES:
            s = out[lab + "/summary"][z]
            rank = sorted(names, key=lambda h: -R[h]["gap"][z])
            print(f"  {z:11s} ours minus KOTOR's, median {s['median']:+.3f}; {s['broken']} heads broken, {s['off']} off; "
                  f"pmha06 #{rank.index('pmha06') + 1}, p_bastilah #{rank.index('p_bastilah') + 1}")
        report(lab, R, flags, broken)
    if os.environ.get("OUT"):
        json.dump(out, open(os.environ["OUT"], "w"))


if __name__ == "__main__":
    main()

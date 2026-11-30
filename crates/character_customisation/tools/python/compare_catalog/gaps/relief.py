"""Grooves and ridges in three named zones of the face: the brow, the root of the nose and the skin under the nose (registry gap 9).

What a person sees when it fails: a dark line along the brow (as on Male A6 in viewer 2), a dark band across the root of the nose between the
eyes (as on Bastila), or a small ridge just under the nose (as on Male A6). In game light, a groove the skin makes at the scale of a
feature shades as a dark line, and a ridge as a light one.

The skin is sampled every 0.7 mm, KOTOR's raw face mesh and the viewer's own mesh of our build (FULL=1 builds) alike, both in the head frame.
At each sample in a zone, the relief is how far the sample stands out of the plane fitted to the skin within 5 mm of it, along that plane's
normal turned toward the front: a groove reads negative and a ridge positive. Only skin facing the front or down is read (the normal's
forward part over 0.2), so the sides of the nose do not count as grooves.
- "brow line": 8 to 45 mm out from the middle on each side, from 6 mm over the eyes' line to 15 mm over the brow's crest. Its reading is the
  groove: the 3rd percentile of the relief, as a depth in mm (positive).
- "nose root": within 12 mm of the middle, from 8 mm under the eyes' line to 14 mm over it. Its reading is the groove, as above.
- "under the nose": within 12 mm of the middle, from 2 mm over the upper lip to 2 mm under the nose's base. Its reading is the ridge: the
  97th percentile of the relief.
The zones sit on KOTOR's landmarks (kotor_prep.py). On our build they move with our face's place, read as reading 105 reads it (our middle
profile laid on KOTOR's between the chin and the eyes), so a face that sits low is read on its own brow and nose.

A zone fails when our reading passes KOTOR's own for that head by more than a mark. Like readings 105 to 109 it has two marks (marks.py).
"Off" is the difference between that KOTOR head's reading and its nearest other KOTOR head's, at least 0.3 mm. "Broken" is the median
difference between any two KOTOR heads. KOTOR's noise is its left half of the zone against its right half.

Usage: python -I relief.py <label=build dir> ...   env OUT (json), PROOF=1
KOTOR's readings are cached in <catalog>/_kotor/relief_kotor.json."""
import json, os, sys
WT = os.path.join(os.path.dirname(os.path.abspath(__file__)).split("/.claude/worktrees/")[0], ".claude", "worktrees")
sys.path.insert(0, os.environ.get("SKULL_DIR") or os.path.join(WT, "mh-skull-2", "crates/character_customisation/tools/python/makehuman_test"))
from skull_lib import *
from scipy.spatial import cKDTree
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from marks import broken_marks, report

CAT = os.path.join(DATA, "catalog")
R_MM = 5.0
STEP = 0.7
FRONT = 0.2
FLOOR = 0.3
ZONES = ["brow line", "nose root", "under the nose"]


def boxes(L):
    """Per zone: |x| range, y range, and whether its reading is a groove (-1) or a ridge (+1)."""
    y = lambda n: L[n][1]
    return {"brow line": ((8, 45), (y("eyes") + 6, y("brow") + 15), -1),
            "nose root": ((0, 12), (y("eyes") - 8, y("eyes") + 14), -1),
            "under the nose": ((0, 12), (y("upper lip") + 2, y("nose base") - 2), 1)}


def relief(v, t, L):
    """Per zone and per side (left: x > 0), the relief of every sample in it."""
    B = boxes(L)
    lo = min(b[1][0] for b in B.values()) - 2 * R_MM
    hi = max(b[1][1] for b in B.values()) + 2 * R_MM
    keep = ((v[t][:, :, 1] > lo) & (v[t][:, :, 1] < hi) & (np.abs(v[t][:, :, 0]) < 55) & (v[t][:, :, 2] > -40)).any(1)
    t = t[keep]
    p, which = sample(v, t, STEP)
    tn = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    tn /= np.linalg.norm(tn, axis=1, keepdims=True) + 1e-12
    tree = cKDTree(p)
    out = {}
    for z, ((x0, x1), (y0, y1), sign) in B.items():
        ax = np.abs(p[:, 0])
        m = (ax >= x0) & (ax <= x1) & (p[:, 1] >= y0) & (p[:, 1] <= y1)
        idx = np.nonzero(m)[0]
        rel = np.full(len(idx), np.nan)
        for k, i in enumerate(idx):
            nb = p[tree.query_ball_point(p[i], R_MM)]
            if len(nb) < 12:
                continue
            c = nb.mean(0)
            n = np.linalg.svd(nb - c, full_matrices=False)[2][2]
            # the plane's normal turned toward the skin's own side
            if np.dot(n, tn[which[i]]) < 0:
                n = -n
            if n[2] < FRONT:
                continue
            rel[k] = np.dot(p[i] - c, n)
        out[z] = {"left": rel[(p[idx, 0] > 0) & ~np.isnan(rel)].tolist(), "right": rel[(p[idx, 0] <= 0) & ~np.isnan(rel)].tolist()}
    return out


def score(rel, zone):
    """The zone's reading in mm: the groove's depth, or the ridge's height."""
    r = np.asarray(rel, float)
    if len(r) < 20:
        return None
    return float(-np.percentile(r, 3)) if boxes_sign(zone) < 0 else float(np.percentile(r, 97))


def boxes_sign(zone):
    return -1 if zone != "under the nose" else 1


def landmarks(h):
    return json.load(open(need(os.path.join(CAT, "_kotor", f"{h}.json"))))["mm"]


def kotor_one(h):
    v, t = kotor(h)
    return relief(v, t, landmarks(h))


def kotor_side(names):
    f = os.path.join(CAT, "_kotor", "relief_kotor.json")
    if os.path.exists(f):
        return json.load(open(f))
    from multiprocessing import Pool
    with Pool(8) as pool:
        Rl = dict(zip(names, pool.map(kotor_one, names)))
    S = {h: {z: score(Rl[h][z]["left"] + Rl[h][z]["right"], z) for z in ZONES} for h in names}
    noise = {h: {z: (lambda a, b: None if a is None or b is None else abs(a - b))(score(Rl[h][z]["left"], z), score(Rl[h][z]["right"], z)) for z in ZONES} for h in names}
    marks, pairs = {}, {z: [] for z in ZONES}
    for h in names:
        marks[h] = {}
        for z in ZONES:
            d = [abs(S[h][z] - S[o][z]) for o in names if o != h and S[h][z] is not None and S[o][z] is not None]
            marks[h][z] = max(FLOOR, min(d)) if d else None
            pairs[z] += d
    out = {"score": S, "noise": noise, "marks": marks, "pairs": pairs}
    json.dump(out, open(f, "w"))
    return out


def our_one(args):
    d, h, up, fw = args
    v, t = build_full(d, h)
    L = {k: (None if p is None else [p[0], p[1] + up, p[2] + fw]) for k, p in landmarks(h).items()}
    return relief(v, t, L)


def places(d, names):
    """Our face's place per head (up, forward) in mm, as reading 105 reads it."""
    import side_outline as so
    K = so.kotor_side()
    ys = np.arange(-200, 120, 0.5)
    FT = so.T[so.SKIN[so.T].all(1)]
    out = {}
    for h in names:
        zk = np.array([np.nan if x is None else x for x in K[h]["z"]])
        _, zo = so.prof(so.read_dir(d, h), FT)
        L = K[h]["L"]
        lo = L["chin bottom"][1] if L.get("chin bottom") else L["lip line"][1] - 45
        _, dy, dz = so.place(ys, zk, zo, lo, L["eyes"][1])
        out[h] = (-dy, -dz)
    return out


def main():
    names = heads()
    K = kotor_side(names)
    S, MK = K["score"], K["marks"]
    BR = broken_marks(K["pairs"])
    if os.environ.get("PROOF"):
        print("KOTOR per zone, median mm: its reading, its noise (left half against right half), the off mark and the broken mark")
        for z in ZONES:
            med = lambda v: np.median([x for x in v if x is not None])
            print(f"  {z:16s} reading {med([S[h][z] for h in names]):.2f}   noise {med([K['noise'][h][z] for h in names]):.2f}   "
                  f"off {med([MK[h][z] for h in names]):.2f}   broken {BR[z]:.2f}")
    out = {"broken_mark": BR}
    from multiprocessing import Pool
    for arg in sys.argv[1:]:
        lab, d = arg.split("=", 1)
        P = places(d, names)
        with Pool(8) as pool:
            Rl = dict(zip(names, pool.map(our_one, [(d, h, *P[h]) for h in names])))
        R, flags, broken = {}, {}, {}
        for h in names:
            g = {}
            for z in ZONES:
                s = score(Rl[h][z]["left"] + Rl[h][z]["right"], z)
                g[z] = None if s is None or S[h][z] is None else s - S[h][z]
            word = lambda z: "groove" if boxes_sign(z) < 0 else "ridge"
            why = [f"{z} {word(z)} {g[z]:.2f} mm past KOTOR's (mark {MK[h][z]:.2f})" for z in ZONES if g[z] is not None and MK[h][z] and g[z] > MK[h][z]]
            bad = [f"{z} {word(z)} {g[z]:.2f} mm past KOTOR's (broken mark {BR[z]:.2f})" for z in ZONES if g[z] is not None and BR.get(z) and g[z] > BR[z]]
            R[h] = {"gap": g, "ours": {z: score(Rl[h][z]["left"] + Rl[h][z]["right"], z) for z in ZONES}, "kotor": S[h], "place": P[h], "flags": why, "broken": bad}
            if why:
                flags[h] = why
            if bad:
                broken[h] = bad
        out[lab] = R
        out[lab + "/summary"] = {z: {"median": float(np.median([R[h]["gap"][z] for h in names if R[h]["gap"][z] is not None])),
                                     "off": sum(1 for h in names if any(w.startswith(z + " ") for w in R[h]["flags"])),
                                     "broken": sum(1 for h in names if any(w.startswith(z + " ") for w in R[h]["broken"]))} for z in ZONES}
        print(f"{lab}:")
        for z in ZONES:
            s = out[lab + "/summary"][z]
            print(f"  {z:16s} our reading minus KOTOR's, median {s['median']:+.2f} mm; {s['broken']} heads broken, {s['off']} off")
        report(lab, R, flags, broken)
    if os.environ.get("OUT"):
        json.dump(out, open(os.environ["OUT"], "w"))


if __name__ == "__main__":
    main()

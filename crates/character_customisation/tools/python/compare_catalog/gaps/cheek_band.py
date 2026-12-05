"""The cheek and the back of the jaw beside the mouth, in level slices (David's fault b on Female B4, 2026-11-27: "if you slice the outline at
her cheek/back of jaw, the area at the same level as the lips is way less full in ours than in KOTOR's").

What a person sees when it fails: from the front or from above, the cheek and the back of the jaw beside the mouth are fuller or thinner
than KOTOR's.

Why reading 78 (skull_measure.py's outline from above) missed it. Its six planes sit at the brow, the eyes, the cheekbone, the nose's base,
the mouth and the jaw. The nose's base and the mouth lie 23 mm apart on Female B4, and her fault lies between them: 10 mm over the line
between the lips, KOTOR's cheek stands 3 to 5 mm outside ours from 50 to 100 mm behind the eyes, while at the line itself the two lie
together. The plane also stops 80 mm behind the eyes, in front of the back of the jaw.

This reading cuts level planes every 2 mm, in two bands cut at KOTOR's own landmarks: "upper lip" from the nose's base to the line between
the lips, and "lower lip" from that line to 20 mm under it. On each plane, rays every 2 degrees from a point 40 mm behind the eyes find the
outermost skin (skull_measure.py's outline), and the rays from 25 to 111 degrees off straight ahead are read (its corner and side), as far as
105 mm behind the eyes, on a shared grid of planes every 2 mm in the frame both heads share: no ear reaches down to these heights. Each side is read apart, in the world's orientation (the head frame is turned
about 1.5 degrees against it). KOTOR's surface is its bald reference where it has one; rays that land on the reference's fill are not read.
Our build is read with its ear flaps hidden.

The gap of a band on a side is the mean |our radius - KOTOR's| over its planes and rays, with the signed mean ("thinner" or "fuller").
Marks (marks.py): "off" is the gap from that KOTOR head to its nearest other KOTOR head on the same band and side (at least 1 mm); "broken"
is the median gap between any two KOTOR heads there. KOTOR's noise is its left side against its right side, mirrored.

Usage: python -I cheek_band.py <label=build dir> ...   env OUT (json), PROOF=1
KOTOR's outlines and marks are cached in <catalog>/_kotor/cheek_band_kotor.json."""
import json, os, sys
WT = os.path.join(os.path.dirname(os.path.abspath(__file__)).split("/.claude/worktrees/")[0], ".claude", "worktrees")
sys.path.insert(0, os.environ.get("SKULL_DIR") or os.path.join(WT, "mh-skull-2", "crates/character_customisation/tools/python/makehuman_test"))
from skull_lib import *
from skull_measure import kotor_surface
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from marks import broken_marks, summary, report

CAT = os.path.join(DATA, "catalog")
GRID = np.arange(-112.0, -35.0, 2.0)
ANG = np.radians(np.arange(25, 112, 2.0))
CENTRE = np.array([0.0, -40.0])
BACK_Z = -105.0
BANDS = ["upper lip", "lower lip"]
SIDES = ["left", "right"]


def bands(h):
    """The grid's planes in each band, cut at KOTOR head h's own landmarks."""
    L = json.load(open(need(os.path.join(CAT, "_kotor", f"{h}.json"))))["mm"]
    nb, line = L["nose base"][1], L["lip line"][1]
    return {"upper lip": (GRID >= line) & (GRID <= nb), "lower lip": (GRID >= line - 20) & (GRID <= line)}


def radii(v, t, fl):
    """Per side, the outermost skin's radius on each plane of the grid and each ray (nan where none, behind BACK_Z, or on filled skin)."""
    w = v @ FR
    out = {s: np.full((len(GRID), len(ANG)), np.nan) for s in SIDES}
    tree = None
    if fl is not None and fl.any():
        from scipy.spatial import cKDTree
        tree = cKDTree(w[fl])
    for k, y in enumerate(GRID):
        seg = slice_segments(w, t, y)
        for s, sg in (("left", 1.0), ("right", -1.0)):
            r = radial(seg, CENTRE, sg * ANG)
            x, z = sg * np.sin(ANG) * r, CENTRE[1] + np.cos(ANG) * r
            r[~(z > BACK_Z)] = np.nan
            if tree is not None and np.isfinite(r).any():
                m = np.isfinite(r)
                near = tree.query(np.c_[x[m], np.full(m.sum(), y), z[m]])[0] < 3.0
                r[np.nonzero(m)[0][near]] = np.nan
            out[s][k] = r
    return out


def read_kotor(h):
    return radii(*kotor_surface(h))


def read_ours(src, h):
    from skull_solve_masks import FLAPS
    T = merged_tris()
    hid = u8("hidden").astype(bool)
    for ring, inner in FLAPS:
        hid[inner] = True
    return radii(build(src, h), T[~hid[T].any(1)], None)


def gap(a, b, m):
    a, b = np.asarray(a, float)[m], np.asarray(b, float)[m]
    k = np.isfinite(a) & np.isfinite(b)
    if k.sum() < 20:
        return None, None
    d = a[k] - b[k]
    return float(np.abs(d).mean()), float(d.mean())


def kotor_side(names):
    f = os.path.join(CAT, "_kotor", "cheek_band_kotor.json")
    if os.path.exists(f):
        J = json.load(open(f))
        J["outlines"] = {h: {s: np.array(v, float) for s, v in r.items()} for h, r in J["outlines"].items()}
        return J
    from multiprocessing import Pool
    with Pool(8) as pool:
        K = dict(zip(names, pool.map(read_kotor, names)))
    marks, noise, pairs = {}, {}, {b: [] for b in BANDS}
    for h in names:
        marks[h], noise[h] = {}, {}
        for b, m in bands(h).items():
            noise[h][b] = gap(K[h]["left"], K[h]["right"], m)[0]
            for s in SIDES:
                v = [gap(K[o][s], K[h][s], m)[0] for o in names if o != h]
                v = [x for x in v if x is not None]
                pairs[b] += v
                marks[h][f"{s}/{b}"] = max(1.0, min(v)) if v else None
    out = {"outlines": {h: {s: np.where(np.isnan(x), None, x).tolist() for s, x in r.items()} for h, r in K.items()}, "marks": marks,
           "noise": noise, "broken": broken_marks(pairs)}
    json.dump(out, open(f, "w"))
    out["outlines"] = K
    return out


def main():
    names = heads()
    K = kotor_side(names)
    BR = K["broken"]
    if os.environ.get("PROOF"):
        for b in BANDS:
            nz = [K["noise"][h][b] for h in names if K["noise"][h][b] is not None]
            mk = [K["marks"][h][f"{s}/{b}"] for h in names for s in SIDES if K["marks"][h][f"{s}/{b}"] is not None]
            print(f"{b}: KOTOR's left against its right, median {np.median(nz):.2f} mm (90th percentile {np.percentile(nz, 90):.2f}); "
                  f"off mark median {np.median(mk):.2f} mm; broken mark {BR[b]:.2f} mm")
    out = {"kotor_mark": K["marks"], "broken_mark": BR}
    for arg in sys.argv[1:]:
        lab, d = arg.split("=", 1)
        from multiprocessing import Pool
        with Pool(8) as pool:
            O = dict(zip(names, pool.starmap(read_ours, [(d, h) for h in names])))
        R, flags, broken = {}, {}, {}
        for h in names:
            r = {"gap": {}, "signed": {}, "flags": [], "broken": []}
            for b in BANDS:
                for s in SIDES:
                    k = f"{s}/{b}"
                    g, sg = gap(O[h][s], K["outlines"][h][s], bands(h)[b])
                    r["gap"][k], r["signed"][k] = g, sg
                    if g is None:
                        continue
                    way = "thinner" if sg < 0 else "fuller"
                    if K["marks"][h][k] is not None and g > K["marks"][h][k]:
                        r["flags"].append(f"{k} {g:.1f} mm {way} (mark {K['marks'][h][k]:.1f})")
                    if g > BR[b]:
                        r["broken"].append(f"{k} {g:.1f} mm {way} (broken mark {BR[b]:.1f})")
            R[h] = r
            if r["flags"]:
                flags[h] = r["flags"]
            if r["broken"]:
                broken[h] = r["broken"]
        out[lab] = R
        keys = [f"{s}/{b}" for b in BANDS for s in SIDES]
        out[lab + "/summary"] = summary(R, keys, "gap")
        print(f"{lab}:")
        for k in keys:
            v = sorted(((R[h]["gap"][k], h) for h in R if R[h]["gap"][k] is not None), reverse=True)
            print(f"  {k:18s} gap median {np.median([x for x, _ in v]):.2f} mm; worst: " + ", ".join(f"{h} {x:.1f}" for x, h in v[:6]) +
                  f"; pfhb04 rank {[h for _, h in v].index('pfhb04') + 1}")
        report(lab, R, flags, broken)
    if os.environ.get("OUT"):
        json.dump(out, open(os.environ["OUT"], "w"))


if __name__ == "__main__":
    main()

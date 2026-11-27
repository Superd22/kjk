"""Coronal sections: vertical cuts parallel to the face, seen from the front (David, 2026-11-27: "i think we need vertical slices seen from the
front not just horizontal slices seen from the top"; on Female B4, a cut "at her cheek/back of jaw", where "the area at the same level as
the lips is way less full in ours than in KOTOR's").

What a person sees when it fails: cut at one depth and seen from the front, our head is narrower or wider than KOTOR's at some height, for
example the cheek and the back of the jaw beside the lips.

Each head is cut at 7 depths set on its own KOTOR landmarks, so the cuts land on the same anatomy on every head: evenly spaced from 5 mm
behind the mouth's corners (the depth of the lip measure's outermost column, lips_kotor.json) to the ear's centre (kotor_prep.py's ear),
since the back of the jaw lies under the ear. Cuts 1 to 3 are "by the mouth" (the cheek beside the mouth), cuts 5 to 7 "at the back of the jaw" (the jaw's corner
and the skin in front of the ear); cut 4 counts in neither. At each cut the section's reach to the left and to the right is read at every
height every 1 mm: the skin is sampled every 1 mm in the world's orientation (the head frame is turned about 1.5 degrees against it) and
binned in a slab 2 mm thick. At the back cuts, the heights over the ear's bottom (its centre less 38 mm) are not read, because
KOTOR's ear area is closed and ours is hidden, which leaves holes in our section there; so the brow, the eyes and the cheekbone are read
only by the mouth. Both heads are read without ears: KOTOR's ear-closed or bald reference (skull_lib.bald), our build with its ear
flaps hidden, as in jaw_neck.py.

Parts: a height band round each of KOTOR's landmarks (the brow, the eyes, the cheekbone 35% of the way down to the nose's base,
the nose's base, the line between the lips, the jaw halfway from the lips to the chin's bottom, and the chin 5 mm over its bottom), each
running halfway to the next landmark so the bands meet, crossed with the two groups of cuts. A part's gap is the mean |our width - KOTOR's| over its cuts and heights, with the signed mean ("thinner" or
"fuller"). The width is the mean of the two sides' reach, which takes out KOTOR's own left-right asymmetry (the reason reading 123 failed);
the per-side gaps are kept in the json. Marks (marks.py): "off" is the gap from that KOTOR head to its nearest other KOTOR head on the same
part (at least 1 mm); "broken" is the median gap between any two KOTOR heads there.

Proof (PROOF=1): KOTOR's noise per side is its left reach against its right reach on the same part. With the mean of both sides, the
left-right asymmetry is gone, and what remains is the head frame's turn, which the world's orientation takes out.

Usage: python -I coronal.py <label=build dir> ...   env OUT (json), PROOF=1
KOTOR's sections are cached in <catalog>/_kotor/coronal_kotor.json."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from jaw_neck import sample, FR, bald, build, merged_tris, u8, heads, need, CAT, DATA, np, broken_marks, summary, report

YS = np.arange(-135, 46)
ZS = np.arange(-125, 46)
BANDS = ["brow", "eyes", "cheekbone", "nose base", "lips", "jaw", "chin"]
GROUPS = {"by the mouth": (0, 1, 2), "at the back of the jaw": (4, 5, 6)}
# at the back cuts, heights over the ear's bottom (the ear's centre less 38 mm) are not read: KOTOR's ear area is closed, ours is hidden
EAR_BELOW = 38.0
KLIPS = os.path.join(DATA, "makehuman_test/mouth/values/lips_kotor.json")


def reach(v, t):
    """Left and right reach per height (YS) and depth (ZS), from samples in slabs 2 mm thick round each depth."""
    p, _ = sample(v, t, 1.0)
    p = p @ FR
    iy = np.round(p[:, 1]).astype(int) - YS[0]
    out = {}
    for s, sg in (("left", 1.0), ("right", -1.0)):
        R = np.full((len(YS), len(ZS)), -np.inf)
        for dz in (-1, 0, 1):
            iz = np.round(p[:, 2]).astype(int) + dz - ZS[0]
            ok = (iy >= 0) & (iy < len(YS)) & (iz >= 0) & (iz < len(ZS))
            np.maximum.at(R, (iy[ok], iz[ok]), sg * p[ok, 0])
        R[~np.isfinite(R)] = np.nan
        out[s] = R
    return out


def kotor_one(h):
    ref, real = bald(h)
    T = merged_tris()
    hid = u8("hidden").astype(bool)
    return reach(ref, T[~hid[T].any(1)])


def build_one(src, h):
    from skull_solve_masks import FLAPS
    T = merged_tris()
    hid = u8("hidden").astype(bool)
    for ring, inner in FLAPS:
        hid[inner] = True
    return reach(build(src, h), T[~hid[T].any(1)])


_lips = None


def cuts(h):
    """The 7 cut depths of head h (mm, head frame) and its height bands."""
    global _lips
    if _lips is None:
        _lips = json.load(open(KLIPS))
    L = json.load(open(need(os.path.join(CAT, "_kotor", f"{h}.json"))))["mm"]
    cols = _lips[h]["columns"] if _lips.get(h) else None
    corner = np.mean([max(c, key=lambda q: abs(q["x"]))["line"][0] for c in cols]) if cols else L["lip line"][2] - 18
    zs = np.linspace(corner - 5, L["ear"][2], 7)
    e, nb, line = L["eyes"][1], L["nose base"][1], L["lip line"][1]
    cb = L["chin bottom"][1] if L.get("chin bottom") else line - 45
    ys = {"brow": L["brow"][1], "eyes": e, "cheekbone": e + 0.35 * (nb - e), "nose base": nb, "lips": line, "jaw": 0.5 * (line + cb),
          "chin": cb + 5}
    # each band runs halfway to the next landmark, so the bands meet: the lips' band holds the skin between the nose's base and the lips
    names = list(ys)
    edges = {b: (0.5 * (ys[b] + ys[names[k + 1]]) if k + 1 < len(names) else ys[b] - 5,
                 0.5 * (ys[b] + ys[names[k - 1]]) if k > 0 else ys[b] + 5) for k, b in enumerate(names)}
    return zs, edges, L["ear"][1] - EAR_BELOW


def section(R, z):
    return R[:, int(round(z)) - ZS[0]]


def part_gaps(A, B, h, mean_sides=True):
    """{band/group: (gap, signed)} of sections A (ours or another head) against B (KOTOR head h), cut at h's depths."""
    zs, ys, ear = cuts(h)
    out = {}
    for g, idx in GROUPS.items():
        for b in BANDS:
            m = (YS >= ys[b][0]) & (YS <= ys[b][1]) & ((YS < ear) if g == "at the back of the jaw" else True)
            if mean_sides:
                d = np.concatenate([(0.5 * (section(A["left"], zs[i]) + section(A["right"], zs[i])) - 0.5 * (section(B["left"], zs[i]) + section(B["right"], zs[i])))[m] for i in idx])
            else:
                d = np.concatenate([(section(A[s], zs[i]) - section(B[s], zs[i]))[m] for i in idx for s in ("left", "right")])
            d = d[~np.isnan(d)]
            out[f"{b}, {g}"] = (float(np.abs(d).mean()), float(d.mean())) if len(d) >= 8 else (None, None)
    return out


def side_noise(K, h):
    """KOTOR's left reach against its right reach per part."""
    zs, ys, ear = cuts(h)
    out = {}
    for g, idx in GROUPS.items():
        for b in BANDS:
            m = (YS >= ys[b][0]) & (YS <= ys[b][1]) & ((YS < ear) if g == "at the back of the jaw" else True)
            d = np.concatenate([(section(K["left"], zs[i]) - section(K["right"], zs[i]))[m] for i in idx])
            d = d[~np.isnan(d)]
            out[f"{b}, {g}"] = float(np.abs(d).mean()) if len(d) >= 8 else None
    return out


PARTS = [f"{b}, {g}" for g in GROUPS for b in BANDS if g == "by the mouth" or b in ("nose base", "lips", "jaw", "chin")]


def kotor_side(names):
    f = os.path.join(CAT, "_kotor", "coronal_kotor.json")
    if os.path.exists(f):
        J = json.load(open(f))
        J["sections"] = {h: {s: np.array(v, float) for s, v in r.items()} for h, r in J["sections"].items()}
        return J
    from multiprocessing import Pool
    with Pool(8) as pool:
        K = dict(zip(names, pool.map(kotor_one, names)))
    marks, pairs, side_pairs, noise = {}, {p: [] for p in PARTS}, {p: [] for p in PARTS}, {}
    for h in names:
        G = {o: part_gaps(K[o], K[h], h) for o in names if o != h}
        S = {o: part_gaps(K[o], K[h], h, mean_sides=False) for o in names if o != h}
        marks[h] = {}
        for p in PARTS:
            v = [G[o][p][0] for o in G if G[o][p][0] is not None]
            pairs[p] += v
            side_pairs[p] += [S[o][p][0] for o in S if S[o][p][0] is not None]
            marks[h][p] = max(1.0, min(v)) if v else None
        noise[h] = side_noise(K[h], h)
    out = {"sections": {h: {s: np.where(np.isnan(x), None, x).tolist() for s, x in r.items()} for h, r in K.items()}, "marks": marks,
           "noise": noise, "broken": broken_marks(pairs), "broken_per_side": broken_marks(side_pairs)}
    json.dump(out, open(f, "w"))
    out["sections"] = K
    return out


def main():
    names = heads()
    K = kotor_side(names)
    BR = K["broken"]
    if os.environ.get("PROOF"):
        print("part: KOTOR's left against its right (median, 90th percentile) | off mark median | broken mark (mean of both sides) | broken mark per side")
        for p in PARTS:
            nz = [K["noise"][h][p] for h in names if K["noise"][h][p] is not None]
            mk = [K["marks"][h][p] for h in names if K["marks"][h][p] is not None]
            print(f"  {p:38s} {np.median(nz):5.2f} {np.percentile(nz, 90):5.2f} | {np.median(mk):5.2f} | {BR[p]:5.2f} | {K['broken_per_side'][p]:5.2f}")
    out = {"kotor_mark": K["marks"], "broken_mark": BR}
    for arg in sys.argv[1:]:
        lab, d = arg.split("=", 1)
        from multiprocessing import Pool
        with Pool(8) as pool:
            O = dict(zip(names, pool.starmap(build_one, [(d, h) for h in names])))
        R, flags, broken = {}, {}, {}
        for h in names:
            G, S = part_gaps(O[h], K["sections"][h], h), part_gaps(O[h], K["sections"][h], h, mean_sides=False)
            r = {"gap": {p: G[p][0] for p in PARTS}, "signed": {p: G[p][1] for p in PARTS}, "per side": {p: S[p][0] for p in PARTS},
                 "cuts": cuts(h)[0].tolist(), "flags": [], "broken": []}
            for p in PARTS:
                g, sg = G[p]
                if g is None:
                    continue
                way = "thinner" if sg < 0 else "fuller"
                if K["marks"][h][p] is not None and g > K["marks"][h][p]:
                    r["flags"].append(f"{p} {g:.1f} mm {way} (mark {K['marks'][h][p]:.1f})")
                if g > BR[p]:
                    r["broken"].append(f"{p} {g:.1f} mm {way} (broken mark {BR[p]:.1f})")
            R[h] = r
            if r["flags"]:
                flags[h] = r["flags"]
            if r["broken"]:
                broken[h] = r["broken"]
        out[lab] = R
        out[lab + "/summary"] = summary(R, PARTS, "gap")
        print(f"{lab}: gap median per part (mm), broken heads")
        for p in PARTS:
            v = [R[h]["gap"][p] for h in R if R[h]["gap"][p] is not None]
            print(f"  {p:38s} {np.median(v):5.2f}  {out[lab + '/summary'][p]['broken']}")
        report(lab, R, flags, broken)
    if os.environ.get("OUT"):
        json.dump(out, open(os.environ["OUT"], "w"))


if __name__ == "__main__":
    main()

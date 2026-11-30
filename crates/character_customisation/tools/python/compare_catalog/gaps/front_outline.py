"""The front outline of the lower face, per side: how far our face reaches out to the left and to the right, from the nose's base to the
chin, against KOTOR's (David's fault b on Female B4, 2026-11-27: "the area at the same level as the lips is way less full in ours").

What a person sees when it fails: from the front, our cheeks and jaw beside the mouth are narrower or wider than KOTOR's, so the lower face
looks thinner or fuller.

It reads jaw_neck.py's outlines (the reach to the left and to the right at each height every 1 mm, sampled every 1 mm in the world's
orientation, both heads without ears), side by side, never averaged: a face can be full on one side and thin on the other, and the head
frame's 1.5 degree turn moves the two sides in opposite ways in the head frame. Parts, cut at KOTOR's own landmarks (kotor_prep.py):
- "beside the upper lip": from the nose's base to the line between the lips;
- "beside the lower lip and chin": from the line between the lips to 8 mm over the chin's bottom.
The gap of a part on a side is the mean |our reach - KOTOR's| over its heights. Marks (marks.py): "off" is the gap from that KOTOR head to its
nearest other KOTOR head on the same side and part (at least 1 mm); "broken" is the median gap between any two KOTOR heads there.
KOTOR's noise is its left reach against its right reach.

Why reading 78 (skull_measure.py's six planes) missed Female B4: its mouth plane is one level slice at the line between the lips, and on
Female B4 our outline crosses KOTOR's exactly there. The gap lies 5 to 20 mm above the line on her right and 10 to 25 mm under it on her
left. One slice cannot see a band.

Usage: python -I front_outline.py <label=build dir> ...   env OUT (json), PROOF=1"""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from jaw_neck import *

PARTS = ["beside the upper lip", "beside the lower lip and chin"]
SIDES = ["left", "right"]


def bands(h):
    L = json.load(open(need(os.path.join(CAT, "_kotor", f"{h}.json"))))["mm"]
    nb, line = L["nose base"][1], L["lip line"][1]
    cb = L["chin bottom"][1] if L.get("chin bottom") else line - 45
    return {"beside the upper lip": (line, nb), "beside the lower lip and chin": (cb + 8, line)}


def gap(a, b, lo, hi):
    m = (YS >= lo) & (YS <= hi)
    d = np.array(a, float)[m] - np.array(b, float)[m]
    d = d[~np.isnan(d)]
    return (float(np.abs(d).mean()), float(d.mean())) if len(d) >= 5 else (None, None)


def kotor_marks(K, names):
    f = os.path.join(CAT, "_kotor", "front_outline_kotor.json")
    if os.path.exists(f):
        return json.load(open(f))
    B = {h: bands(h) for h in names}
    marks, noise, pairs = {}, {}, {p: [] for p in PARTS}
    for h in names:
        marks[h], noise[h] = {}, {}
        for p in PARTS:
            lo, hi = B[h][p]
            noise[h][p] = gap(K[h]["left"], K[h]["right"], lo, hi)[0]
            for s in SIDES:
                v = [gap(K[h][s], K[o][s], lo, hi)[0] for o in names if o != h]
                v = [x for x in v if x is not None]
                pairs[p] += v
                marks[h][f"{s}/{p}"] = max(1.0, min(v)) if v else None
    out = {"marks": marks, "noise": noise, "broken": broken_marks(pairs)}
    json.dump(out, open(f, "w"))
    return out


def main():
    names = heads()
    K = kotor_side(names)["outlines"]
    M = kotor_marks(K, names)
    BR = M["broken"]
    if os.environ.get("PROOF"):
        for p in PARTS:
            nz = [M["noise"][h][p] for h in names if M["noise"][h][p] is not None]
            mk = [M["marks"][h][f"{s}/{p}"] for h in names for s in SIDES if M["marks"][h][f"{s}/{p}"] is not None]
            print(f"{p}: KOTOR's left against its right, median {np.median(nz):.2f} mm (90th percentile {np.percentile(nz, 90):.2f}); "
                  f"off mark median {np.median(mk):.2f} mm; broken mark {BR[p]:.2f} mm")
    out = {"kotor_mark": M["marks"], "broken_mark": BR}
    for arg in sys.argv[1:]:
        lab, d = arg.split("=", 1)
        from multiprocessing import Pool
        with Pool(8) as pool:
            O = dict(zip(names, pool.starmap(build_one, [(d, h) for h in names])))
        R, flags, broken = {}, {}, {}
        for h in names:
            B = bands(h)
            r = {"gap": {}, "signed": {}, "flags": [], "broken": []}
            for p in PARTS:
                lo, hi = B[p]
                for s in SIDES:
                    g, sg = gap(O[h][s], K[h][s], lo, hi)
                    k = f"{s}/{p}"
                    r["gap"][k], r["signed"][k] = g, sg
                    if g is None:
                        continue
                    way = "narrower" if sg < 0 else "wider"
                    if M["marks"][h][k] is not None and g > M["marks"][h][k]:
                        r["flags"].append(f"{k} {g:.1f} mm {way} (mark {M['marks'][h][k]:.1f})")
                    if g > BR[p]:
                        r["broken"].append(f"{k} {g:.1f} mm {way} (broken mark {BR[p]:.1f})")
            R[h] = r
            if r["flags"]:
                flags[h] = r["flags"]
            if r["broken"]:
                broken[h] = r["broken"]
        out[lab] = R
        keys = [f"{s}/{p}" for p in PARTS for s in SIDES]
        out[lab + "/summary"] = summary(R, keys, "gap")
        print(f"{lab}:")
        for k in keys:
            v = [R[h]["gap"][k] for h in R if R[h]["gap"][k] is not None]
            print(f"  {k:40s} gap median {np.median(v):.2f} mm")
        report(lab, R, flags, broken)
    if os.environ.get("OUT"):
        json.dump(out, open(os.environ["OUT"], "w"))


if __name__ == "__main__":
    main()

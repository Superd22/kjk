"""The back of the head seen from above, at the ears' height and below, in level slices (registry gap 2).

What a person sees when it fails: from above or from behind, the back of our head behind the ears, the back of the skull low down, or the
nape is wider, narrower, flatter or rounder than KOTOR's.

skull_measure.py's slices from above stop in front of the ear's root, and skull2_measure.py's outline from above reads only skin over the
ears. These slices go round the back. The skin is sampled every 1 mm, in the world's orientation (the head frame is turned about 1.5 degrees
against it, which would move the back of the head one way on the left and the other way on the right). At each height, the points within
1.5 mm of it are projected on the level plane. From a centre 70 mm behind the eyes, the outermost point in each 3-degree bin of angle is the
outline's radius there; angles run from straight ahead (0) round the side (90) to straight behind (180), on each side.
Heights (mm over the eyes): 20 (over the ears), 0 (the eyes' line), -20 (the middle of the ear), -40 (the ear's bottom), -60 (the mouth),
-85 (the top of the neck behind the jaw) and -105 (the neck).
Parts per height: "behind the ear" (75 to 125 degrees, both sides) and "back" (125 to 180, both sides). "Behind the ear" is read only at
-60 and -85 mm: from 20 down to -40 mm it lies on the reference's closed ear area, and at -105 mm on the neck's end, where KOTOR's left and
right differ by more than one KOTOR head differs from its nearest other head (gap 4 reads the skin round the ear).

The ears are out of both heads. KOTOR's surface is its reference with the ear area closed (makehuman_test/skull2/ref_ears) on the heads whose
skull shows, and its bald reference on the heads with hair or a cap (skull_lib.bald). Ours has the ear flaps hidden (skull_solve_masks.FLAPS).
An angle whose KOTOR point lies on the reference's filled skin is read with 4 mm of allowance (skull_report.py's rule).
The gap of a part is the mean |our radius - KOTOR's|. Its mark for a head is the gap from that KOTOR head to its nearest other KOTOR head there
(at least 1 mm). KOTOR's noise is its left side against its right side. A part is also read against a "broken" mark (marks.py): the median
gap between any two KOTOR heads.

Usage: python -I back_slices.py <label=build dir> ...   env OUT (json), PROOF=1
KOTOR's slices and marks are cached in <catalog>/_kotor/back_slices_kotor.json."""
import json, os, sys
WT = os.path.join(os.path.dirname(os.path.abspath(__file__)).split("/.claude/worktrees/")[0], ".claude", "worktrees")
sys.path.insert(0, os.environ.get("SKULL_DIR") or os.path.join(WT, "mh-skull-2", "crates/character_customisation/tools/python/makehuman_test"))
from skull_lib import *
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from marks import broken_marks, summary, report

CAT = os.path.join(DATA, "catalog")
HEIGHTS = [20, 0, -20, -40, -60, -85, -105]
STEP = 3.0
ANG = np.arange(0, 181, STEP)
CZ = -70.0
PARTS = {"behind the ear": (75, 125), "back": (125, 181)}
FILL_MM = 4.0


def read(v, t, filled=None):
    p, which = sample(v, t, 1.0)
    p = p @ FR
    fl = np.zeros(len(p), bool) if filled is None else filled[t[which]].any(1)
    out = {}
    for y in HEIGHTS:
        m = np.abs(p[:, 1] - y) <= 1.5
        q, f = p[m], fl[m]
        x, z = q[:, 0], q[:, 2] - CZ
        ang = np.degrees(np.arctan2(np.abs(x), z))
        r = np.hypot(x, z)
        for side, sm in (("left", x > 0), ("right", x < 0)):
            rr = np.full(len(ANG), np.nan); ff = np.zeros(len(ANG), bool)
            for i, a0 in enumerate(ANG):
                k = sm & (np.abs(ang - a0) <= STEP / 2)
                if k.any():
                    j = np.argmax(np.where(k, r, -1))
                    rr[i], ff[i] = r[j], f[j]
            out[f"{y}/{side}"] = {"r": rr.tolist(), "filled": ff.tolist()}
    return out


def kotor_one(h):
    ref, real = bald(h)
    T = merged_tris()
    hid = u8("hidden").astype(bool)
    if ref is None:
        raise SystemExit(f"no reference for {h}")
    return read(ref, T[~hid[T].any(1)], ~real)


def build_one(src, h):
    from skull_solve_masks import FLAPS
    T = merged_tris()
    hid = u8("hidden").astype(bool)
    for ring, inner in FLAPS:
        hid[inner] = True
    return read(build(src, h), T[~hid[T].any(1)])


def gap(a, b, y, part, fill=None, sides=("left", "right")):
    lo, hi = PARTS[part]
    m = (ANG >= lo) & (ANG < hi)
    d = []
    for s in sides:
        ra, rb = np.array(a[f"{y}/{s}"]["r"], float)[m], np.array(b[f"{y}/{s}"]["r"], float)[m]
        dd = np.abs(ra - rb)
        if fill is not None:
            dd = np.where(np.array(fill[f"{y}/{s}"]["filled"])[m], np.maximum(0, dd - FILL_MM), dd)
        d.append(dd)
    d = np.concatenate(d); d = d[~np.isnan(d)]
    return float(d.mean()) if len(d) >= 5 else None


def kotor_side(names):
    f = os.path.join(CAT, "_kotor", "back_slices_kotor.json")
    if os.path.exists(f):
        return json.load(open(f))
    from multiprocessing import Pool
    with Pool(8) as pool:
        K = dict(zip(names, pool.map(kotor_one, names)))
    marks, noise, raw, pairs = {}, {}, {}, {}
    for h in names:
        marks[h], noise[h], raw[h] = {}, {}, {}
        for y in HEIGHTS:
            for pt in PARTS:
                g = [x for x in (gap(K[h], K[o], y, pt) for o in names if o != h) if x is not None]
                raw[h][f"{y}/{pt}"] = min(g) if g else None
                pairs.setdefault(f"{y}/{pt}", []).extend(g)
                marks[h][f"{y}/{pt}"] = max(1.0, min(g)) if g else None
                lo, hi = PARTS[pt]; m = (ANG >= lo) & (ANG < hi)
                dd = np.abs(np.array(K[h][f"{y}/left"]["r"], float)[m] - np.array(K[h][f"{y}/right"]["r"], float)[m])
                dd = dd[~np.isnan(dd)]
                noise[h][f"{y}/{pt}"] = float(dd.mean()) if len(dd) >= 5 else None
    out = {"slices": K, "marks": marks, "noise": noise, "raw": raw, "pairs": pairs}
    json.dump(out, open(f, "w"))
    return out


def main():
    names = heads()
    K = kotor_side(names)
    KS, MK = K["slices"], K["marks"]
    BR = broken_marks(K["pairs"])
    name = lambda k: f"{k.split('/')[1]} at {k.split('/')[0]} mm"
    keys = [f"{y}/{pt}" for y in HEIGHTS for pt in PARTS if pt == "back" or y in (-60, -85)]
    if os.environ.get("PROOF"):
        print("KOTOR's noise (left side against right side) and its mark (nearest other KOTOR head), median mm:")
        for k in keys:
            nz = [K["noise"][h][k] for h in names if K["noise"][h].get(k) is not None]
            mk = [MK[h][k] for h in names if MK[h].get(k) is not None]
            print(f"  {k:24s} noise {np.median(nz):.2f}   mark {np.median(mk):.2f}")
    out = {}
    from multiprocessing import Pool
    for arg in sys.argv[1:]:
        lab, d = arg.split("=", 1)
        with Pool(8) as pool:
            B = dict(zip(names, pool.starmap(build_one, [(d, h) for h in names])))
        R, flags, broken = {}, {}, {}
        for h in names:
            r = {k: gap(B[h], KS[h], int(k.split("/")[0]), k.split("/")[1], KS[h]) for k in keys}
            why = [f"{name(k)} {g:.1f} mm (mark {MK[h][k]:.1f})" for k, g in r.items() if g is not None and MK[h].get(k) and g > MK[h][k]]
            bad = [f"{name(k)} {g:.1f} mm (broken mark {BR[k]:.1f})" for k, g in r.items() if g is not None and BR.get(k) and g > BR[k]]
            R[h] = {"gap": r, "flags": why, "broken": bad}
            if why:
                flags[h] = why
            if bad:
                broken[h] = bad
        out[lab] = R
        out[lab + "/summary"] = summary(R, keys, "gap", name)
        print(f"{lab}:")
        for k in keys:
            v = [R[h]["gap"][k] for h in names if R[h]["gap"].get(k) is not None]
            print(f"  {k:24s} gap median {np.median(v):.2f} mm, {sum(1 for h in names if R[h]['gap'].get(k) and MK[h].get(k) and R[h]['gap'][k] > MK[h][k])} heads over their mark")
        report(lab, R, flags, broken)
    if os.environ.get("OUT"):
        json.dump(out, open(os.environ["OUT"], "w"))


if __name__ == "__main__":
    main()

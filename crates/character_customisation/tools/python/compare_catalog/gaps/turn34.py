"""The head's outline seen from three quarters, in front and behind, and with it the skull's turn from its side into its back (registry
gaps 1 and 8).

What a person sees when it fails: turned three quarters, our skull's outline bulges or falls in where KOTOR's turns from the side of the head
into its back, or its top or its nape sits elsewhere.

skull2_measure.py's silhouette method (mh-skull-2), turned. The skin is sampled every 1 mm, turned so the camera looks at the head from
45 degrees off the front, from the head's left and from its right, in the world's orientation
(the head frame is turned about 1.5 degrees against it), and projected on the picture's plane. (An outline seen from 45 degrees
off the back is the mirror of the one seen from 45 degrees off the front on the other side, so the back three-quarter views add nothing.)
From a centre 70 mm behind the eyes and 20 mm over them, the outermost point in each 2-degree bin of angle is the outline's radius there.
Angles run from straight up (0) toward the back of the head (+) and toward the face (-), -150 to 150 degrees. Only skin above 110 mm under
the eyes counts. The ears are kept out as in skull2_measure's front view: angles whose outermost point lies at the ears' heights (50 mm
under to 25 mm over the eyes) and more than 45 mm off the middle are not read.

Parts, the same on each view: "top" (within 30 degrees of straight up), "turn to the back" (30 to 100 toward the back: the corner where the
side of the skull turns into its back), "nape" (100 to 150 toward the back), "face side" (30 to 150 toward the face).
KOTOR's surface is its bald reference on the 28 heads with one (skull_lib.bald). An angle whose KOTOR point lies on the reference's filled
skull is read with 4 mm of allowance, the fill's own uncertainty (skull_report.py's rule).
The gap of a part is the mean |our radius - KOTOR's| over its angles. Its mark for a head is the gap from that KOTOR head to its nearest other
KOTOR head over the same part (at least 1 mm): a build fails a part when it looks more like another head than its own there. KOTOR's noise is
its left view against its right view. A part is also read against a "broken" mark (marks.py): the median gap between any two KOTOR heads.

Usage: python -I turn34.py <label=build dir> ...   env OUT (json), PROOF=1 (prints the proof on KOTOR)
KOTOR's outlines and marks are cached in <catalog>/_kotor/turn34_kotor.json."""
import json, os, sys
WT = os.path.join(os.path.dirname(os.path.abspath(__file__)).split("/.claude/worktrees/")[0], ".claude", "worktrees")
sys.path.insert(0, os.environ.get("SKULL_DIR") or os.path.join(WT, "mh-skull-2", "crates/character_customisation/tools/python/makehuman_test"))
from skull_lib import *
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from marks import broken_marks, summary, report

CAT = os.path.join(DATA, "catalog")
STEP = 2.0
ANG = np.arange(-150, 151, STEP)
CENTRE = np.array([0.0, 20.0, -70.0])
VIEWS = {"left": 45, "right": -45}
PARTS = {"top": (-30, 30), "turn to the back": (30, 100), "nape": (100, 151), "face side": (-151, -30)}
FILL_MM = 4.0


def outline(p, fl, yaw):
    """The outline's radius per angle from a camera turned yaw degrees round the head (positive toward the head's left), and whether each
    outermost point lies on a filled skull."""
    a = np.radians(yaw)
    cam = np.array([np.sin(a), 0, np.cos(a)])
    right = np.array([np.cos(a), 0, -np.sin(a)])
    k = p[:, 1] > -110
    q, f, src = p[k], fl[k], p[k]
    d = q - CENTRE
    u, v = d @ right, d[:, 1]
    # the angle grows toward the back of the head: the back lies on the picture's right when the camera is on the head's right side
    back = -1.0 if np.dot(right, [0, 0, -1]) < 0 else 1.0
    ang = np.degrees(np.arctan2(back * u, v))
    r = np.hypot(u, v)
    out = np.full(len(ANG), np.nan); ofl = np.zeros(len(ANG), bool)
    for i, a0 in enumerate(ANG):
        m = np.abs(ang - a0) <= STEP / 2
        if m.any():
            j = np.argmax(np.where(m, r, -1))
            if -50 < src[j, 1] < 25 and abs(src[j, 0]) > 45:
                continue
            out[i], ofl[i] = r[j], f[j]
    return out, ofl


def read(v, t, filled=None):
    p, which = sample(v, t, 1.0)
    # the head frame is turned about 1.5 degrees round the vertical against the world, where KOTOR's heads are symmetric; seen from three
    # quarters that turn moves the back of the skull 2 to 3 mm, one way on the left view and the other way on the right, so the outline is
    # read in the world's orientation
    p = p @ FR
    fl = np.zeros(len(p), bool) if filled is None else filled[t[which]].any(1)
    res = {}
    for name, yaw in VIEWS.items():
        r, f = outline(p, fl, yaw)
        res[name] = {"r": r.tolist(), "filled": f.tolist()}
    return res


def kotor_one(h):
    ref, real = bald(h)
    if ref is not None:
        T = merged_tris()
        hid = u8("hidden").astype(bool)
        return read(ref, T[~hid[T].any(1)], ~real)
    return read(*kotor(h))


def build_one(src, h):
    T = merged_tris()
    hid = u8("hidden").astype(bool)
    return read(build(src, h), T[~hid[T].any(1)])


def gap(a, b, view, part, fill=None):
    lo, hi = PARTS[part]
    m = (ANG >= lo) & (ANG < hi)
    ra, rb = np.array(a[view]["r"], float)[m], np.array(b[view]["r"], float)[m]
    d = np.abs(ra - rb)
    if fill is not None:
        d = np.where(np.array(fill[view]["filled"])[m], np.maximum(0, d - FILL_MM), d)
    d = d[~np.isnan(d)]
    return float(d.mean()) if len(d) >= 5 else None


def kotor_side(names):
    f = os.path.join(CAT, "_kotor", "turn34_kotor.json")
    if os.path.exists(f):
        return json.load(open(f))
    from multiprocessing import Pool
    with Pool(8) as pool:
        K = dict(zip(names, pool.map(kotor_one, names)))
    marks, noise, raw, pairs = {}, {}, {}, {}
    for h in names:
        marks[h], raw[h] = {}, {}
        for vw in VIEWS:
            for pt in PARTS:
                g = [gap(K[h], K[o], vw, pt) for o in names if o != h]
                g = [x for x in g if x is not None]
                raw[h][f"{vw}/{pt}"] = min(g) if g else None
                pairs.setdefault(f"{vw}/{pt}", []).extend(g)
                marks[h][f"{vw}/{pt}"] = max(1.0, min(g)) if g else None
        # the left view against the right view: the same angles, read on the other side
        noise[h] = {pt: gap({"v": K[h]["left"]}, {"v": K[h]["right"]}, "v", pt) for pt in PARTS}
    out = {"outlines": K, "marks": marks, "noise": noise, "raw": raw, "pairs": pairs}
    json.dump(out, open(f, "w"))
    return out


def main():
    names = heads()
    K = kotor_side(names)
    KO, MK = K["outlines"], K["marks"]
    BR = broken_marks(K["pairs"])
    if os.environ.get("PROOF"):
        print("KOTOR's noise (left against right) and its mark (nearest other KOTOR head), median mm:")
        for pt in PARTS:
            nz = [K["noise"][h][pt] for h in names if K["noise"][h].get(pt) is not None]
            mk = [MK[h][f"left/{pt}"] for h in names if MK[h].get(f"left/{pt}") is not None]
            print(f"  {pt:18s} noise {np.median(nz):.2f}   mark {np.median(mk):.2f}")
    out = {}
    from multiprocessing import Pool
    for arg in sys.argv[1:]:
        lab, d = arg.split("=", 1)
        with Pool(8) as pool:
            B = dict(zip(names, pool.starmap(build_one, [(d, h) for h in names])))
        R, flags, own, broken = {}, {}, 0, {}
        for h in names:
            r = {}
            for vw in VIEWS:
                for pt in PARTS:
                    r[f"{vw}/{pt}"] = gap(B[h], KO[h], vw, pt, KO[h])
            why = [f"{k} {g:.1f} mm (mark {MK[h][k]:.1f})" for k, g in r.items() if g is not None and MK[h].get(k) and g > MK[h][k]]
            bad = [f"{k} {g:.1f} mm (broken mark {BR[k]:.1f})" for k, g in r.items() if g is not None and BR.get(k) and g > BR[k]]
            R[h] = {"gap": r, "flags": why, "broken": bad}
            if why:
                flags[h] = why
            if bad:
                broken[h] = bad
            # identity: is our outline nearest its own KOTOR head over every view and part?
            tot = lambda o: np.nansum([gap(B[h], KO[o], vw, pt) or np.nan for vw in VIEWS for pt in PARTS])
            own += int(min(names, key=tot) == h)
        out[lab] = R
        out[lab + "/summary"] = summary(R, [f"{vw}/{pt}" for vw in VIEWS for pt in PARTS], "gap")
        print(f"{lab}: our outline is nearest its own KOTOR head on {own} of {len(names)} heads")
        for pt in PARTS:
            v = [R[h]["gap"][f"{vw}/{pt}"] for h in names for vw in VIEWS if R[h]["gap"].get(f"{vw}/{pt}") is not None]
            n = sum(1 for h in names if any(w.split(" ")[0:1] and f"/{pt} " in w for w in R[h]["flags"]))
            print(f"  {pt:18s} gap median {np.median(v):.2f} mm, {n} heads over their mark on some view")
        report(lab, R, flags, broken)
    if os.environ.get("OUT"):
        json.dump(out, open(os.environ["OUT"], "w"))


if __name__ == "__main__":
    main()

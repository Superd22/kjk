"""The jaw's corner into the neck, seen from the front, and the neck's thickness seen from the side (registry gaps 5 and 7, and the
Sith apprentice's U-shaped jaw of gap 9).

What a person sees when it fails: from the front, our jaw is a U where KOTOR's is square, or its corners sit higher, lower, wider or
narrower, or turn into the neck more softly; from the side, our neck is thicker or thinner than KOTOR's.

Both heads are read without ears: KOTOR's reference with the ear area closed (makehuman_test/skull2/ref_ears) or its bald reference
(skull_lib.bald), and our build with the ear flaps hidden (skull_solve_masks.FLAPS). The skin is sampled every 1 mm in the world's
orientation (the head frame is turned about 1.5 degrees against it).
- The front outline: at each height every 1 mm, from KOTOR's line between the lips down to 125 mm under the eyes, half the head's width
  (the mean of its reach to the left and to the right). Lower down KOTOR's mesh ends and ours flares into the shoulders, so neither is read.
  The reference's filled skin counts, since it closes the ear area smoothly.
- The jaw's corner on that outline: the height between 60 and 117 mm under the eyes where the outline bends most toward the middle (the
  largest change of slope over 8 mm above and below), with the outline's half-width there, and the angle between the outline over it (the
  jaw's side) and under it (the neck's side).
- The neck from the side: at 100 and 110 mm under the eyes, the depth from the front-most skin (in front of 40 mm behind the eyes) to the
  back-most (behind 60 mm behind the eyes) within 5 mm of the middle, where both exist (KOTOR's mesh ends higher at the back on some heads).
Readings and marks, per head:
- "jaw from the front" (not flagged): the mean |half-width gap| from the line between the lips to 117 mm under the eyes, against the gap from
  that KOTOR head to its nearest other KOTOR head there (at least 1 mm). It failed its proof: KOTOR's left against its right (1.14 mm) is
  more than one KOTOR head against its nearest other (1.00 mm), so it is printed, not flagged.
- "jaw corner" (not flagged, CORNER=1 shows it): the corner's height and half-width, ours minus KOTOR's, against 3 mm; and its angle,
  against KOTOR's spread. It failed its proof: KOTOR's corner seen from the front is nearly straight (173 degrees at the median) and its
  height spreads over the whole window, so it is printed, not flagged.
- "neck from the front" (not flagged): the mean |half-width gap| under the corner. It failed its proof (KOTOR's left against its right,
  1.31 mm, is more than one KOTOR head against its nearest other, 1.00 mm).
- "neck from the side" (flagged): the mean |depth gap| over the two heights, against the gap from that KOTOR head to its nearest other
  KOTOR head (at least 1 mm). Proven on the Sith apprentice, whose nape skull2_measure.py reads 8.5 mm inside KOTOR's: our neck reads 20 mm
  thinner than KOTOR's from the side.
KOTOR's noise is its reach to the left against its reach to the right.

Usage: python -I jaw_neck.py <label=build dir> ...   env OUT (json), PROOF=1
KOTOR's outlines and marks are cached in <catalog>/_kotor/jaw_neck_kotor.json."""
import json, os, sys
WT = os.path.join(os.path.dirname(os.path.abspath(__file__)).split("/.claude/worktrees/")[0], ".claude", "worktrees")
sys.path.insert(0, os.environ.get("SKULL_DIR") or os.path.join(WT, "mh-skull-2", "crates/character_customisation/tools/python/makehuman_test"))
from skull_lib import *
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from marks import broken_marks, summary, report

CAT = os.path.join(DATA, "catalog")
YS = np.arange(-125.0, 1.0, 1.0)
NECK_YS = [-100.0, -110.0]
PLACE_MM = 3.0


def read(v, t, filled=None):
    p, which = sample(v, t, 1.0)
    p = p @ FR
    k = np.round(p[:, 1] - YS[0]).astype(int)
    ok = (k >= 0) & (k < len(YS))
    left = np.full(len(YS), np.nan); right = np.full(len(YS), np.nan)
    np.fmax.at(left, k[ok], p[ok, 0])
    np.fmax.at(right, k[ok], -p[ok, 0])
    depth = []
    for y in NECK_YS:
        m = (np.abs(p[:, 1] - y) <= 1.0) & (np.abs(p[:, 0]) < 5)
        front, back = m & (p[:, 2] > -40), m & (p[:, 2] < -60)
        depth.append(float(p[front, 2].max() - p[back, 2].min()) if front.sum() > 3 and back.sum() > 3 else None)
    return {"left": left.tolist(), "right": right.tolist(), "depth": depth}


def corner(w):
    """The jaw's corner on a half-width outline: its height, its half-width and the angle there (degrees)."""
    best = None
    for i, y in enumerate(YS):
        if not (-117 <= y <= -60) or i < 8 or i + 8 >= len(YS):
            continue
        a, b, c = w[i - 8], w[i], w[i + 8]
        if np.isnan([a, b, c]).any():
            continue
        # slope over and under (width per height, positive: widening upward); the corner is where the outline bends most toward the middle
        up, down = (c - b) / 8, (b - a) / 8
        bend = down - up
        if best is None or bend > best[0]:
            # the angle between the jaw's side over the corner and the neck's side under it, 180 for a straight outline
            best = (bend, float(y), float(b), float(180 - np.degrees(abs(np.arctan(down) - np.arctan(up)))))
    return None if best is None else {"height": best[1], "width": best[2], "angle": best[3]}


def kotor_one(h):
    ref, real = bald(h)
    T = merged_tris()
    hid = u8("hidden").astype(bool)
    return read(ref, T[~hid[T].any(1)], ~real)


def build_one(src, h):
    from skull_solve_masks import FLAPS
    T = merged_tris()
    hid = u8("hidden").astype(bool)
    for ring, inner in FLAPS:
        hid[inner] = True
    return read(build(src, h), T[~hid[T].any(1)])


def half(r):
    return np.nanmean([np.array(r["left"], float), np.array(r["right"], float)], 0)


def mgap(a, b, lo, hi):
    m = (YS >= lo) & (YS <= hi)
    d = np.abs(a[m] - b[m]); d = d[~np.isnan(d)]
    return float(d.mean()) if len(d) >= 5 else None


def dgap(a, b):
    d = [abs(x - y) for x, y in zip(a, b) if x is not None and y is not None]
    return float(np.mean(d)) if d else None


def windows(h, kc):
    line = json.load(open(need(os.path.join(CAT, "_kotor", f"{h}.json"))))["mm"]["lip line"][1]
    return (-117.0, line), (YS[0], kc["height"] - 10)


def kotor_side(names):
    f = os.path.join(CAT, "_kotor", "jaw_neck_kotor.json")
    if os.path.exists(f):
        return json.load(open(f))
    from multiprocessing import Pool
    with Pool(8) as pool:
        K = dict(zip(names, pool.map(kotor_one, names)))
    W = {h: half(K[h]) for h in names}
    C = {h: corner(W[h]) for h in names}
    marks, noise, raw, pairs = {}, {}, {}, {"neck from the side": []}
    for h in names:
        (jlo, jhi), (nlo, nhi) = windows(h, C[h])
        others = [o for o in names if o != h]
        def near(fn):
            v = [x for x in (fn(o) for o in others) if x is not None]
            return min(v) if v else None
        g = lambda fn: (lambda m: None if m is None else max(1.0, m))(near(fn))
        raw[h] = {"neck from the side": near(lambda o: dgap(K[h]["depth"], K[o]["depth"]))}
        pairs["neck from the side"] += [dgap(K[h]["depth"], K[o]["depth"]) for o in others]
        marks[h] = {"jaw from the front": g(lambda o: mgap(W[h], W[o], jlo, jhi)), "neck from the front": g(lambda o: mgap(W[h], W[o], nlo, nhi)),
                    "neck from the side": g(lambda o: dgap(K[h]["depth"], K[o]["depth"]))}
        L, R = np.array(K[h]["left"], float), np.array(K[h]["right"], float)
        noise[h] = {"jaw from the front": mgap(L, R, jlo, jhi), "neck from the front": mgap(L, R, nlo, nhi)}
    ang = np.median([abs(C[a]["angle"] - C[b]["angle"]) for a in names for b in names if a < b])
    out = {"outlines": K, "corners": C, "marks": marks, "noise": noise, "raw": raw, "pairs": pairs, "angle_mark": float(max(10.0, ang))}
    json.dump(out, open(f, "w"))
    return out


def main():
    names = heads()
    K = kotor_side(names)
    C, MK = K["corners"], K["marks"]
    BR = broken_marks(K["pairs"])
    if os.environ.get("PROOF"):
        print("KOTOR's noise (reach to the left against reach to the right) and its mark (nearest other KOTOR head), median mm:")
        for p in ("jaw from the front", "neck from the front"):
            print(f"  {p:22s} noise {np.median([K['noise'][h][p] for h in names if K['noise'][h][p] is not None]):.2f}   mark {np.median([MK[h][p] for h in names if MK[h][p] is not None]):.2f}")
        print(f"  neck from the side     mark {np.median([MK[h]['neck from the side'] for h in names]):.2f}")
        hs = np.array([C[h]["height"] for h in names]); ws = np.array([C[h]["width"] for h in names]); an = np.array([C[h]["angle"] for h in names])
        print(f"  KOTOR's jaw corner: height {np.median(hs):.0f} mm ({hs.min():.0f} to {hs.max():.0f}), half-width {np.median(ws):.0f} mm ({ws.min():.0f} to {ws.max():.0f}), angle {np.median(an):.0f} degrees ({an.min():.0f} to {an.max():.0f}); angle mark {K['angle_mark']:.0f}")
    out = {}
    from multiprocessing import Pool
    for arg in sys.argv[1:]:
        lab, d = arg.split("=", 1)
        with Pool(8) as pool:
            B = dict(zip(names, pool.starmap(build_one, [(d, h) for h in names])))
        R, flags, broken = {}, {}, {}
        for h in names:
            wk, wo = half(K["outlines"][h]), half(B[h])
            co = corner(wo)
            (jlo, jhi), (nlo, nhi) = windows(h, C[h])
            r = {"gap_parts": {}, "jaw from the front": mgap(wo, wk, jlo, jhi), "neck from the front": mgap(wo, wk, nlo, nhi),
                 "neck from the side": dgap(B[h]["depth"], K["outlines"][h]["depth"]), "corner": co,
                 "neck depth": [None if a is None or b is None else a - b for a, b in zip(B[h]["depth"], K["outlines"][h]["depth"])]}
            why = [f"{p} {r[p]:.1f} mm (mark {MK[h][p]:.1f})" for p in ("neck from the side",) if r[p] is not None and MK[h][p] is not None and r[p] > MK[h][p]]
            if co and os.environ.get("CORNER"):
                dh, dw, da = co["height"] - C[h]["height"], co["width"] - C[h]["width"], co["angle"] - C[h]["angle"]
                r["corner gap"] = {"height": dh, "width": dw, "angle": da}
                if abs(dh) > PLACE_MM: why.append(f"jaw corner {abs(dh):.0f} mm {'higher' if dh > 0 else 'lower'}")
                if abs(dw) > PLACE_MM: why.append(f"jaw corner {abs(dw):.0f} mm {'wider' if dw > 0 else 'narrower'} each side")
                if abs(da) > K["angle_mark"]: why.append(f"jaw corner {abs(da):.0f} degrees {'more open' if da > 0 else 'sharper'}")
            nd = [x for x in r["neck depth"] if x is not None]
            if nd and any(w.startswith("neck from the side") for w in why):
                why[[i for i, w in enumerate(why) if w.startswith("neck from the side")][0]] += f", ours {'thicker' if np.mean(nd) > 0 else 'thinner'}"
            p = "neck from the side"
            r["gap_parts"] = {p: r[p]}
            bad = [f"{p} {r[p]:.1f} mm (broken mark {BR[p]:.1f})" + (f", ours {'thicker' if np.mean(nd) > 0 else 'thinner'}" if nd else "")] if r[p] is not None and BR.get(p) and r[p] > BR[p] else []
            r["flags"], r["broken"] = why, bad
            R[h] = r
            if why:
                flags[h] = why
            if bad:
                broken[h] = bad
        out[lab] = R
        out[lab + "/summary"] = summary(R, ["neck from the side"], "gap_parts")
        print(f"{lab}:")
        for p in ("jaw from the front", "neck from the front", "neck from the side"):
            v = [R[h][p] for h in names if R[h][p] is not None]
            print(f"  {p:22s} gap median {np.median(v):.2f} mm, {sum(1 for h in names if any(w.startswith(p) for w in R[h]['flags']))} heads over their mark")
        cg = [R[h]["corner gap"] for h in names if R[h].get("corner gap")]
        print(f"  jaw corner, ours minus KOTOR's, medians: height {np.median([c['height'] for c in cg]):+.1f} mm, half-width {np.median([c['width'] for c in cg]):+.1f} mm, angle {np.median([c['angle'] for c in cg]):+.0f} degrees")
        report(lab, R, flags, broken)
    if os.environ.get("OUT"):
        json.dump(out, open(os.environ["OUT"], "w"))


if __name__ == "__main__":
    main()

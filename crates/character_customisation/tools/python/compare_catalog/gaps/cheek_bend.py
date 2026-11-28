"""The bend of the lower cheek's outline from the front: hollow or bulging (David on Female B4, 2026-11-27: seen from the front in clay, the
outline of her left lower cheek, from under the cheekbone down to the jaw's corner, bulges out on ours and curves in on KOTOR's).

What a person sees when it fails: from the front, the cheek under the cheekbone bulges outward where KOTOR's is hollow, or the reverse.

It reads a shape, not millimetres: a bulge and a hollow can lie only 2 to 4 mm apart, under KOTOR's spread between heads (readings 122 and
124 do not flag Female B4).

The front outline per side is the widest reach at each height every 1 mm, sampled every 1 mm in the world's orientation (the head frame is
turned about 1.5 degrees against it), over the skin in front of the ear's centre (behind it, the skull would stand in for the cheek), and at
the ear's heights over the skin 30 mm or more in front of it (the ear's root would stand in for the cheekbone). Both heads are read without
ears: KOTOR's ear-closed or bald reference, our build with its ear flaps hidden. The stretch is found on KOTOR's outline of the head, and our
head is read over the same heights, so both cover the same anatomy:
- the cheekbone is the widest point between 5 and 45 mm under the eyes;
- the jaw's corner is where the outline bends most toward the middle between 15 mm under the line between the lips and 5 mm over the chin's
  bottom (jaw_neck.corner's rule: the largest change of slope over 8 mm above and below).
The bend is the signed distance of the outline from the straight chord between those two points, square to the chord, as a share of the
chord's length: positive bulges outward (convex), negative is hollow (concave). "sag" is its mean over the stretch, "peak" its largest
value by size, and "at" where along the stretch the peak sits (0 at the cheekbone, 1 at the jaw's corner).

Our outlines mostly have no cheekbone peak: on 81 of 114 sides they keep widening up to the eyes. So each head's own widest point would put
our stretch on other anatomy than KOTOR's, which is why KOTOR's stretch is used for both.

Two other stretches were tried and dropped. Each head's own cheekbone and jaw corner put our stretch 15 mm higher than KOTOR's (above). The
true silhouette under the ear's bottom (its centre less 38 mm) starts below the hollow David points at, which lies just under the ear lobe:
there KOTOR is hollow on 107 of 114 sides and ours on 60, but Female B4 reads hollow on both heads. Measuring on the catalog's front
silhouette pictures failed too: the search for the ear's bottom landed on the chin on most male heads. The reading's answer for one head
depends on the stretch, so a head's flag should be checked in the proof picture.

Marks: KOTOR's noise is its left side against its right side. A side is flagged when its sag has the other sign than its KOTOR head's on the
same side while KOTOR's sag is beyond KOTOR's own left-right noise (the median), or when the sag gap is over KOTOR's 90th percentile of
that noise. Both count as broken, since a bulge where KOTOR is hollow is a visible change of shape.

The reading also gives the same stretch on the outline seen from three quarters (45 degrees toward each side, the far cheek's outline), at the heights
found from the front, for the report only.

Usage: python -I cheek_bend.py <label=build dir> ...   env OUT (json), PROOF=1"""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from jaw_neck import sample, FR, bald, build, merged_tris, u8, heads, need, CAT, np

YS = np.arange(-130.0, 11.0, 1.0)
EAR_BELOW = 38.0
SIDES = ["left", "right"]


def landmarks(h):
    L = json.load(open(need(os.path.join(CAT, "_kotor", f"{h}.json"))))["mm"]
    line = L["lip line"][1]
    cb = L["chin bottom"][1] if L.get("chin bottom") else line - 45
    return L["eyes"][1], line, cb, L["ear"][2], L["ear"][1]


def outline(p, h, yaw=0.0):
    """Per side, the outline's reach at each height (YS): straight from the front, or from a camera turned yaw degrees toward that side,
    where the reach is measured across the picture toward the far cheek."""
    e, line, cb, ear_z, ear_y = landmarks(h)
    # at the ear's heights the outline stops 30 mm in front of the ear's centre, so the ear's root does not stand in for the cheekbone;
    # under the ear's bottom (its centre less 38 mm) it reaches the ear's centre, where the jaw's corner lies
    q = p[(p[:, 2] > ear_z + 30) | ((p[:, 1] < ear_y - EAR_BELOW) & (p[:, 2] > ear_z))]
    out = {}
    for s, sg in (("left", 1.0), ("right", -1.0)):
        if yaw:
            # the camera stands yaw degrees toward the other side, so this side's cheek is the far outline
            a = np.radians(yaw) * -sg
            x = q[:, 0] * np.cos(a) + q[:, 2] * np.sin(a)
        else:
            x = q[:, 0]
        k = np.round(q[:, 1] - YS[0]).astype(int)
        ok = (k >= 0) & (k < len(YS))
        r = np.full(len(YS), -np.inf)
        np.maximum.at(r, k[ok], sg * x[ok])
        r[~np.isfinite(r)] = np.nan
        out[s] = r
    return out


def stretch(w, h):
    """The cheekbone's widest point and the jaw's corner on one side's outline: two (reach, height) indices."""
    e, line, cb, _, _ = landmarks(h)
    m = (YS <= e - 5) & (YS >= e - 45) & ~np.isnan(w)
    if not m.any():
        return None
    i0 = np.nonzero(m)[0][np.argmax(w[m])]
    best = None
    for i in range(8, len(YS) - 8):
        y = YS[i]
        if not (cb + 5 <= y <= line - 15) or np.isnan(w[[i - 8, i, i + 8]]).any():
            continue
        bend = (w[i] - w[i - 8]) / 8 - (w[i + 8] - w[i]) / 8
        if best is None or bend > best[0]:
            best = (bend, i)
    return None if best is None else (i0, best[1])


def bend(w, i0, i1):
    """The outline's signed distance from the chord between heights i1 (low) and i0 (high), as a share of the chord's length."""
    P0, P1 = np.array([w[i0], YS[i0]]), np.array([w[i1], YS[i1]])
    c = P0 - P1
    n = np.array([c[1], -c[0]]) / np.linalg.norm(c)
    if n[0] < 0:
        n = -n
    idx = np.arange(i1, i0 + 1)
    pts = np.c_[w[idx], YS[idx]]
    ok = ~np.isnan(pts[:, 0])
    if ok.sum() < 5:
        return None
    d = (pts[ok] - P1) @ n / np.linalg.norm(c)
    t = np.linspace(0, 1, len(idx))[ok][::-1]
    k = int(np.argmax(np.abs(d)))
    return {"sag": float(d.mean()), "peak": float(d[k]), "at": float(t[k]), "cheekbone": [float(P0[0]), float(P0[1])],
            "jaw corner": [float(P1[0]), float(P1[1])]}


def read(p, h, ref=None):
    """The bend per side from the front, and from three quarters at the same heights. ref: KOTOR's reading of the head, whose stretch
    (cheekbone and jaw corner heights) is used, so both heads are read over the same anatomy."""
    O = outline(p, h)
    out = {}
    for s in SIDES:
        own = stretch(O[s], h)
        st = tuple(ref[s]["i"]) if ref and ref.get(s) else own
        out[s] = None if st is None else bend(O[s], *st)
        if out[s]:
            out[s]["i"] = [int(st[0]), int(st[1])]

    T = outline(p, h, 45.0)
    for s in SIDES:
        if out[s]:
            out[s]["three quarters"] = bend(T[s], *out[s]["i"])
    out["outline"] = {s: np.where(np.isnan(O[s]), None, O[s]).tolist() for s in SIDES}
    return out


def kotor_one(h):
    ref, real = bald(h)
    T = merged_tris()
    hid = u8("hidden").astype(bool)
    return read(sample(ref, T[~hid[T].any(1)], 1.0)[0] @ FR, h)


def build_one(src, h, ref=None):
    from skull_solve_masks import FLAPS
    T = merged_tris()
    hid = u8("hidden").astype(bool)
    for ring, inner in FLAPS:
        hid[inner] = True
    return read(sample(build(src, h), T[~hid[T].any(1)], 1.0)[0] @ FR, h, ref)


def kotor_side(names):
    f = os.path.join(CAT, "_kotor", "cheek_bend_kotor.json")
    if os.path.exists(f):
        return json.load(open(f))
    from multiprocessing import Pool
    with Pool(8) as pool:
        K = dict(zip(names, pool.map(kotor_one, names)))
    noise = [abs(K[h]["left"]["sag"] - K[h]["right"]["sag"]) for h in names if K[h]["left"] and K[h]["right"]]
    out = {"bends": K, "noise median": float(np.median(noise)), "noise p90": float(np.percentile(noise, 90))}
    json.dump(out, open(f, "w"))
    return out


def main():
    names = heads()
    K = kotor_side(names)
    B, NM, N90 = K["bends"], K["noise median"], K["noise p90"]
    if os.environ.get("PROOF"):
        both = [h for h in names if B[h]["left"] and B[h]["right"]]
        same = sum(np.sign(B[h]["left"]["sag"]) == np.sign(B[h]["right"]["sag"]) for h in both)
        firm = [h for h in both if abs(B[h]["left"]["sag"]) > NM and abs(B[h]["right"]["sag"]) > NM]
        same_firm = sum(np.sign(B[h]["left"]["sag"]) == np.sign(B[h]["right"]["sag"]) for h in firm)
        sags = [B[h][s]["sag"] for h in both for s in SIDES]
        print(f"KOTOR: sag median {np.median(sags):+.4f}, from {min(sags):+.4f} to {max(sags):+.4f}; hollow on {sum(x < 0 for x in sags)} of {len(sags)} sides")
        print(f"KOTOR left against right: same sign on {same} of {len(both)} heads, {same_firm} of {len(firm)} where both sides are beyond the noise; "
              f"|left - right| median {NM:.4f}, 90th percentile {N90:.4f}")
    out = {"kotor": B, "noise median": NM, "noise p90": N90}
    for arg in sys.argv[1:]:
        lab, d = arg.split("=", 1)
        from multiprocessing import Pool
        with Pool(8) as pool:
            O = dict(zip(names, pool.starmap(build_one, [(d, h, B[h]) for h in names])))
        R, flags = {}, {}
        for h in names:
            r = {"flags": [], "broken": []}
            for s in SIDES:
                o, k = O[h][s], B[h][s]
                r[s] = o
                if not o or not k:
                    continue
                shape = lambda x: "bulging" if x > 0 else "hollow"
                if np.sign(o["sag"]) != np.sign(k["sag"]) and abs(k["sag"]) > NM:
                    r["flags"].append(f"{s} cheek {shape(o['sag'])} ({o['sag']:+.3f}) where KOTOR's is {shape(k['sag'])} ({k['sag']:+.3f})")
                elif abs(o["sag"] - k["sag"]) > N90:
                    r["flags"].append(f"{s} cheek sag {o['sag']:+.3f} against KOTOR's {k['sag']:+.3f} (mark {N90:.3f})")
            r["broken"] = list(r["flags"])
            R[h] = r
            if r["flags"]:
                flags[h] = r["flags"]
        out[lab] = R
        sags = [R[h][s]["sag"] for h in names for s in SIDES if R[h][s]]
        print(f"{lab}: sag median {np.median(sags):+.4f}; bulging on {sum(x > 0 for x in sags)} of {len(sags)} sides")
        print(f"  {len(flags)} heads flagged: " + "; ".join(f"{h} ({', '.join(w)})" for h, w in flags.items()))
        out[lab + "/flags"] = flags
    if os.environ.get("OUT"):
        json.dump(out, open(os.environ["OUT"], "w"))


if __name__ == "__main__":
    main()

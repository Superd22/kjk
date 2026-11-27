"""The side outline from the forehead to the neck, and the face's place from front to back and up and down (registry gap 6).

What a person sees when it fails: seen from the side, our face sits lower, higher, further back or further forward than KOTOR's, or one part of
the outline (the forehead, the brow and the top of the nose, the nose, the mouth, the chin, the front of the neck) has another shape.

The outline is the middle profile: the front-most skin at each height, every 0.5 mm, over a band 2.5 mm each side of the middle
(face_place.profile), from 200 mm under the eyes to 120 mm over them, in the head frame both heads share on the page (no line-up). It is read
on KOTOR's own mesh and on the page's build of our head. The parts are cut at KOTOR's own landmarks (kotor_prep.py): the forehead from 5 to
45 mm over the brow (left out on the 28 heads whose forehead KOTOR covers with hair or a cap), the brow and the top of the nose from the eyes to 5 mm over the brow, the nose from its base to the eyes, the mouth from
the fold over the chin to the nose's base, the chin from its bottom to that fold, and the neck's front from 8 mm under the chin's bottom to
5 mm over the lowest height KOTOR's mesh reaches there.

Readings, per head:
- place: the shift (up, forward) that lays our outline from the eyes to the chin's bottom best on KOTOR's (the median depth gap at each
  tried height shift, heights tried every 0.5 mm within 20 mm). Our face sits that much lower (negative up) or further back (negative
  forward). The mark is 3 mm either way.
- in place: the mean depth gap per part with no shift, which is what the side view shows.
- shape: the mean depth gap per part after the place shift. Every reading has two marks (marks.py): "off" (likeness) and "broken" (KOTOR's
  own spread). The place's broken mark is 5 mm (the skull work's rule), since
  KOTOR's own spread (6.5 mm) would pass male A6's face sitting 6 mm low, the case David saw. Its mark per part is the gap from the head's KOTOR to its nearest other KOTOR
  head there (by the same shape gap over the whole outline), with at least 1 mm, so a part fails when it looks more like another head than its
  own. KOTOR's own noise is read too: the profile through a band 1.5 mm to one side of the middle against the band 1.5 mm to the other side.

Usage: python -I side_outline.py <label=build dir> ...   env OUT (json), CATALOG_HEADS (a few heads), PROOF=1 (prints the proof on KOTOR)
KOTOR's profiles and its nearest-head marks are cached in <catalog>/_kotor/side_outline_kotor.json."""
import json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, "..", "readings")]
from face_place import *
sys.path.insert(0, HERE)
from marks import broken_marks, summary, report

CAT = os.path.join(DATA, "catalog")
PARTS = ["forehead", "brow and top of the nose", "nose", "mouth", "chin", "front of the neck"]
PLACE_MM = 3.0
SHIFTS = np.arange(-20, 20.01, 0.5)


def prof(v, f, dx=0.0):
    ys, z = profile(v - np.array([dx, 0, 0]), f, top=120, bottom=-200, zmin=-120)
    return ys, z


def parts(L, ys, zk):
    g = lambda n, d=None: L[n][1] if L.get(n) else d
    brow, eyes, nb, cb = g("brow", g("eyes") + 18), g("eyes"), g("nose base"), g("chin bottom", g("lip line") - 45)
    fold = g("chin fold", g("lip line") - 12)
    low = ys[~np.isnan(zk)].min()
    return {"forehead": (brow + 5, brow + 45), "brow and top of the nose": (eyes, brow + 5), "nose": (nb, eyes), "mouth": (fold, nb),
            "chin": (cb, fold), "front of the neck": (low + 5, cb - 8)}


def shifted(ys, z, dy):
    """Our profile moved up by dy mm, read at the same heights."""
    k = int(round(dy / 0.5))
    out = np.full_like(z, np.nan)
    if k > 0: out[k:] = z[:-k]
    elif k < 0: out[:k] = z[-k:]
    else: out[:] = z
    return out


def place(ys, zk, zo, lo, hi):
    """The (up, forward) shift that lays zo best on zk between heights lo and hi, and the gap left."""
    m = (ys >= lo) & (ys <= hi)
    best = (np.inf, 0.0, 0.0)
    for dy in SHIFTS:
        d = (zk - shifted(ys, zo, dy))[m]
        d = d[~np.isnan(d)]
        if len(d) < 0.6 * m.sum():
            continue
        dz = float(np.median(d))
        gap = float(np.mean(np.abs(d - dz)))
        if gap < best[0]:
            best = (gap, float(dy), dz)
    return best


def gaps(ys, zk, zo, P, dy=0.0, dz=0.0):
    z2 = shifted(ys, zo, dy) + dz
    out = {}
    for n, (lo, hi) in P.items():
        m = (ys >= lo) & (ys <= hi) & ~np.isnan(zk) & ~np.isnan(z2)
        out[n] = float(np.mean(np.abs(zk[m] - z2[m]))) if m.sum() >= 6 else None
    return out


def kotor_side():
    f = os.path.join(CAT, "_kotor", "side_outline_kotor.json")
    if os.path.exists(f):
        return json.load(open(f))
    names = json.load(open(need(os.path.join(WEB, "heads.json"))))
    names = [h["name"] for h in names]
    K = {}
    for h in names:
        kv, kf = kotor_mesh(h)
        L = json.load(open(need(os.path.join(CAT, "_kotor", f"{h}.json"))))["mm"]
        ys, zk = prof(kv, kf)
        _, za = prof(kv, kf, 1.5)
        _, zb = prof(kv, kf, -1.5)
        P = parts(L, ys, zk)
        if json.load(open(os.path.join(CAT, "_kotor", f"{h}.json")))["bald"]:
            # KOTOR's forehead is hair or a cap on this head
            P.pop("forehead")
        K[h] = {"z": [None if np.isnan(x) else float(x) for x in zk], "parts": P, "L": L, "noise": gaps(ys, za, zb, P)}
        print("profile", h, flush=True)
    ys = np.arange(-200, 120, 0.5)
    Z = {h: np.array([np.nan if x is None else x for x in K[h]["z"]]) for h in names}
    for h in names:
        lo, hi = K[h]["L"]["chin bottom"][1] if K[h]["L"].get("chin bottom") else K[h]["L"]["lip line"][1] - 45, K[h]["L"]["eyes"][1]
        best = None
        K[h]["pairs"] = {}
        for o in names:
            if o == h:
                continue
            gap, dy, dz = place(ys, Z[h], Z[o], lo - 40, hi + 40)
            for n, x in gaps(ys, Z[h], Z[o], K[h]["parts"], dy, dz).items():
                K[h]["pairs"].setdefault(n, []).append(x)
            if best is None or gap < best[0]:
                best = (gap, o, dy, dz)
        K[h]["nearest"] = best[1]
        K[h]["nearest shift"] = [best[2], best[3]]
        K[h]["raw"] = gaps(ys, Z[h], Z[best[1]], K[h]["parts"], best[2], best[3])
        K[h]["mark"] = {n: (None if g is None else max(1.0, g)) for n, g in K[h]["raw"].items()}
    json.dump(K, open(f, "w"))
    return K


def main():
    K = kotor_side()
    ys = np.arange(-200, 120, 0.5)
    FT = T[SKIN[T].all(1)]
    if os.environ.get("PROOF"):
        nz = {n: [K[h]["noise"][n] for h in heads() if K[h]["noise"].get(n) is not None] for n in PARTS}
        mk = {n: [K[h]["mark"][n] for h in heads() if K[h]["mark"].get(n) is not None] for n in PARTS}
        print("KOTOR's own noise (one side of the middle against the other) and the mark (nearest other KOTOR head), median mm per part:")
        for n in PARTS:
            print(f"  {n:26s} noise {np.median(nz[n]):.2f}   mark {np.median(mk[n]):.2f}")
    names = [h for h in K]
    BR = broken_marks({n: [x for h in names for x in K[h]["pairs"].get(n, [])] for n in PARTS})
    # the place's broken mark is 5 mm (the skull work's rule, skull2_heights.py). KOTOR's spread does not fit here: the shift between two
    # different KOTOR heads is 6.5 mm up or down at its 90th percentile, which would pass male A6's face sitting 6 mm low in viewer 2
    BR_UP = BR_FW = 5.0
    if os.environ.get("PROOF"):
        print(f"broken marks: face up or down {BR_UP:.1f} mm, back or forward {BR_FW:.1f} mm; " + ", ".join(f"{n} {BR[n]:.2f} mm" for n in PARTS if BR.get(n)))
    out = {"kotor_mark": {h: K[h]["mark"] for h in heads()}, "broken_mark": BR | {"face up or down": BR_UP, "face back or forward": BR_FW}}
    for arg in sys.argv[1:]:
        lab, d = arg.split("=", 1)
        R, flags, broken = {}, {}, {}
        for h in heads():
            zk = np.array([np.nan if x is None else x for x in K[h]["z"]])
            P = K[h]["parts"]
            ys_, zo = prof(read_dir(d, h), FT)
            L = K[h]["L"]
            lo = L["chin bottom"][1] if L.get("chin bottom") else L["lip line"][1] - 45
            gap, dy, dz = place(ys, zk, zo, lo, L["eyes"][1])
            # our face sits -dy higher than KOTOR's: shifting ours up by dy lays it on KOTOR's
            r = {"up": -dy, "forward": -dz, "place gap": gap, "in place": gaps(ys, zk, zo, P), "shape": gaps(ys, zk, zo, P, dy, dz)}
            why = []
            if abs(dy) > PLACE_MM:
                why.append(f"face {abs(dy):.1f} mm {'lower' if dy > 0 else 'higher'}")
            if abs(dz) > PLACE_MM:
                why.append(f"face {abs(dz):.1f} mm {'further back' if dz > 0 else 'further forward'}")
            for n in PARTS:
                g, m = r["shape"].get(n), K[h]["mark"].get(n)
                if g is not None and m is not None and g > m:
                    why.append(f"{n} {g:.1f} mm (mark {m:.1f})")
            bad = []
            if abs(dy) > BR_UP:
                bad.append(f"face {abs(dy):.1f} mm {'lower' if dy > 0 else 'higher'} (broken mark {BR_UP:.1f})")
            if abs(dz) > BR_FW:
                bad.append(f"face {abs(dz):.1f} mm {'further back' if dz > 0 else 'further forward'} (broken mark {BR_FW:.1f})")
            for n in PARTS:
                g = r["shape"].get(n)
                if g is not None and BR.get(n) and g > BR[n]:
                    bad.append(f"{n} {g:.1f} mm (broken mark {BR[n]:.1f})")
            r["flags"], r["broken"] = why, bad
            R[h] = r
            if why:
                flags[h] = why
            if bad:
                broken[h] = bad
        out[lab] = R
        out[lab + "/summary"] = summary(R, PARTS, "shape") | {"face": {"median": float(np.median([abs(R[h]["up"]) for h in R])), "off": sum(1 for h in R if any(w.startswith("face ") for w in R[h]["flags"])), "broken": sum(1 for h in R if any(w.startswith("face ") for w in R[h]["broken"]))}}
        up = np.array([R[h]["up"] for h in R]); fw = np.array([R[h]["forward"] for h in R])
        print(f"{lab}: face up {np.median(up):+.1f} mm (from {up.min():+.1f} to {up.max():+.1f}), forward {np.median(fw):+.1f} mm (from {fw.min():+.1f} to {fw.max():+.1f}), medians")
        for n in PARTS:
            v = [R[h]["shape"][n] for h in R if R[h]["shape"].get(n) is not None]
            print(f"  {n:26s} shape gap median {np.median(v):.2f} mm, {sum(1 for h in R if any(w.startswith(n + ' ') for w in R[h]['flags']))} heads over their mark")
        report(lab, R, flags, broken)
    if os.environ.get("OUT"):
        json.dump(out, open(os.environ["OUT"], "w"))


if __name__ == "__main__":
    main()

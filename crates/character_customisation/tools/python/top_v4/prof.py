"""The skin above the eye on slices front to back, ours against KOTOR's, with no brow point picked on our head (David, 2026-11-25).
`prof.py <kotor lm.json> <our lm.json> <out.json>`.

Each slice is one of `lm.py`'s columns over the eye (inner, middle and outer, at 20%, 50% and 80% of the way from the inner corner to the
outer corner of each head's own opening), cut at the eye socket (`column_front_*`). Its profile is the depth of the skin at each height
from 1.5 to 25 mm above the opening's top, measured from the depth of the opening's top, every 0.5 mm. A positive depth stands in front of
the top of the upper lid. KOTOR's painted brow places the brow on KOTOR's head only, and our skin is read at the same height above our
own opening."""
import sys, json, itertools, numpy as np

SIDES = ("left", "right")
COLS = ("inner", "mid", "outer")
H = np.arange(1.5, 25.01, 0.5)
LEFT_OUT = {"mod_hp_pfha01", "mod_kenobi"}   # the brow is left out on these two heads (link 2)


def profile(j, c, s):
    C, top = j.get(f"column_front_{c}_{s}"), j.get(f"upper_top_{s}")
    if C is None or top is None or len(C) < 5: return None
    C = np.array(C)
    d = np.interp(top[1] + H, C[:, 1], C[:, 2], left=np.nan, right=np.nan) - top[2]
    # heights with no point of the column within 0.5 mm are left empty, as across the opening
    d[np.abs(top[1] + H[:, None] - C[None, :, 1]).min(1) > 0.5] = np.nan
    return d


def brow_h(j, c, s):
    b, top = j.get(f"brow_front_{c}_{s}"), j.get(f"upper_top_{s}")
    return None if b is None or top is None else b[1] - top[1]


def gap(a, b):
    """The mean distance between two profiles over the heights both have, in mm."""
    m = np.isfinite(a) & np.isfinite(b)
    return float(np.mean(np.abs(a[m] - b[m]))) if m.sum() > 10 else np.nan


if __name__ == "__main__":
    K, O = json.load(open(sys.argv[1])), json.load(open(sys.argv[2]))
    names = sorted(h for h in set(K) & set(O) if h not in LEFT_OUT)
    out = {}
    print(f"{'slice':6} {'noise':>6} {'spread':>6} {'gap':>6}  own other side nearest   our own head's median rank")
    for c in COLS:
        kp = {h: [profile(K[h], c, s) for s in SIDES] for h in names}
        op = {h: [profile(O[h], c, s) for s in SIDES] for h in names}
        noise = np.nanmedian([gap(*kp[h]) for h in names if all(p is not None for p in kp[h])])
        km = {h: np.nanmean([p for p in kp[h] if p is not None], 0) for h in names}
        om = {h: np.nanmean([p for p in op[h] if p is not None], 0) for h in names}
        spread = np.nanmedian([gap(km[a], km[b]) for a, b in itertools.combinations(names, 2)])
        g = {h: gap(om[h], km[h]) for h in names}
        own = 0; n = 0
        for h in names:
            for i, s in enumerate(SIDES):
                p, q = kp[h][i], kp[h][1 - i]
                if p is None or q is None: continue
                n += 1
                best = min(((x, j) for x in names for j in range(2) if (x, j) != (h, i) and kp[x][j] is not None),
                           key=lambda xj: gap(p, kp[xj[0]][xj[1]]))
                own += best[0] == h
        rank = [1 + sum(gap(om[h], km[x]) < g[h] for x in names if x != h) for h in names if np.isfinite(g[h])]
        print(f"{c:6} {noise:6.2f} {spread:6.2f} {np.nanmedian(list(g.values())):6.2f}  {own:3} of {n:3}               {np.median(rank):.0f} of {len(names)}")
        for h in names:
            hb = np.nanmean([x for x in (brow_h(K[h], c, s) for s in SIDES) if x is not None] or [np.nan])
            # how far forward our skin stands against KOTOR's at KOTOR's brow height, and over the band from the opening to 4 mm under it
            at = lambda p, y: float(np.interp(y, H, p)) if np.isfinite(y) else np.nan
            low = (H >= 1.5) & (H <= hb - 4) if np.isfinite(hb) else np.zeros(len(H), bool)
            diff = om[h] - km[h]
            out.setdefault(h, {})[c] = {"kotor": km[h].tolist(), "ours": om[h].tolist(), "gap": g[h], "kotor_brow_height": hb,
                                         "forward_at_brow": at(om[h], hb) - at(km[h], hb),
                                         "forward_below_brow": float(np.nanmean(diff[low])) if low.any() else np.nan}
    json.dump({"heights": H.tolist(), "heads": out}, open(sys.argv[3], "w"), default=float)
    print("\nours minus KOTOR (mm): at KOTOR's brow height, and on average from the opening to 4 mm under it")
    for k in ("forward_at_brow", "forward_below_brow"):
        for c in COLS:
            v = {h: out[h][c][k] for h in names if np.isfinite(out[h][c][k])}
            r = sorted(v, key=lambda h: -v[h])
            print(f"{k:19} {c:6} median {np.median(list(v.values())):5.2f}, top 6 {[(h, round(v[h], 1)) for h in r[:6]]}, "
                  f"pmha04 {r.index('pmha04') + 1}, n_jedimalek {r.index('n_jedimalek') + 1} of {len(r)}")

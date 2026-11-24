"""Link 4's likeness readings of the top of the face, from the landmarks of `lm.py`. `read.py <kotor lm.json> <our lm.json> <out.json>`
reads every head on both sides, then prints each reading's noise, spread and gap, and the identity test per part.

Every reading is in millimetres or degrees, on one side of the head at a time, with x turned so that it runs outward from the head's
middle on both sides. A KOTOR head's left side against its right is the noise. The opening's outline is compared after the line-up rule
of link 1: the two outlines are moved and turned onto each other, without scaling."""
import sys, json, itertools, numpy as np

SIDES = ("left", "right")
COLS = ("inner", "mid", "outer")
N = 72
# David's calls of link 2, as in `lm.py`
LEFT_OUT = {"mod_hp_pfha01": {"brow", "forehead"}, "mod_kenobi": {"brow", "forehead"}, "mod_tcs_bastila": {"eyes"},
            "pfha06": {"forehead"}, "pmha06": {"forehead"}, "mod_kyle_katarn": {"forehead"}}


def outward(p, xm, s):
    """A point with x turned to run outward from the head's middle, so that the two sides can be compared."""
    p = np.asarray(p, float)
    return np.c_[(p[..., 0] - xm) * s, p[..., 1], p[..., 2]] if p.ndim == 2 else np.array([(p[0] - xm) * s, p[1], p[2]])


def outline(rim, c):
    """The rim seen from the front, as N points at even angles round its own middle, starting outward. KOTOR's rims and ours are then
    matched point by point."""
    xy = rim[:, :2] - rim[:, :2].mean(0)
    a = np.arctan2(xy[:, 1], xy[:, 0])
    o = np.argsort(a)
    a, xy = a[o], xy[o]
    a = np.r_[a - 2 * np.pi, a, a + 2 * np.pi]; xy = np.r_[xy, xy, xy]
    g = np.linspace(-np.pi, np.pi, N, endpoint=False)
    r = np.hypot(*xy.T)
    return np.c_[np.interp(g, a, r) * np.cos(g), np.interp(g, a, r) * np.sin(g)]


def procrustes_gap(A, B):
    """The mean distance between two matched outlines after B is moved and turned onto A, without scaling."""
    a, b = A - A.mean(0), B - B.mean(0)
    u, _, vt = np.linalg.svd(b.T @ a)
    R = u @ vt
    if np.linalg.det(R) < 0: u[:, -1] *= -1; R = u @ vt
    return float(np.linalg.norm(b @ R - a, axis=1).mean())


def overlap(A, B):
    """The share of the two outlines' union that both cover (intersection over union), each centred on its own middle."""
    from matplotlib.path import Path
    g = np.mgrid[-20:20:0.1, -12:12:0.1].reshape(2, -1).T
    ia = Path(A - A.mean(0)).contains_points(g); ib = Path(B - B.mean(0)).contains_points(g)
    return float((ia & ib).sum() / max((ia | ib).sum(), 1))


def turn(C, y, low, half=6.0):
    """How far the front skin turns toward the back across the brow at height y, seen from the side: the angle between the straight line
    fitted to the skin from y up to y + half, and the one fitted from y down to y - half or to the crease (`low`), whichever is higher. C
    is the column cut at the eye socket (`column_front_*`), so the line below never reaches into the opening. A sharp brow edge turns
    more. The first version read 8 mm each side on the whole column, which fell into the socket and gave turns of -22 to 96 degrees."""
    C = np.asarray(C)
    if len(C) < 5: return np.nan
    def angle(a, b):
        P = C[(C[:, 1] >= a) & (C[:, 1] <= b)]
        if len(P) < 4 or np.ptp(P[:, 1]) < 0.6 * (b - a): return np.nan
        return np.degrees(np.arctan(np.polyfit(P[:, 1], P[:, 2], 1)[0]))
    lo = max(y - half, low if low is not None else -np.inf)
    if y - lo < 1.5: return np.nan
    return float(angle(lo, y) - angle(y, y + half))


def side(j, s, xm):
    """The readings of one side of one head, by part."""
    sn = 1 if s == "left" else -1
    if f"rim_{s}" not in j: return {}
    rim = outward(np.array(j[f"rim_{s}"]), xm, sn)
    ic, oc = outward(j[f"inner_corner_{s}"], xm, sn), outward(j[f"outer_corner_{s}"], xm, sn)
    top, bot = outward(j[f"upper_top_{s}"], xm, sn), outward(j[f"lower_bottom_{s}"], xm, sn)
    w = oc[0] - ic[0]
    r = {"eyes": {
        "opening width": w,
        "opening height": top[1] - bot[1],
        "corner tilt (deg)": float(np.degrees(np.arctan2(oc[1] - ic[1], w))),
        "inner corner place": ic[0],
        "eye line height": (ic[1] + oc[1]) / 2,
        "upper peak place (share)": (top[0] - ic[0]) / w,
        "lower low place (share)": (bot[0] - ic[0]) / w,
        "inner corner set back": top[2] - ic[2],
        "outer corner set back": top[2] - oc[2],
        "lower lid set back": top[2] - bot[2],
    }, "brow": {}, "forehead": {}}
    r["_outline"] = outline(rim, None)
    for c in COLS:
        b, k = j.get(f"brow_front_{c}_{s}"), j.get(f"crease_{c}_{s}")
        if b is None: continue
        r["brow"][f"brow height {c}"] = b[1] - top[1]
        r["brow"][f"brow over lid {c}"] = b[2] - top[2]
        if f"column_front_{c}_{s}" in j:
            r["brow"][f"brow edge turn {c} (deg)"] = turn(j[f"column_front_{c}_{s}"], b[1], k[1] if k else top[1] + 1.5)
        if k is None: continue
        r["brow"][f"crease height {c}"] = k[1] - top[1]
        r["brow"][f"brow over crease {c}"] = b[2] - k[2]
    if f"brow_front_root_{s}" in j:
        b = j[f"brow_front_root_{s}"]
        r["brow"]["brow toward the nose height"] = b[1] - top[1]
        r["brow"]["brow toward the nose depth"] = b[2] - top[2]
    if f"inner_slope_{s}" in j: r["eyes"]["inner corner to nose slope (deg)"] = j[f"inner_slope_{s}"]
    if f"temple_edge_{s}" in j: r["forehead"]["temple half-width"] = outward(j[f"temple_edge_{s}"], xm, sn)[0]
    return r


def middle(j):
    """The readings on the head's middle line: the glabella and the forehead. They have no second side, so they have no noise here."""
    out = {}
    tops = [j[f"upper_top_{s}"] for s in SIDES if f"upper_top_{s}" in j]
    if not tops or "glabella" not in j: return out
    ty, tz = np.mean([t[1] for t in tops]), np.mean([t[2] for t in tops])
    g, n = j["glabella"], j["nasion"]
    out["glabella height"] = g[1] - ty
    out["glabella over nasion"] = g[2] - n[2]
    C = np.array(j["column_middle"])
    # the forehead from 10 to 40 mm above the glabella: its lean back from upright, and how far its middle bulges past the straight line
    y0, y1 = g[1] + 10, g[1] + 40
    if C[-1, 1] > y1:
        z0, z1 = np.interp([y0, y1], C[:, 1], C[:, 2])
        out["forehead slope (deg)"] = float(np.degrees(np.arctan2(z0 - z1, y1 - y0)))
        ym = (y0 + y1) / 2
        out["forehead bulge"] = float(np.interp(ym, C[:, 1], C[:, 2]) - (z0 + z1) / 2)
    return out


def head(j, name):
    xm = j["mirror_x"]
    out = {s: side(j, s, xm) for s in SIDES}
    mid = middle(j)
    gone = LEFT_OUT.get(name, set())
    for s in SIDES:
        for p in gone: out[s].pop(p, None)
        if "eyes" in gone: out[s].pop("_outline", None)
    out["middle"] = {k: v for k, v in mid.items() if not ("forehead" in gone and k.startswith("forehead"))
                     and not ("brow" in gone and k.startswith("glabella"))}
    return out


def table(K, O):
    names = sorted(set(K) & set(O))
    rows = []
    keys = sorted({(p, k) for h in names for s in SIDES for p in ("eyes", "brow", "forehead") for k in K[h][s].get(p, {})})
    for p, k in keys:
        kv = {h: [K[h][s][p][k] for s in SIDES if k in K[h][s].get(p, {})] for h in names}
        ov = {h: [O[h][s][p][k] for s in SIDES if k in O[h][s].get(p, {})] for h in names}
        noise = np.nanmedian([abs(a[0] - a[1]) for a in kv.values() if len(a) == 2])
        km = {h: np.nanmean(a) for h, a in kv.items() if a}
        spread = np.nanmedian([abs(km[a] - km[b]) for a, b in itertools.combinations(km, 2)])
        gaps = {h: np.nanmean(ov[h]) - km[h] for h in km if ov.get(h)}
        g = np.array(list(gaps.values()))
        rows.append((p, k, noise, spread, np.nanmedian(np.abs(g)), np.nanmean(g > 0), np.nanmedian(list(km.values())),
                     np.nanmedian([np.nanmean(ov[h]) for h in gaps])))
    mk = sorted({k for h in names for k in K[h]["middle"]})
    for k in mk:
        km = {h: K[h]["middle"][k] for h in names if k in K[h]["middle"]}
        gaps = {h: O[h]["middle"][k] - km[h] for h in km if k in O[h]["middle"]}
        g = np.array(list(gaps.values()))
        spread = np.nanmedian([abs(km[a] - km[b]) for a, b in itertools.combinations(km, 2)])
        rows.append(("middle", k, np.nan, spread, np.nanmedian(np.abs(g)), np.mean(g > 0), np.median(list(km.values())),
                     np.median([O[h]["middle"][k] for h in gaps])))
    return rows


def identity(K, O, part):
    """The identity test of one part. Each reading is divided by its spread between KOTOR heads. For each KOTOR side, is its own other
    side the nearest of all other KOTOR sides? And for each of our heads, where does its own KOTOR head rank among the 57?"""
    names = sorted(set(K) & set(O))
    keys = sorted({k for h in names for s in SIDES for k in K[h][s].get(part, {})})
    def vec(H, h, s): return np.array([H[h][s].get(part, {}).get(k, np.nan) for k in keys])
    allk = np.array([vec(K, h, s) for h in names for s in SIDES])
    sd = np.nanstd(allk, 0) + 1e-9
    d = lambda a, b: np.sqrt(np.nanmean(((a - b) / sd) ** 2))
    own, ranks = 0, []
    pool = [(h, s) for h in names for s in SIDES if not np.isnan(vec(K, h, s)).all()]
    for h, s in pool:
        o = "right" if s == "left" else "left"
        if (h, o) not in pool: continue
        best = min((x for x in pool if x != (h, s)), key=lambda x: d(vec(K, h, s), vec(K, *x)))
        own += best[0] == h
    for h in names:
        a = np.nanmean([vec(O, h, s) for s in SIDES], 0)
        if np.isnan(a).all(): continue
        ds = sorted(names, key=lambda x: d(a, np.nanmean([vec(K, x, s) for s in SIDES], 0)))
        ranks.append(ds.index(h) + 1)
    return own, len(pool), ranks


def outline_readings(K, O):
    """The opening's outline: KOTOR's two sides against each other (noise), two KOTOR heads (spread), ours against KOTOR's (gap)."""
    names = sorted(set(K) & set(O))
    ko = {h: [np.array(K[h][s]["_outline"]) for s in SIDES if "_outline" in K[h][s]] for h in names}
    oo = {h: [np.array(O[h][s]["_outline"]) for s in SIDES if "_outline" in O[h][s]] for h in names}
    res = {}
    for f, nm in ((procrustes_gap, "outline gap after line-up (mm)"), (overlap, "outline overlap (share)")):
        noise = np.median([f(a[0], a[1]) for a in ko.values() if len(a) == 2])
        hs = [h for h in names if ko[h]]
        spread = np.median([f(ko[a][0], ko[b][0]) for a, b in itertools.combinations(hs, 2)])
        gap = {h: float(np.mean([f(ko[h][i], oo[h][i]) for i in range(min(len(ko[h]), len(oo[h])))])) for h in hs if oo[h]}
        # identity: our outline's own KOTOR head ranked among all KOTOR heads
        better = (lambda x, y: x < y) if f is procrustes_gap else (lambda x, y: x > y)
        rank = []
        for h in gap:
            mine = gap[h]
            rank.append(1 + sum(better(np.mean([f(ko[x][i], oo[h][i]) for i in range(min(len(ko[x]), len(oo[h])))]), mine)
                                for x in hs if x != h))
        res[nm] = (noise, spread, np.median(list(gap.values())), gap, rank)
    return res


if __name__ == "__main__":
    KJ, OJ = json.load(open(sys.argv[1])), json.load(open(sys.argv[2]))
    K = {h: head(KJ[h], h) for h in KJ}; O = {h: head(OJ[h], h) for h in OJ if h in KJ}
    print(f"{'part':9} {'reading':36} {'noise':>6} {'spread':>6} {'gap':>6} {'ours>':>5} {'KOTOR':>7} {'ours':>7}")
    for p, k, n, s, g, up, km, om in table(K, O):
        print(f"{p:9} {k:36} {n:6.2f} {s:6.2f} {g:6.2f} {up:5.2f} {km:7.2f} {om:7.2f}")
    for nm, (n, s, g, gap, rank) in outline_readings(K, O).items():
        print(f"eyes      {nm:36} {n:6.2f} {s:6.2f} {g:6.2f}   own KOTOR head's median rank for ours {np.median(rank):.0f} of 57")
    for part in ("eyes", "brow", "forehead"):
        own, n, ranks = identity(K, O, part)
        print(f"identity {part}: own other side nearest on {own} of {n} KOTOR sides; ours ranks its own KOTOR head at a median of "
              f"{np.median(ranks):.0f}, first on {sum(r == 1 for r in ranks)}, in the top 5 on {sum(r <= 5 for r in ranks)} of {len(ranks)}")
    plain = lambda H: {h: {s: {p: v for p, v in d.items() if p != "_outline"} if s != "middle" else d for s, d in x.items()} for h, x in H.items()}
    json.dump({"kotor": plain(K), "ours": plain(O)}, open(sys.argv[3], "w"), default=float)

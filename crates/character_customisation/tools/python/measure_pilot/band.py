"""Band reading: down the root's middle (|x| < W mm, y from LO to HI mm), the row mean of our normal's up-down part minus KOTOR's, with its
straight-line trend removed. The reading is the largest swing left, in degrees (peak to trough). python -I band.py <version>"""
import sys, os, json, numpy as np; sys.path.insert(0, ".")
import shade; shade.D = "shots"
from david import V, rho
from scipy.ndimage import binary_erosion


def band(tag, view="front", W=6, LO=-6, HI=14):
    m = json.load(open(f"shots/{tag}.json"))["marks"]
    no, so = shade.normals(f"shots/{tag}_ours_{view}_normal.png")
    nk, sk = shade.normals(f"shots/{tag}_kotor_{view}_normal.png")
    x, y, sp = shade.positions(f"shots/{tag}_ours_{view}_pos.png", m)
    ok = binary_erosion(so & sk & sp, iterations=3) & (np.abs(x) < W) & (y >= LO) & (y < HI)
    d = np.degrees(np.arcsin(np.clip(no[..., 1], -1, 1)) - np.arcsin(np.clip(nk[..., 1], -1, 1)))
    ys = np.arange(LO, HI, 0.5); prof = np.full(len(ys), np.nan)
    for i, y0 in enumerate(ys):
        s = ok & (y >= y0) & (y < y0 + 0.5)
        if s.sum() > 20: prof[i] = np.median(d[s])
    g = np.isfinite(prof)
    if g.sum() < 10: return np.nan, prof
    r = prof[g] - np.polyval(np.polyfit(ys[g], prof[g], 1), ys[g])
    return float(r.max() - r.min()), prof


if __name__ == "__main__":
    ver = sys.argv[1] if len(sys.argv) > 1 else "rebuilt"
    for args in [dict(), dict(W=4), dict(LO=-4, HI=10), dict(view="three")]:
        sc = {h: band(f"{h}_{ver}", **args)[0] for h in V if os.path.exists(f"shots/{h}_{ver}.json")}
        r = rho(sc)
        print(args, "rho %.2f [%.2f, %.2f]" % r)
    sc = {h: band(f"{h}_{ver}")[0] for h in V}
    for h in sorted(sc, key=lambda h: -sc[h]): print(f"  {h:22s} {['fine','a bit off','broken'][V[h]]:9s} {sc[h]:6.1f}")
    allh = sorted({f.split('/')[-1][:-5].rsplit('_', 1)[0] for f in __import__('glob').glob(f'shots/*_{ver}.json')})
    W = {h: band(f"{h}_{ver}")[0] for h in allh}
    json.dump(W, open(f"band_{ver}.json", "w"))
    print("median over", len(allh), "heads:", np.nanmedian(list(W.values())))

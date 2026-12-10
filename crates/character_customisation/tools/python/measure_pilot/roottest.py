import sys, os, json, numpy as np; sys.path.insert(0, ".")
import shade; shade.D = "shots"
from david import V, rho
from scipy.ndimage import label
ver = sys.argv[1] if len(sys.argv) > 1 else "rebuilt"
rated = [h for h in V if os.path.exists(f"shots/{h}_{ver}.json")]
print(len(rated), "rated heads shot")
cache = {(h, v): shade.read(f"{h}_{ver}", v)[1:] for h in rated for v in ("front", "three")}
for lo, hi, w in [(-4, 12, 9), (-4, 6, 9), (-4, 4, 9), (-2, 8, 7), (0, 10, 9), (-6, 2, 12), (-4, 6, 13)]:
    for v in ("front", "three"):
        out = []
        for k in ("median", "over15", "patch15"):
            sc = {}
            for h in rated:
                ang, both, x, y = cache[(h, v)]
                sel = both & (np.abs(x) < w) & (y >= lo) & (y < hi)
                a = ang[sel]
                if k == "median": sc[h] = np.median(a)
                elif k == "over15": sc[h] = (a > 15).mean()
                else:
                    lab, n = label(sel & (ang > 15)); sc[h] = np.bincount(lab.ravel())[1:].max() if n else 0
            r = rho(sc); out.append(f"{k} {r[0]:5.2f} [{r[1]:5.2f},{r[2]:5.2f}]")
        print(f"y {lo:3d}..{hi:3d} |x|<{w:2d} {v:5s}  " + "   ".join(out))

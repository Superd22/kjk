"""The pad under the lower lid (round 3 of the top of the face, head-notes/kjk-makehuman-slider-test-2026-11-25.md): the judges of round 2
saw a faint soft pad under the lower lid on pmha01, pmha02 and pmha06.

It reads the same vertical slices as top_bags.py (20 to 44 mm from the middle, every 2 mm, both sides), the profile seen from the side every
0.5 mm of height. Two readings per slice, in the band from LOW (14) mm to HIGH (7) mm under the eyes' line, where the pad shows and below KOTOR's lower lid, whose thick ledge
would read as a bump:
- bump: how far the skin stands in front of the chord between the points WIDTH (4) mm above and below it, at its largest in the band, mm.
  A pad reads high, a steady climb from the lid to the cheek reads near 0 and a trough reads below 0;
- forward: how far the skin stands in front of KOTOR's at the same height, as the median over the band, mm (only with KOTOR read).
A head's value is the median over its slices.

Usage: python -I top_pad.py <out.json> <label=full build dir> ...   (KOTOR is added as "kotor"; HEADS=a,b reads only those). Prints the median
over the heads and the heads whose bump is over KOTOR's by more than MARGIN (0.3) mm."""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
from top_lib import LOCAL, THEADS
from top_mesh import load
from top_rough import objf, sample, K0

MARGIN = float(os.environ.get("MARGIN", "0.3"))
LOW = float(os.environ.get("LOW", "14"))
HIGH = float(os.environ.get("HIGH", "7"))
WIDTH = float(os.environ.get("WIDTH", "4"))
XS = [s * x for s in (1, -1) for x in range(20, 45, 2)]
YS = np.arange(-24, 0.01, 0.5)


def profiles(P):
    out = []
    for x in XS:
        Q = P[(np.abs(P[:, 0] - x) < 0.4) & (P[:, 2] > 0)]
        z = np.array([Q[np.abs(Q[:, 1] - y) < 0.25, 2].max(initial=-np.inf) for y in YS]); z[~np.isfinite(z)] = np.nan
        g = np.isfinite(z)
        out.append(np.interp(YS, YS[g], z[g], left=np.nan, right=np.nan) if g.sum() > 4 else z)
    return np.array(out)


def readings(Z, K=None):
    n = int(round(WIDTH / 0.5))
    band = (YS >= -LOW) & (YS <= -HIGH)
    bumps, fwd = [], []
    for s, z in enumerate(Z):
        b = np.full(len(YS), np.nan)
        b[n:-n] = z[n:-n] - 0.5 * (z[:-2 * n] + z[2 * n:])
        if np.isfinite(b[band]).any():
            bumps.append(round(float(np.nanmax(b[band])), 3))
        if K is not None and np.isfinite(z[band] - K[s][band]).any():
            fwd.append(round(float(np.nanmedian(z[band] - K[s][band])), 3))
    return (float(np.median(bumps)) if bumps else None, float(np.median(fwd)) if fwd else None)


def near(V, T):
    c = V[T].mean(1)
    return T[(np.abs(c[:, 0]) > 14) & (np.abs(c[:, 0]) < 50) & (c[:, 1] > -30) & (c[:, 1] < 6) & (c[:, 2] > -5)]


if __name__ == "__main__":
    out_f = sys.argv[1]
    srcs = [a.split("=", 1) for a in sys.argv[2:]]
    mesh = {d: load(d) for _, d in srcs}
    rows = {}
    for h in [x for x in os.environ.get("HEADS", "").split(",") if x] or THEADS:
        kv, kt = objf(os.path.join(K0, f"{h}_kotor.obj"))
        K = profiles(sample(kv, near(kv, kt), 0.3)[0])
        r = {"kotor": readings(K, K)}
        for lab, d in srcs:
            T, skin = mesh[d]
            V = LOCAL(f32(os.path.join(d, f"{h}.full.bin")))
            r[lab] = readings(profiles(sample(V, near(V, T[skin[T].all(1)]), 0.3)[0]), K)
        rows[h] = r
        print(h, " ".join(f"{lab}:{v[0]}/{v[1]}" for lab, v in r.items()), flush=True)
    json.dump(rows, open(out_f, "w"))
    print(f"\n| Build | Bump under the lower lid, mm (median of heads) | Forward of KOTOR, mm | Heads with a bump over KOTOR's by more than {MARGIN} mm |")
    print("|---|---|---|---|")
    for lab in ["kotor"] + [s[0] for s in srcs]:
        b = [rows[h][lab][0] for h in rows if rows[h][lab][0] is not None]
        f = [rows[h][lab][1] for h in rows if rows[h][lab][1] is not None]
        n = sum(1 for h in rows if rows[h][lab][0] is not None and rows[h]["kotor"][0] is not None and rows[h][lab][0] > rows[h]["kotor"][0] + MARGIN)
        print(f"| {lab} | {np.median(b):.2f} | {np.median(f) if f else float('nan'):.2f} | {'' if lab == 'kotor' else n} |")

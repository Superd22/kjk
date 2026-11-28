"""The lower lip's lip colour cover (David on ma32: "The paint on female B4 doesn't go down enough"). For each head, at 7 columns across
the middle of the mouth (3 mm apart, from 9 mm left to 9 mm right of the middle), the band of the lower lip's red part runs from 0.75 mm
under the line between the lips (the slit's own dark edge is left out) down to the lower lip's bottom edge. The edge is read on the side
profile of the build: the crest is the point furthest in front of the straight line from the line between the lips to the profile 16 mm
lower, the fold over the chin is the point furthest behind that line under the crest, and the edge is the lowest point under the crest
that has fallen back no more than half of the way from the crest's depth to the fold's. The cover is the share of that band, seen from
the front, that carries the lip colour: lipread.mjs paints the lip colour as a flat green marker, and a point counts when its a* is under
-20. The head's reading is the mean over the 7 columns, and its worst column.
Usage: python -I lower_cover.py <out json> <label>=<lipread dir>:<builds dir> ..."""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.expanduser("~/.claude/tools/likeness-fit-data/makehuman_test/mouth/upper_lip_11/scripts"))
from lipgeo import Head, wprofile, wopen
from lipcover import lab

XS = (-9, -6, -3, 0, 3, 6, 9)


def wbottom(H, x):
    y, z = wprofile(H, x); yo = wopen(H, x)
    g = np.arange(yo, yo - 16.01, -0.25); zi = np.interp(g, y, z)
    k = np.exp(-0.5 * (np.arange(-4, 5) * 0.25 / 0.5) ** 2); k /= k.sum(); zs = np.convolve(np.pad(zi, 4, mode="edge"), k, "valid")
    dv, dw = g[-1] - g[0], zs[-1] - zs[0]; ln = np.hypot(dv, dw)
    ahead = ((zs - zs[0]) * dv - (g - g[0]) * dw) / ln * np.sign(dv)
    c = 4 + int(np.argmax(ahead[4:-1])); f = c + int(np.argmin(ahead[c:]))
    if ahead[c] - ahead[f] < 0.5: return None, yo
    floor = ahead[c] - 0.5 * (ahead[c] - ahead[f])
    i = c
    while i + 1 <= f and ahead[i + 1] >= floor: i += 1
    return g[i], yo


def cover(s, H, x):
    ye, yo = wbottom(H, x)
    if ye is None or yo - ye < 1.5: return None, None
    o = H.origin
    m = (np.abs(s[:, 0] - o[0] - x) < 0.5) & (s[:, 1] - o[1] < yo + 1) & (s[:, 1] - o[1] > ye - 1)
    s = s[m]
    if len(s) == 0: return None, yo - ye
    b = np.round((s[:, 1] - o[1]) / 0.25).astype(int); best = {}
    for k, row in zip(b, s):
        if k not in best or row[2] > best[k][2]: best[k] = row
    ys = np.array([k * 0.25 for k in best]); rows = np.array(list(best.values()))
    band = (ys < yo - 0.75) & (ys >= ye)
    if band.sum() < 2: return None, yo - ye
    return float((lab(rows[band, 3:6])[:, 1] < -20).mean()), float(yo - ye)


def main():
    out = {}
    for arg in sys.argv[2:]:
        label, rest = arg.split("=", 1); ld, bd = rest.split(":")
        res = {}
        for f in sorted(os.listdir(ld)):
            if not f.endswith(".bin"): continue
            h = f[:-4]
            s = np.fromfile(os.path.join(ld, f), np.float32).reshape(-1, 6).astype(float); s[:, :3] *= 1000.0
            H = Head(bd, h)
            cols = [cover(s, H, x) for x in XS]
            cs = [c for c, _ in cols if c is not None]
            res[h] = {"mean": float(np.mean(cs)) if cs else None, "worst": float(min(cs)) if cs else None, "columns": [c for c, _ in cols], "height_mm": [hh for _, hh in cols]}
        out[label] = res
        ms = {h: r["mean"] for h, r in res.items() if r["mean"] is not None}
        print(f"{label}: {len(ms)} heads; typical head {np.median(list(ms.values())):.0%}; under 85%: {sum(m < 0.85 for m in ms.values())} "
              f"({', '.join(f'{h} {m:.0%}' for h, m in sorted(ms.items(), key=lambda t: t[1]) if m < 0.85)})")
    json.dump(out, open(sys.argv[1], "w"), indent=1)


if __name__ == "__main__":
    main()

"""Breaks in a nose slice's outline: places where the outline turns by more than TURN degrees within WIN mm along it.

python breaks.py <slices.json> <level> [source ...]
"""
import json, sys, os, statistics as st
import numpy as np

STEP, WIN = 0.25, 0.75
TURN = float(os.environ.get("TURN", "20"))

def resample(h):
    a = np.asarray(h, float)
    seg = np.r_[0, np.cumsum(np.linalg.norm(np.diff(a, axis=0), axis=1))]
    s = np.arange(0, seg[-1], STEP)
    return np.c_[np.interp(s, seg, a[:, 0]), np.interp(s, seg, a[:, 1])], s / seg[-1]

def breaks(h):
    """Breaks along one half, from the front out: (share of the way along, signed turn in degrees, depth mm). Positive turns bend
    the outline toward the inside of the nose (convex), negative ones away from it (concave, a shoulder or a notch)."""
    p, frac = resample(h)
    k = int(round(WIN / STEP))
    out = []
    if len(p) < 2 * k + 3:
        return out
    ang = np.full(len(p), np.nan)
    for i in range(k, len(p) - k):
        a, b = p[i] - p[i - k], p[i + k] - p[i]
        t = np.degrees(np.arctan2(a[0] * b[1] - a[1] * b[0], a @ b))
        ang[i] = -t  # going outward and down, a convex bend turns clockwise
    for i in range(k + 1, len(p) - k - 1):
        if abs(ang[i]) >= TURN and abs(ang[i]) >= np.nanmax(np.abs(ang[max(k, i - k):i + k + 1])):
            out.append((float(frac[i]), float(ang[i]), float(p[i][1])))
    return out

def half(o, side):
    return sorted(([abs(x), z] for x, z in o if (x <= 0 if side == 0 else x >= 0)), key=lambda q: q[0])

def main():
    d = json.load(open(sys.argv[1])); H = d['heads']; key = sys.argv[2]; srcs = ['kotor'] + sys.argv[3:]
    game = [h for h in H if not H[h]['mod']]
    res = {}
    for s in srcs:
        counts, pos = [], []
        for h in game:
            o = H[h][s]['slices'][key]['outline']
            for side in (0, 1):
                b = breaks(half(o, side))
                counts.append(len(b))
                pos += [(h, side) + x for x in b]
        res[s] = (counts, pos)
        print(f"{s}: breaks per side on the 45 game heads: median {st.median(counts)}, counts {dict(sorted((c, counts.count(c)) for c in set(counts)))}")
        conv = [x for x in pos if x[3] > 0]; conc = [x for x in pos if x[3] < 0]
        print(f"   convex breaks {len(conv)}, concave breaks {len(conc)}")
        # do the breaks gather at the same place along the outline? histogram of their position, and how many heads share each bin
        for name, group in (('convex', conv), ('concave', conc)):
            hist = np.histogram([x[2] for x in group], bins=10, range=(0, 1))[0]
            heads = [len({x[0] for x in group if b / 10 <= x[2] < (b + 1) / 10}) for b in range(10)]
            print(f"   {name} breaks by tenth of the way out: {list(hist)}; heads with one there: {heads}")
    json.dump({s: res[s][1] for s in res}, open('breaks_' + key + '.json', 'w'))

if __name__ == '__main__':
    main()

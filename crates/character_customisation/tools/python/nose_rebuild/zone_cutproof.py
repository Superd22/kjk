"""Check 3 of the vertical cuts: for each of KOTOR's game heads, its cuts on the right side, mirrored, are compared with every game
head's cuts on the left side (0 to 12 mm), and the nearest head should be itself. Place and shape are read per part; shape tries shifts
every 1 mm. python zone_cutproof.py <kotor_cuts.pkl>"""
import os, sys, pickle, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from zone_cutscore import XS, PARTS, bounds, gap

KR = pickle.load(open(sys.argv[1], "rb"))
heads = [h for h in KR if not h.startswith("mod_")]
B = {h: bounds(KR[h]) for h in heads}
cols = [c for c, x in enumerate(XS) if x >= 0]


def parts(h, c, side):
    """The front points of head h's cut at |x| = XS[c], on the given side, split into PARTS by h's own bounds."""
    f = KR[h][c if side > 0 else len(XS) - 1 - c][0]
    b = B[h]
    return [f[(f[:, 0] >= lo) & (f[:, 0] < hi)] for lo, hi in zip(b[:-1], b[1:])]


right = {h: [parts(h, c, -1) for c in cols] for h in heads}
left = {h: [parts(h, c, 1) for c in cols] for h in heads}
hits = np.zeros((len(PARTS), 2), int)
for h in heads:
    D = np.zeros((len(heads), len(PARTS), 2))
    for j, g in enumerate(heads):
        for c in range(len(cols)):
            for p in range(len(PARTS)):
                a, k = right[h][c][p], left[g][c][p]
                if not len(a) or not len(k):
                    D[j, p] += np.nan; continue
                D[j, p, 0] += gap(a, k)
                D[j, p, 1] += min(gap(a + [0, s], k) for s in range(-4, 5))
    for p in range(len(PARTS)):
        for r in range(2):
            col = D[:, p, r]
            if np.isfinite(col).any():
                hits[p, r] += heads[int(np.nanargmin(col))] == h
for p, n in enumerate(PARTS):
    print(f"{n:9s} own other side nearest: place {hits[p, 0]} of {len(heads)}, shape {hits[p, 1]} of {len(heads)}")

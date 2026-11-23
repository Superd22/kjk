"""Shape-only gap of the nose slices: each outline scaled to KOTOR's size before comparing.

Size is the area between the outline and the slice's depth line. Our outline is scaled about its front point by sqrt(KOTOR's area /
ours), held between 0.75 and 1.33 (a scale at a bound is reported), and both outlines are then compared down to the shallower of
their two depths, so the scaling cannot buy a match by stretching the depth.
python shape.py <slices.json> [source ...]
"""
import json, sys, os, statistics as st
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from check4 import curve_gap

LO, HI = 0.75, 1.33

def area(o, D):
    a = np.asarray(o, float)
    return float(np.trapezoid(a[:, 1] + D, a[:, 0]))

def clip(o, D):
    return [p for p in o if p[1] >= -D - 1e-9]

def shape_gap(k, o, D):
    ak, ao = area(k, D), area(o, D)
    s = float(np.clip(np.sqrt(ak / ao), LO, HI))
    so = [[p[0] * s, p[1] * s] for p in o]
    d = min(D, D * s)
    return curve_gap(clip(k, d), clip(so, d)), s, (s in (LO, HI))

def half(o, side):
    h = sorted(([abs(p[0]), p[1]] for p in o if (p[0] <= 0 if side == 0 else p[0] >= 0)), key=lambda p: p[0])
    return h

def main():
    d = json.load(open(sys.argv[1])); H = d['heads']; srcs = sys.argv[2:] or ['live']
    game = [h for h in H if not H[h]['mod']]
    out = {}
    for l in d['levels']:
        k = l['key']; D = l['depths'][-1]
        # checks 1 and 3's spread for the shape score, on KOTOR's game heads: a head's halves against each other, and two heads
        def hs(h, side):
            return half(H[h]['kotor']['slices'][k]['outline'], side)
        wob = []
        for h in game:
            a, b = hs(h, 0), hs(h, 1)
            if len(a) > 2 and len(b) > 2:
                wob.append(shape_gap([[x, z] for x, z in a], [[x, z] for x, z in b], D)[0])
        spr = []
        for i, a in enumerate(game):
            for b in game[i + 1:]:
                spr.append(shape_gap(H[a]['kotor']['slices'][k]['outline'], H[b]['kotor']['slices'][k]['outline'], D)[0])
        row = {'wobble': st.median(wob), 'spread': st.median(spr)}
        for s in srcs:
            g, sg, sc, bound = [], [], [], 0
            for h in H:
                ko, oo = H[h]['kotor']['slices'][k]['outline'], H[h][s]['slices'][k]['outline']
                if not ko or not oo: continue
                x, scl, b = shape_gap(ko, oo, D)
                g.append(H[h][s]['slices'][k]['gap']); sg.append(x); sc.append(scl); bound += b
            row[s] = {'gap': st.median(g), 'shape': st.median(sg), 'scale': st.median(sc), 'at_bound': bound,
                      'per_head': {h: v for h, v in zip([h for h in H if H[h]['kotor']['slices'][k]['outline'] and H[h][s]['slices'][k]['outline']], zip(g, sg, sc))}}
        out[k] = row
        print(f"{k:13} KOTOR shape wobble {row['wobble']:.2f}, spread {row['spread']:.2f}, ratio {row['spread']/row['wobble']:.1f} | " +
              ' | '.join(f"{s}: gap {row[s]['gap']:.2f} shape {row[s]['shape']:.2f} scale {row[s]['scale']:.2f} ({row[s]['at_bound']} at a bound)" for s in srcs))
    json.dump(out, open(os.path.splitext(sys.argv[1])[0] + '_shape.json', 'w'))

if __name__ == '__main__':
    main()

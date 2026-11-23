"""Where KOTOR's corner and ours sit in the wings slice, in mm out and behind the front, from breaks.py's breaks. python corner_place.py <slices.json>"""
import json, sys, statistics as st
import numpy as np
sys.path.insert(0, '/Users/david/perso/kjk/.claude/worktrees/nose-lower/crates/character_customisation/tools/python/nose_slices')
from breaks import breaks, half, resample
d = json.load(open(sys.argv[1])); H = d['heads']
for src in ['kotor', 'live']:
    xs, zs, turns, fr, none = [], [], [], [], 0
    sh = []
    for h in H:
        if H[h]['mod']: continue
        o = H[h][src]['slices']['wings']['outline']
        for side in (0, 1):
            hh = half(o, side)
            b = [x for x in breaks(hh) if x[1] > 0 and 0.15 <= x[0] <= 0.65]
            if not b: none += 1; continue
            f, t, z = max(b, key=lambda x: x[1])
            p, frac = resample(hh)
            i = int(np.argmin(abs(frac - f)))
            xs.append(p[i][0]); zs.append(-p[i][1]); turns.append(t); fr.append(f)
    print(src, 'sides with a convex corner 15-65%:', len(xs), 'none', none)
    q = lambda v: '%.2f [%.2f..%.2f]' % (st.median(v), np.percentile(v, 25), np.percentile(v, 75))
    print('  x out', q(xs), ' depth', q(zs), ' turn', q(turns), ' frac', q(fr))

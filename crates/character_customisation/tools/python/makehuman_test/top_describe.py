"""What each local slider of a brow set moves, as numbers to name it by (round 3 of the top of the face): where its movement lies (the
centre of its movement, mm in the head frame, and the extent where it moves more than half its largest), and in which direction at +1
(the mean movement there: out from the middle, up, forward). Usage: python -I top_describe.py <brow set>   (env TOPDIR as top_lib)."""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
from top_lib import FR, FSC, LOCAL, TOPDIR

name = sys.argv[1]
S = json.load(open(need(os.path.join(TOPDIR, f"sliders_{name}.json"))))["sliders"]
B = LOCAL(base())
for s in S:
    if s.get("fixed") or s["kind"] == "curve":
        continue
    v = np.array(s["vertices"])
    m = np.array(s["moves"]).reshape(-1, 3) @ FR.T * FSC
    mag = np.linalg.norm(m, axis=1)
    big = mag > 0.5 * mag.max()
    P = B[v]
    c = (P * mag[:, None]).sum(0) / mag.sum()
    d = m[big].copy()
    d[:, 0] *= np.sign(P[big, 0])
    dm = d.mean(0)
    lo, hi = P[big].min(0), P[big].max(0)
    print(f"{s['name']:55s} range {s['low']:6.1f} to {s['high']:5.1f}; centre |x| {np.abs(P[big, 0]).mean():4.0f} y {c[1]:5.0f} z {c[2]:4.0f}; "
          f"moves where y {lo[1]:4.0f} to {hi[1]:4.0f}, |x| {np.abs(P[big, 0]).min():3.0f} to {np.abs(P[big, 0]).max():3.0f}; "
          f"at +1: out {dm[0]:+.2f} up {dm[1]:+.2f} forward {dm[2]:+.2f}")

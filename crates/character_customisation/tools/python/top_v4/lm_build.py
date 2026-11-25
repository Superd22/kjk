"""The landmarks of `fold.py` and `gap.py` on builds whose openings have moved. `lm_build.py <scratch> <folder> <kind> <out.json> [heads...]`
reads `<folder>/<head>_<kind>.obj` and `<folder>/<head>_balls.json` and writes `<scratch>/lm.json` with each side's eyeball centre, rim
and top of the opening read from the build itself. The columns stay where they were. Read against today's landmarks, the fits of link 6
round the new openings reported 16 folds that were not there."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__))]
sys.path.append(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4"))
from common import *
from lm import rim, opening
from eye_target import our_balls
from eye_read import sphere

if __name__ == "__main__":
    S, C, kind, out_path = sys.argv[1:5]
    J = json.load(open(f"{S}/lm.json"))
    heads = sys.argv[5:] or sorted(J)
    out = {}
    for h in heads:
        p = f"{C}/{h}_{kind}.obj"
        if h not in J or not os.path.exists(p) or not os.path.exists(f"{C}/{h}_balls.json"): continue
        j, f, xm = dict(J[h]), frame(h, f"{S}/k0"), J[h]["mirror_x"]
        v, t = obj(p)
        v = f(v)
        for c, rad in our_balls(h, f"{S}/k0", C):
            side = "left" if c[0] > xm else "right"
            R = rim(v, t, sphere(c, rad), c)
            if R is None: continue
            o = opening(c, R, xm, 1 if side == "left" else -1)
            j[f"eye_centre_{side}"], j[f"rim_{side}"], j[f"upper_top_{side}"] = c.tolist(), R.tolist(), o["upper_top"].tolist()
        out[h] = j
    json.dump(out, open(out_path, "w"))

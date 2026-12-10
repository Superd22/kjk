"""Every kept likeness reading of the jaw on one head's mesh, as the loader gives it (KOTOR's, or JAW_OURS, JAW_FIT or JAW_MESH):
`score_one.py <scratch> <head> <out.json>`. The landmarks are found again on that mesh. `ceil_table.py` compares the outputs."""
import sys, json, numpy as np
from common import load
from lm import head, profile_landmarks
from edge import read, corner_angle
from chin import profile, outline_below
from jawline import slices
import seam

S, h, out = sys.argv[1:4]
v, t, xm, p, lines = head(h, f"{S}/k0", f"{S}/k1all", f"{S}/k2all")
J = {"mirror_x": xm, **{k: (None if a is None else np.asarray(a).tolist()) for k, a in p.items()}, **{f"jaw_line_{s}": a.tolist() for s, a in lines.items()}}
v, t = load(h, f"{S}/k0", f"{S}/k1all")
pl = profile_landmarks(v, t, xm)
r = {"lm": J, "chin": profile(v, t, xm)}
for s, sd in (("left", 1), ("right", -1)):
    L, B = slices(J, s)
    r[s] = {"edge": read(v, t, J, s).tolist(), "back": read(v, t, J, s, (0.2, 0.4, 0.6), "back").tolist(),
            "corner25": corner_angle(J, s, 25.0), "seam": seam.read(v, t, J, s).tolist(), "seam path": seam.path(J, s).tolist(),
            "below": outline_below(v, t, xm, pl, sd).tolist(), "slices": L.tolist()}
json.dump(r, open(out, "w"), default=float)

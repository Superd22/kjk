import sys, json, numpy as np
sys.path.insert(0, sys.argv[1])
from common import load
import seam
S = sys.argv[2]; lm = sys.argv[3]; J = json.load(open(lm)); out = {}
for h in sys.argv[5:]:
    v, t = load(h, f"{S}/k0", f"{S}/k1all")
    out[h] = {s: {"edge": seam.read(v, t, J[h], s).tolist(), "path": seam.path(J[h], s).tolist()} for s in ("left", "right")}
json.dump(out, open(sys.argv[4], "w"))

import sys, json, numpy as np
sys.path.insert(0, sys.argv[1])
from lm import head
S = sys.argv[2]; out = {}
try: out = json.load(open(f"{S}/lm.json"))
except FileNotFoundError: pass
for h in sys.argv[3:]:
    v, t, xm, p, lines = head(h, f"{S}/k0", f"{S}/k1all", f"{S}/k2all")
    out[h] = {"mirror_x": xm, **{k: (None if a is None else np.asarray(a).tolist()) for k, a in p.items()}, **{f"jaw_line_{s}": a.tolist() for s, a in lines.items()}}
    print(h, "fold" if p["chin_fold"] is not None else "NO FOLD", flush=True)
json.dump(out, open(f"{S}/lm.json", "w"))

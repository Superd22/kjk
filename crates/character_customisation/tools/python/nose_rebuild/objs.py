import json, sys, numpy as np
S, src, suffix = sys.argv[1:4]
d = np.load(src)
meta = json.load(open(f"{S}/targets/meta.json")); tris = json.load(open(f"{S}/targets/triangles.json"))
P = d["root"] + np.einsum("hk,knc->hnc", d["values"], d["M"])
for h, name in enumerate(meta["heads"]):
    with open(f"{S}/obj/{name}_{suffix}.obj", "w") as f:
        f.writelines(f"v {a:.4f} {b:.4f} {c:.4f}\n" for a, b, c in P[h])
        f.writelines(f"f {a+1} {b+1} {c+1}\n" for a, b, c in tris)

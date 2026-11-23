"""Turned skin triangles of the nose's zone against the root-only build: at each head's values, and on the base at each slider's ends."""
import json, sys, numpy as np
S, src = sys.argv[1:3]
d = np.load(src)
meta = json.load(open(f"{S}/targets/meta.json")); tris = np.array(json.load(open(f"{S}/targets/triangles.json")))
hidden = np.array(meta["hidden"]); zone = np.array(meta["zone"])
sel = tris[(~hidden[tris]).all(1) & (zone[tris] > 0.02).any(1)]
def nrm(p): return np.cross(p[sel[:, 1]] - p[sel[:, 0]], p[sel[:, 2]] - p[sel[:, 0]])
M, V, root = d["M"], d["values"], d["root"]
bad = {}
for h, name in enumerate(meta["heads"]):
    p = root[h] + np.einsum("k,knc->nc", V[h], M)
    c = int(((nrm(root[h]) * nrm(p)).sum(1) < 0).sum())
    if c: bad[name] = c
print("heads with turned triangles at their values:", len(bad), bad)
lo, hi = V.min(0), V.max(0)
names = [x[0] for x in json.load(open(sys.argv[3]))] if len(sys.argv) > 3 else [str(k) for k in range(len(M))]
order = [list(map(tuple, d["handles"])).index(tuple(h)) for h in d["handles"]]
for k in range(len(M)):
    worst = 0
    for v in (lo[k], hi[k]):
        for h in range(len(root)):
            p = root[h] + np.einsum("k,knc->nc", np.where(np.arange(len(M)) == k, v, V[h]), M)
            worst = max(worst, int(((nrm(root[h]) * nrm(p)).sum(1) < 0).sum()))
    print(f"slider {k:2d}: range {lo[k]:6.2f} to {hi[k]:6.2f} mm; most turned triangles on any head with this slider at an end: {worst}")

import json, sys, numpy as np
S, src, names = sys.argv[1], sys.argv[2], sys.argv[3]
d = np.load(src)
meta = json.load(open(f"{S}/targets/meta.json")); tris = np.array(json.load(open(f"{S}/targets/triangles.json")))
hidden = np.array(meta["hidden"]); zone = np.array(meta["zone"])
sel = tris[(~hidden[tris]).all(1) & (zone[tris] > 0.02).any(1)]
def nrm(p): return np.cross(p[sel[:, 1]] - p[sel[:, 0]], p[sel[:, 2]] - p[sel[:, 0]])
M, V, root = d["M"], d["values"], d["root"]
named = {(i, a): nm for nm, i, a in json.load(open(names))}
labels = [named[tuple(h)] for h in d["handles"]]
n0 = [nrm(r) for r in root]
for k in range(len(M)):
    out = []
    for v in (V[:, k].min(), V[:, k].max()):
        cnt = []
        for h in range(len(root)):
            vv = V[h].copy(); vv[k] = v
            cnt.append(int(((n0[h] * nrm(root[h] + np.einsum("k,knc->nc", vv, M))).sum(1) < 0).sum()))
        z = np.zeros(len(M)); z[k] = v
        base = int(((n0[0] * nrm(root[0] + np.einsum("k,knc->nc", z, M))).sum(1) < 0).sum())
        out.append(f"{v:6.2f}: {sum(c > 0 for c in cnt):2d} heads, median {int(np.median(cnt))}, alone on comm_a_f {base}")
    print(f"{labels[k]:20s} low {out[0]}   high {out[1]}")

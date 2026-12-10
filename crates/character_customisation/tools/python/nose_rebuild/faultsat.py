"""Kit-style faults (turned triangles, and neighbours folded past 90 degrees that met under 45) of viewer dumps against live, by place."""
import sys, json, os, numpy as np
S = sys.argv[1]; heads = sys.argv[2].split(","); dumps = sys.argv[3:]
m = json.load(open(f"{S}/targets/meta.json")); ax, o, sc = np.array(m["frame"]["axes"]), np.array(m["frame"]["origin"]), m["frame"]["scale"]
tris = np.fromfile(os.path.expanduser("~/.claude/tools/likeness-fit/hq/parallel/nosefold/data/web/triangles.bin"), "<u4").reshape(-1, 3)
hid = np.array(m["hidden"])[np.array(m["group"])]
skin = ~hid[tris].any(1)
def fn(p):
    f = np.cross(p[tris[:, 1]] - p[tris[:, 0]], p[tris[:, 2]] - p[tris[:, 0]]); return f / (np.linalg.norm(f, axis=1, keepdims=True) + 1e-15)
edges = {}
for k in np.where(skin)[0]:
    a, b, c = tris[k]
    for u, v in ((a, b), (b, c), (c, a)): edges.setdefault((min(u, v), max(u, v)), []).append(k)
pairs = np.array([f for f in edges.values() if len(f) == 2])
L = lambda f: ((np.fromfile(f, "<f4").reshape(len(m["heads"]), -1, 3).astype(float) - o) @ ax.T) * sc
live = L(f"{S}/live.bin")
for d in dumps:
    name, f = d.split("="); D = L(f)
    for h in heads:
        i = m["heads"].index(h); n0 = fn(live[i]); n1 = fn(D[i])
        bad = skin & ((n0 * n1).sum(1) < 0)
        close = (n0[pairs[:, 0]] * n0[pairs[:, 1]]).sum(1) > 0.707
        crossed = close & ((n1[pairs[:, 0]] * n1[pairs[:, 1]]).sum(1) < 0)
        bad[pairs[crossed].ravel()] = True
        c = D[i][tris[bad]].mean(1)
        root = (c[:, 1] > -12) & (np.abs(c[:, 0]) < 14)
        print(f"{name:5s} {h:16s} faults {bad.sum():3d}, at the root {root.sum():3d}", " ".join(f"({x:.0f},{y:.0f})" for x, y, _ in c[root][:12]))

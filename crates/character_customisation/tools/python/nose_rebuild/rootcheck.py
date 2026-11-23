"""How far each build's root is from KOTOR's: the front-most skin on the cuts x = 0.3 and x = 4 mm, every 2 mm from 6 mm below the eye
line to 6 mm above it, for every head. Builds are viewer dumps; KOTOR is read from the free-fit .obj files."""
import sys, json, numpy as np
S = sys.argv[1]
m = json.load(open(f"{S}/targets/meta.json")); ax, o, sc = np.array(m["frame"]["axes"]), np.array(m["frame"]["origin"]), m["frame"]["scale"]
import os
tris = np.fromfile(os.path.expanduser("~/.claude/tools/likeness-fit/hq/parallel/nosefold/data/web/triangles.bin"), "<u4").reshape(-1, 3)
YS, XS = np.arange(-6, 7, 2), tuple(float(x) for x in os.environ.get("CUT_XS", "0.3,4").split(","))
def cuts(P):
    out = np.full((len(XS), len(YS)), np.nan)
    c = P.mean(1)
    P = P[(np.abs(c[:, 0]) < 12) & (np.abs(c[:, 1]) < 12)]
    for i, X in enumerate(XS):
        for tri in P:
            xs = tri[:, 0] - X
            if xs.min() > 0 or xs.max() < 0: continue
            pts = []
            for a, b in ((0, 1), (1, 2), (2, 0)):
                if (xs[a] <= 0) != (xs[b] <= 0):
                    s = xs[a] / (xs[a] - xs[b]); pts.append(tri[a] + s * (tri[b] - tri[a]))
            if len(pts) < 2: continue
            p, q = pts[0], pts[1]
            for j, y in enumerate(YS):
                if (p[1] - y) * (q[1] - y) > 0 or p[1] == q[1]: continue
                z = p[2] + (y - p[1]) / (q[1] - p[1]) * (q[2] - p[2])
                if not z <= out[i, j]: out[i, j] = z
    return out
def obj(f):
    v = np.array([[float(a) for a in l.split()[1:4]] for l in open(f) if l.startswith("v ")])
    return v.reshape(-1, 3, 3)
builds = {name: np.fromfile(f, "<f4").reshape(len(m["heads"]), -1, 3).astype(float) for name, f in (a.split("=") for a in sys.argv[2:])}
res = {k: [] for k in builds}
for h, name in enumerate(m["heads"]):
    k = cuts(obj(f"{S}/obj/{name}_kotor.obj"))
    for b, D in builds.items():
        p = ((D[h] - o) @ ax.T) * sc
        res[b].append(np.nanmean(np.abs(cuts(p[tris]) - k)))
for b, r in res.items():
    r = np.array(r)
    print(f"{b:6s} root's mean distance from KOTOR's: median {np.nanmedian(r):.2f} mm, 90th percentile {np.nanpercentile(r, 90):.2f}, heads over 1 mm {np.sum(r > 1)}; worst " + ", ".join(f"{m['heads'][i]} {r[i]:.1f}" for i in np.argsort(-np.nan_to_num(r))[:5]))

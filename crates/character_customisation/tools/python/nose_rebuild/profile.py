"""The front-most skin on the cut x = X (mm), every 1 mm of height, for chosen .obj files."""
import sys, numpy as np
X = float(sys.argv[1]); files = sys.argv[2:]
def load(f):
    v, t = [], []
    for l in open(f):
        if l.startswith("v "): v.append([float(a) for a in l.split()[1:4]])
        elif l.startswith("f "): t.append([int(a) - 1 for a in l.split()[1:4]])
    return np.array(v), np.array(t)
def cut(v, t, y):
    best = -np.inf
    P = v[t]
    for tri in P:
        xs = tri[:, 0] - X
        if xs.min() > 0 or xs.max() < 0: continue
        pts = []
        for a, b in ((0, 1), (1, 2), (2, 0)):
            if (xs[a] <= 0) != (xs[b] <= 0) or xs[a] == 0:
                s = xs[a] / (xs[a] - xs[b]) if xs[a] != xs[b] else 0
                pts.append(tri[a] + s * (tri[b] - tri[a]))
        if len(pts) < 2: continue
        p, q = pts[0], pts[1]
        if (p[1] - y) * (q[1] - y) > 0: continue
        s = (y - p[1]) / (q[1] - p[1]) if q[1] != p[1] else 0
        best = max(best, p[2] + s * (q[2] - p[2]))
    return best
meshes = [load(f) for f in files]
print("   y " + " ".join(f"{f.split('_')[-1][:-4]:>7s}" for f in files))
for y in range(14, -13, -1):
    print(f"{y:4d} " + " ".join(f"{cut(v, t, y):7.1f}" for v, t in meshes))

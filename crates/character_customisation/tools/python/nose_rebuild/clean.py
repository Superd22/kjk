"""Cleans the free fits: each fit's surface is kept, but its vertices are re-placed on it with a smooth slide along the skin.

The fit pulls each vertex to the nearest point of KOTOR's skin, so how far a vertex slides along the skin is arbitrary, and that noise
folds triangles once the fits are mixed into sliders. Here the movement across the skin is kept, the slide along it is smoothed over
the mesh, and each vertex is then put back on the fit's surface.

Usage: clean.py <rebuild dir> <stage lambda> <rounds>; writes targets/<head>.clean.f32 (the cleaned fit, merged vertices, mm).
"""
import json
import sys
import numpy as np
from scipy.spatial import cKDTree

S, STAGE, ROUNDS = sys.argv[1], float(sys.argv[2]), int(sys.argv[3])
meta = json.load(open(f"{S}/targets/meta.json"))
tris = np.array(json.load(open(f"{S}/targets/triangles.json")))
n, heads, lams = meta["merged"], meta["heads"], meta["lambdas"]
hidden, held, zone = np.array(meta["hidden"]), np.array(meta["held"]), np.array(meta["zone"])
free = (zone > 0.02) & ~held
skin = tris[~hidden[tris].any(1)]
nb = [[] for _ in range(n)]
for a, b, c in tris:
    for u, v in ((a, b), (b, c), (c, a)):
        if v not in nb[u]:
            nb[u].append(v)
            nb[v].append(u)
rows = np.repeat(np.arange(n), [len(x) for x in nb])
cols = np.concatenate([np.array(x, dtype=int) for x in nb])
deg = np.array([max(len(x), 1) for x in nb], dtype=float)


def normals(p):
    out = np.zeros_like(p)
    fn = np.cross(p[tris[:, 1]] - p[tris[:, 0]], p[tris[:, 2]] - p[tris[:, 0]])
    for c in range(3):
        np.add.at(out, tris[:, c], fn)
    return out / (np.linalg.norm(out, axis=1, keepdims=True) + 1e-12)


def project(q, p, ids):
    """The nearest points of the surface p (its skin triangles) to the points q[ids]."""
    tri = p[skin]
    tree = cKDTree(tri.mean(1))
    _, near = tree.query(q[ids], k=16)
    out = q.copy()
    for row, i in enumerate(ids):
        best, bd = q[i], np.inf
        for t in near[row]:
            a, b, c = tri[t]
            # nearest point on the triangle, by clamping the barycentric solution onto its edges when outside
            ab, ac, ap = b - a, c - a, q[i] - a
            m = np.array([[ab @ ab, ab @ ac], [ab @ ac, ac @ ac]])
            try:
                u, v = np.linalg.solve(m, [ab @ ap, ac @ ap])
            except np.linalg.LinAlgError:
                continue
            if u >= 0 and v >= 0 and u + v <= 1:
                x = a + u * ab + v * ac
            else:
                cands = []
                for s0, s1 in ((a, b), (b, c), (c, a)):
                    e = s1 - s0
                    t_ = np.clip((q[i] - s0) @ e / (e @ e + 1e-12), 0, 1)
                    cands.append(s0 + t_ * e)
                x = min(cands, key=lambda y: ((y - q[i]) ** 2).sum())
            d = ((x - q[i]) ** 2).sum()
            if d < bd:
                best, bd = x, d
        out[i] = best
    return out


untangled = {}
for h in heads:
    X = np.fromfile(f"{S}/targets/{h}.f32", dtype="<f4").reshape(-1, n, 3).astype(float)
    root, fit = X[1], X[2 + lams.index(STAGE)]
    nr = normals(root)
    d = fit - root
    dn = (d * nr).sum(1, keepdims=True) * nr
    dt = d - dn
    for _ in range(ROUNDS):
        avg = np.zeros_like(dt)
        np.add.at(avg, rows, dt[cols])
        avg /= deg[:, None]
        dt = np.where(free[:, None], 0.5 * dt + 0.5 * avg, dt)
    q = root + dn + dt
    ids = np.where(free & ~hidden)[0]
    out = project(q, fit, ids)
    out[hidden] = (root + dn + dt)[hidden]
    # untangle: around each skin triangle the fit turned over, the movement is replaced by its neighbours' mean until none is turned
    sel = (~hidden[tris]).all(1) & (zone[tris] > 0.02).any(1)
    n0 = np.cross(root[tris[:, 1]] - root[tris[:, 0]], root[tris[:, 2]] - root[tris[:, 0]])
    for it in range(200):
        n1 = np.cross(out[tris[:, 1]] - out[tris[:, 0]], out[tris[:, 2]] - out[tris[:, 0]])
        bad = sel & ((n0 * n1).sum(1) <= 0)
        if not bad.any():
            break
        verts = np.unique(tris[bad])
        ring = np.unique(np.concatenate([verts] + [np.array(nb[v], dtype=int) for v in verts]))
        ring = ring[free[ring]]
        mv = out - root
        avg = np.zeros_like(mv)
        np.add.at(avg, rows, mv[cols])
        avg /= deg[:, None]
        out[ring] = root[ring] + 0.5 * mv[ring] + 0.5 * avg[ring]
    untangled[h] = (it, int(bad.sum()))
    out.astype("<f4").tofile(f"{S}/targets/{h}.clean.f32")
print("cleaned", len(heads), "heads; rounds of untangling and triangles left turned:", {h: v for h, v in untangled.items() if v[0]})

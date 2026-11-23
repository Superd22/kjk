"""Prototype of a build step that untangles the nose after its sliders, and its effect on folds, slices and shape.

Faults are counted as the kit's checker counts them: a skin triangle whose normal turned by more than 90 degrees from the head before
the sliders, or two neighbouring triangles that met at under 45 degrees and now meet at more than 90. Around each fault the vertices
move toward their neighbours' middle: along the skin first, then, if that has not cleared it, in every direction.

Usage: untangle.py <rebuild dir> <design.npz> <out.npz> [<head,head>: print per head]
"""
import json
import sys
import numpy as np

S, src, out = sys.argv[1:4]
d = dict(np.load(src))
meta = json.load(open(f"{S}/targets/meta.json"))
tris = np.array(json.load(open(f"{S}/targets/triangles.json")))
n = meta["merged"]
hidden, held, zone = np.array(meta["hidden"]), np.array(meta["held"]), np.array(meta["zone"])
free = (zone > 0.02) & ~held
near = (~hidden[tris]).all(1) & (zone[tris] > 0.02).all(1)
ids = np.where(near)[0]
edges = {}
for k in ids:
    a, b, c = tris[k]
    for u, v in ((a, b), (b, c), (c, a)):
        edges.setdefault((min(u, v), max(u, v)), []).append(k)
pairs = np.array([f for f in edges.values() if len(f) == 2])
nb = [set() for _ in range(n)]
for a, b, c in tris:
    nb[a] |= {b, c}; nb[b] |= {a, c}; nb[c] |= {a, b}
nbl = [np.array(sorted(x), dtype=int) for x in nb]


def face_n(p):
    f = np.cross(p[tris[:, 1]] - p[tris[:, 0]], p[tris[:, 2]] - p[tris[:, 0]])
    return f / (np.linalg.norm(f, axis=1, keepdims=True) + 1e-15)


def faults(p, n0, close):
    nn = face_n(p)
    bad = np.zeros(len(tris), bool)
    bad[ids] = (nn[ids] * n0[ids]).sum(1) < 0
    pa = pairs[close]
    crossed = (nn[pa[:, 0]] * nn[pa[:, 1]]).sum(1) < 0
    bad[pa[crossed].ravel()] = True
    return bad


def untangle(p, before, rounds=60):
    n0 = face_n(before)
    close = (n0[pairs[:, 0]] * n0[pairs[:, 1]]).sum(1) > 0.707
    p = p.copy()
    for it in range(rounds):
        bad = faults(p, n0, close)
        if not bad.any():
            return p, it, 0
        verts = np.unique(tris[bad])
        ring = np.unique(np.concatenate([verts] + [nbl[v] for v in verts]))
        ring = ring[free[ring]]
        vn = np.zeros_like(p)
        fn = np.cross(p[tris[:, 1]] - p[tris[:, 0]], p[tris[:, 2]] - p[tris[:, 0]])
        for c in range(3):
            np.add.at(vn, tris[:, c], fn)
        vn /= np.linalg.norm(vn, axis=1, keepdims=True) + 1e-15
        mid = np.array([p[nbl[v]].mean(0) for v in ring])
        step = mid - p[ring]
        if it < rounds // 2:
            step -= (step * vn[ring]).sum(1, keepdims=True) * vn[ring]
        p[ring] += 0.5 * step
    return p, rounds, int(faults(p, n0, close).sum())


M, V, root = d["M"], d["values"], d["root"]
heads = meta["heads"]
before_f, after_f, moved = [], [], []
P = []
for h in range(len(root)):
    p = root[h] + np.einsum("k,knc->nc", V[h], M)
    n0 = face_n(root[h])
    close = (n0[pairs[:, 0]] * n0[pairs[:, 1]]).sum(1) > 0.707
    before_f.append(int(faults(p, n0, close).sum()))
    q, it, left = untangle(p, root[h])
    after_f.append(left)
    moved.append(np.linalg.norm(q - p, axis=1).max())
    P.append(q)
print(f"at the heads' values: faults on {sum(b > 0 for b in before_f)} heads ({sum(before_f)}) before, {sum(a > 0 for a in after_f)} heads ({sum(after_f)}) after; largest move of the untangle {max(moved):.2f} mm, median over heads that needed it {np.median([m for m in moved if m > 0] or [0]):.2f} mm")
# each slider at each end on every head
worst = []
for k in range(len(M)):
    for v in (V[:, k].min(), V[:, k].max()):
        b_heads = a_heads = 0
        mv = 0
        for h in range(len(root)):
            vv = V[h].copy(); vv[k] = v
            p = root[h] + np.einsum("k,knc->nc", vv, M)
            n0 = face_n(root[h])
            close = (n0[pairs[:, 0]] * n0[pairs[:, 1]]).sum(1) > 0.707
            if faults(p, n0, close).any():
                b_heads += 1
                q, it, left = untangle(p, root[h])
                a_heads += left > 0
                mv = max(mv, np.linalg.norm(q - p, axis=1).max())
        worst.append((k, v, b_heads, a_heads, mv))
for k, v, b, a, mv in worst:
    print(f"slider {k:2d} at {v:6.2f}: faults on {b:2d} heads before, {a:2d} after; largest move {mv:.2f} mm")
d["built"] = np.array(P)
np.savez(out, **d)

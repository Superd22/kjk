"""Shared reading for the zone between the eyes' inner corners: KOTOR's skin and ours in the head frame (mm), and each eye's inner
corner. The eye line is y = 0, x runs to the head's left, and z points forward."""
import json, os, numpy as np
from collections import Counter, defaultdict

TRIS = np.fromfile(os.path.expanduser("~/.claude/tools/likeness-fit/hq/parallel/nosefold/data/web/triangles.bin"), "<u4").reshape(-1, 3)


def meta(S):
    m = json.load(open(f"{S}/targets/meta.json"))
    return m, np.array(m["frame"]["axes"]), np.array(m["frame"]["origin"]), m["frame"]["scale"]


def kotor(folder, h):
    """KOTOR's skin as triangles (n, 3, 3), from an .obj file written by nose_ceiling or zone_kotor."""
    v, t = [], []
    for l in open(f"{folder}/{h}_kotor.obj"):
        if l.startswith("v "): v.append([float(a) for a in l.split()[1:4]])
        elif l.startswith("f "): t.append([int(a) - 1 for a in l.split()[1:4]])
    return np.array(v)[np.array(t)]


def skin_triangles(n):
    """Our head's skin: the largest connected piece. The eyes and their lid pieces are pieces of their own."""
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import connected_components
    r, c = np.r_[TRIS[:, 0], TRIS[:, 1], TRIS[:, 2]], np.r_[TRIS[:, 1], TRIS[:, 2], TRIS[:, 0]]
    _, lab = connected_components(coo_matrix((np.ones(len(r)), (r, c)), shape=(n, n)), directed=False)
    skin = np.bincount(lab[TRIS[:, 0]]).argmax()
    return TRIS[lab[TRIS[:, 0]] == skin], lab, skin


def builds(S, specs):
    m, ax, o, sc = meta(S)
    out = {}
    for spec in specs:
        name, f = spec.split("=")
        D = np.fromfile(f, "<f4").reshape(len(m["heads"]), -1, 3).astype(float)
        out[name] = ((D - o) @ ax.T) * sc
    return out


def kotor_corners(P):
    """Each eye's inner corner on KOTOR's skin: the innermost point of the largest open loop on that side, the eye's hole."""
    key = lambda q: tuple(np.round(q, 3))
    E = Counter()
    for t in P:
        for a, b in ((0, 1), (1, 2), (2, 0)):
            E[tuple(sorted((key(t[a]), key(t[b]))))] += 1
    adj = defaultdict(set)
    for (a, b), c in E.items():
        if c == 1:
            adj[a].add(b); adj[b].add(a)
    seen, loops = set(), []
    for s in adj:
        if s in seen: continue
        stack, comp = [s], []
        seen.add(s)
        while stack:
            q = stack.pop(); comp.append(q)
            for r in adj[q]:
                if r not in seen:
                    seen.add(r); stack.append(r)
        loops.append(np.array(comp))
    out = []
    for side in (-1, 1):
        best = None
        for L in loops:
            c = L.mean(0)
            if not (8 < c[0] * side < 45 and abs(c[1]) < 15): continue
            size = np.ptp(L[:, 0])
            if best is None or size > best[0]: best = (size, L)
        if best is None:
            out.append(None); continue
        L = best[1]
        out.append(L[np.argmin(np.abs(L[:, 0]))])
    return out


def our_corners(p, lab, skin):
    """Each eye's inner corner on our head: the innermost point of the eye's own piece (its lid pieces included)."""
    out = []
    for side in (-1, 1):
        sel = (lab != skin) & (p[:, 0] * side > 5) & (p[:, 0] * side < 45) & (np.abs(p[:, 1]) < 15) & (p[:, 2] > -30)
        q = p[sel]
        out.append(q[np.argmin(np.abs(q[:, 0]))] if len(q) else None)
    return out

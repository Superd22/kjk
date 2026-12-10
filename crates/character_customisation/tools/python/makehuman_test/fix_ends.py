"""Repairs the local nose sliders' shapes at their ends (version 4, section 10, item 6: a fault at an end is fixed in the slider's shape, as
the jaw's FIELD_FIX does). The sliders are added after the build's smoothing, so a slider at value v is exactly the head at rest plus v
times its movement, and the ends can be read here without the viewer.

For each slider of the file that is not fixed, at its low and its high end: the angle between every two neighbouring skin triangles is
compared with the head at rest. Where it rises by more than LIMIT degrees, or a triangle turns, the movement is averaged with its
neighbours over the two rings round the crease, for ROUNDS rounds at most. Only vertices the slider already moves are changed, so it stays
in its own part.

Usage: python -I fix_ends.py <rest build .bin> <sliders.json>   (rewrites the file; env LIMIT, default 40, ROUNDS, default 60)"""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

rest_f, sl_f = sys.argv[1:3]
LIMIT = float(os.environ.get("LIMIT", "40"))
ROUNDS = int(os.environ.get("ROUNDS", "60"))
R0 = f32(rest_f)
T = tris()
skin = u8("skin").astype(bool)
FT = T[skin[T].all(1)]
group = np.fromfile(need(os.path.join(INPUT, "group.bin")), np.uint32).astype(np.int64)
edges = {}
for t, tri in enumerate(FT):
    for a, b in ((0, 1), (1, 2), (2, 0)):
        edges.setdefault(tuple(sorted((tri[a], tri[b]))), []).append(t)
PAIRS = np.array([v for v in edges.values() if len(v) == 2])
nb = [set() for _ in range(VC)]
for a, b, c in T:
    nb[a] |= {b, c}; nb[b] |= {a, c}; nb[c] |= {a, b}
# copies of one vertex along the texture seams move together: neighbours are shared through the merged vertex
gm = {}
for v, g in enumerate(group):
    gm.setdefault(g, []).append(v)
nbm = [np.array(sorted(set().union(*(nb[u] for u in gm[group[v]])) - {v})) for v in range(VC)]


def normals(V):
    n = np.cross(V[FT[:, 1]] - V[FT[:, 0]], V[FT[:, 2]] - V[FT[:, 0]])
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-15)


n0 = normals(R0)
d0 = np.degrees(np.arccos(np.clip((n0[PAIRS[:, 0]] * n0[PAIRS[:, 1]]).sum(1), -1, 1)))


def faults(m, v):
    n = normals(R0 + v * m)
    rise = np.degrees(np.arccos(np.clip((n[PAIRS[:, 0]] * n[PAIRS[:, 1]]).sum(1), -1, 1))) - d0
    bad = set(FT[PAIRS[rise > LIMIT]].ravel().tolist()) | set(FT[(n * n0).sum(1) < 0].ravel().tolist())
    return bad, float(rise.max()), int(((n * n0).sum(1) < 0).sum())


d = json.load(open(need(sl_f)))
for s in d["sliders"]:
    if s.get("fixed") or s.get("keys"):
        continue
    m = np.zeros((VC, 3)); vid = np.array(s["vertices"]); m[vid] = np.array(s["moves"]).reshape(-1, 3)
    moving = np.abs(m).max(1) > 0
    before = [faults(m, v)[1:] for v in (s["low"], s["high"])]
    for r in range(ROUNDS):
        bad = set()
        for v in (s["low"], s["high"]):
            bad |= faults(m, v)[0]
        if not bad:
            break
        ring = set(bad)
        for _ in range(2):
            ring |= set(np.concatenate([nbm[u] for u in ring]).tolist())
        ring = np.array(sorted(u for u in ring if moving[u]))
        avg = np.array([m[nbm[u]].mean(0) for u in ring])
        m[ring] = 0.5 * m[ring] + 0.5 * avg
        for g in set(group[ring].tolist()):
            m[gm[g]] = m[gm[g]].mean(0)
    after = [faults(m, v)[1:] for v in (s["low"], s["high"])]
    keep = np.nonzero(np.abs(m).max(1) > 1e-8)[0]
    s["vertices"], s["moves"] = keep.tolist(), [round(float(x), 8) for x in m[keep].ravel()]
    print(f"{s['name']:26s} ends {s['low']:6.2f} / {s['high']:5.2f}: crease, turned {before} -> {after} after {r + 1} rounds")
json.dump(d, open(sl_f, "w"))

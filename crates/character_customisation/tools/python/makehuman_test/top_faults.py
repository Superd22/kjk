"""Faults of finished builds of the top of the face on the brow's split mesh (made from jaw_faults.py): turned triangles against the same
head's build with the set at rest (against the shared base, the eye's construction turns thousands round the opening), and the largest rise of the angle between two neighbouring triangles (the crease) against the same head's build with the set at rest,
on the visible skin of the feature and the skin within 15 mm of it. The new vertices of the finer triangles are placed as the viewer places
them (top_lib.py). Slivers, triangles under 0.05 mm^2 on the shared base, are left out: the old chain found their turning cannot be seen.

Usage: python -I top_faults.py <build dir> <rest dir> [out.json]   (env TOPSET, TOPDIR as for top_solve.py)
out.json gets the vertices of every turned triangle and of every crease rise over 45 degrees on any head."""
import json, os, sys
import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import dijkstra
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from top_lib import *

bdir, rdir = sys.argv[1:3]
T = triangles()
ref = ext_all(base(), np.zeros((NS, 3)))
T = T[~HIDDEN[T].any(1)]
e = np.unique(np.sort(np.r_[T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]], 1), axis=0)
G = coo_matrix((np.linalg.norm(ref[e[:, 0]] - ref[e[:, 1]], axis=1), (e[:, 0], e[:, 1])), shape=(N, N)).tocsr()
near = dijkstra(G + G.T, indices=vid, min_only=True) <= 15
FT = T[near[T].all(1)]
area = 0.5 * np.linalg.norm(np.cross(ref[FT[:, 1]] - ref[FT[:, 0]], ref[FT[:, 2]] - ref[FT[:, 0]]), axis=1)
FT = FT[area >= 0.05]
edges = {}
for t, tri in enumerate(FT):
    for a, b in ((0, 1), (1, 2), (2, 0)):
        edges.setdefault(tuple(sorted((tri[a], tri[b]))), []).append(t)
PAIRS = np.array([v for v in edges.values() if len(v) == 2])


def normals(V):
    n = np.cross(V[FT[:, 1]] - V[FT[:, 0]], V[FT[:, 2]] - V[FT[:, 0]])
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-15)


def angles(n):
    return np.degrees(np.arccos(np.clip((n[PAIRS[:, 0]] * n[PAIRS[:, 1]]).sum(1), -1, 1)))


n_base = normals(ref)


def build(d, h):
    m = json.load(open(need(os.path.join(d, "meta.json"))))
    km = [f"{x['feature']}:{x['name']}" for x in m["meta"]]
    return ext_all(f32(os.path.join(d, f"{h}.bin")), extra_for(dict(zip(km, m["values"][h]))))


rows, bad = [], set()
for h in THEADS:
    V, V0 = build(bdir, h), build(rdir, h)
    n, n0 = normals(V), normals(V0)
    # turned against the same head at rest: the eye's construction already turns the skin round the opening against the shared base
    tu = (n * n0).sum(1) < 0
    rise = angles(n) - angles(n0)
    bad |= set(FT[tu].ravel().tolist()) | set(FT[PAIRS[rise > 45]].ravel().tolist())
    k = int(np.argmax(rise))
    rows.append((h, int(tu.sum()), float(rise[k]), ref[FT[PAIRS[k, 0]]].mean(0)))
tu = [r[1] for r in rows]
print(f"{bdir}: turned triangles {sum(tu)} on {sum(t > 0 for t in tu)} heads; crease rise over 45 degrees on {sum(r[2] > 45 for r in rows)} heads")
for r in sorted(rows, key=lambda r: -r[2])[:8]:
    print(f"  {r[0]:20s} turned {r[1]:3d}  crease rise {r[2]:5.1f} deg at ({r[3][0]:.0f}, {r[3][1]:.0f}, {r[3][2]:.0f}) mm")
if len(sys.argv) > 3:
    json.dump(sorted(bad), open(sys.argv[3], "w"))
    json.dump([{"head": r[0], "turned": r[1], "rise": r[2], "at": r[3].tolist()} for r in rows], open(sys.argv[3].replace(".json", "_rows.json"), "w"))

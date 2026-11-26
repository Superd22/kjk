"""Faults of finished jaw builds on the jaw's split mesh: turned triangles against the shared base, and the largest rise of the angle between
two neighbouring triangles (the crease) against the same head's build with the jaw at rest, on the skin of the jaw's parts and the skin
within 15 mm of them. The new vertices of the finer triangles are placed as the viewer places them (jaw_lib.py).

Usage: python -I jaw_faults.py <build dir> <rest dir> [out.json]   (env JAWSET, JAWDIR as for jaw_solve.py)
out.json gets the vertices of every turned triangle and of every crease rise over 45 degrees on any head, for jaw_add.py's FAULTS."""
import json, os, sys
import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import dijkstra
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from jaw_lib import *

bdir, rdir = sys.argv[1:3]
T = triangles()
ref = ext_all(base(), np.zeros((NS, 3)))
e = np.unique(np.sort(np.r_[T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]], 1), axis=0)
G = coo_matrix((np.linalg.norm(ref[e[:, 0]] - ref[e[:, 1]], axis=1), (e[:, 0], e[:, 1])), shape=(N, N)).tocsr()
near = dijkstra(G + G.T, indices=np.nonzero(lab >= 1)[0], min_only=True) <= 15
hid = np.r_[~u8("skin").astype(bool)[first], np.zeros(NS, bool)]
hid[N0:] = hid[PARM].any(1)
FT = T[near[T].all(1) & ~hid[T].any(1)]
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
    vals = dict(zip(km, m["values"][h]))
    vals.update({f"{x['feature']}:{x['name']}": 1.0 for x in m["meta"] if x.get("fixed")})
    extra = sum((vals[k] * e for k, e in EXTRA.items() if k in vals), np.zeros((NS, 3)))
    return ext_all(f32(os.path.join(d, f"{h}.bin")), extra)


rows, bad = [], set()
for h in heads():
    V, V0 = build(bdir, h), build(rdir, h)
    n = normals(V)
    turned = int(((n * n_base).sum(1) < 0).sum())
    rise = angles(n) - angles(normals(V0))
    bad |= set(FT[(n * n_base).sum(1) < 0].ravel().tolist()) | set(FT[PAIRS[rise > 45]].ravel().tolist())
    k = int(np.argmax(rise))
    rows.append((h, turned, float(rise[k]), ref[FT[PAIRS[k, 0]]].mean(0)))
tu = [r[1] for r in rows]
print(f"{bdir}: turned triangles {sum(tu)} on {sum(t > 0 for t in tu)} heads; crease rise over 45 degrees on {sum(r[2] > 45 for r in rows)} heads")
for r in sorted(rows, key=lambda r: -r[2])[:8]:
    print(f"  {r[0]:20s} turned {r[1]:3d}  crease rise {r[2]:5.1f} deg at ({r[3][0]:.0f}, {r[3][1]:.0f}, {r[3][2]:.0f}) mm")
if len(sys.argv) > 3:
    json.dump(sorted(bad), open(sys.argv[3], "w"))

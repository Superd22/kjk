"""Step 4: the ends test. Reads builds made by mhbuild.mjs's JOBS mode against the build with every slider at rest (the job "zero").

Per build:
crease    the largest rise, over the rest build, of the angle between two neighbouring skin triangles of the face (degrees)
crease_at where that crease is, as the zone of its vertex
turned    skin triangles of the face whose normal turned by more than 90 degrees against the rest build
peak      the largest movement of any vertex (mm)
outside   the largest movement of a vertex outside the slider's own zone and more than 10 mm from it (mm)
far       how far from the slider's own zone a vertex still moves 10% of the peak (mm)
asym      the largest difference between a vertex's movement and its MakeHuman mirror partner's movement mirrored (mm). Only the sliders
          that MakeHuman made symmetric are read; the "Position (in / out)" and the asymmetry sliders move one side on purpose.

Usage: python -I ends.py <jobs.json> <builds dir> <out.json>   (each job carries "label" and "zone": nose or mouth)"""
import json, os, sys
import numpy as np
from scipy.spatial import cKDTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

jobs_f, bdir, out_f = sys.argv[1:4]
jobs = json.load(open(need(jobs_f)))
Z = zones()
T = tris()
B = base()
skin = u8("skin").astype(bool)
front = np.isin(Z, ["forehead", "brows", "around the eyes", "nose", "cheeks", "mouth", "chin", "jaw", "eye area"])
# the face's skin triangles: all three corners on skin, at least one in a face zone
FT = T[skin[T].all(1) & front[T].any(1)]
edges = {}
for t, tri in enumerate(FT):
    for a, b in ((0, 1), (1, 2), (2, 0)):
        edges.setdefault(tuple(sorted((tri[a], tri[b]))), []).append(t)
PAIRS = np.array([v for v in edges.values() if len(v) == 2])
# MakeHuman's mirror partner of each vertex, from MakeHuman's own symmetric head
raw = np.array(json.load(open(need(os.path.join(DATA, "likeness/head.json"))))["pos"]).reshape(-1, 3)
d, MIRROR = cKDTree(raw).query(raw * [-1, 1, 1])
if np.median(d) > 1e-5:
    raise SystemExit("MakeHuman's raw head is not symmetric; the mirror pairs cannot be read")
ZONE_OF = {"nose": Z == "nose", "mouth": Z == "mouth"}
DIST = {k: cKDTree(B[m]).query(B)[0] * 1000 for k, m in ZONE_OF.items()}


def normals(V):
    n = np.cross(V[FT[:, 1]] - V[FT[:, 0]], V[FT[:, 2]] - V[FT[:, 0]])
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-15)


def dihedral(n):
    return np.degrees(np.arccos(np.clip((n[PAIRS[:, 0]] * n[PAIRS[:, 1]]).sum(1), -1, 1)))


R0 = f32(os.path.join(bdir, next(j["name"] for j in jobs if j["label"] == "zero") + ".bin"))
n0 = normals(R0)
d0 = dihedral(n0)
rows = []
for j in jobs:
    if j["label"] == "zero":
        continue
    E = f32(os.path.join(bdir, j["name"] + ".bin"))
    m = (E - R0) * 1000
    mag = np.linalg.norm(m, axis=1)
    n = normals(E)
    rise = dihedral(n) - d0
    k = int(np.argmax(rise))
    at = Z[FT[PAIRS[k, 0]][0]]
    dz = DIST[j["zone"]]
    peak = float(mag.max())
    row = {"label": j["label"], "values": j["values"], "crease": float(rise.max()), "crease_at": str(at),
           "turned": int(((n * n0).sum(1) < 0).sum()), "peak": peak,
           "outside": float(mag[dz > 10].max()) if (dz > 10).any() else 0.0,
           "far": float(dz[mag > 0.1 * peak].max()) if peak > 0 else 0.0}
    mm = m[MIRROR] * [-1, 1, 1]
    row["asym"] = float(np.linalg.norm(m - mm, axis=1)[skin].max())
    rows.append(row)
json.dump(rows, open(out_f, "w"), indent=1)
print(f"{len(rows)} builds read into {out_f}")

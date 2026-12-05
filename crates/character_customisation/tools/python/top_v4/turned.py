"""Where the split fits of `top_ceiling` turn triangles over. `JAW_SPLIT=<fits> turned.py <fits> <out.json> [mesh]`.

A triangle is turned when it faces the other way on the fit (`<head>_split1_l10.obj`, or any mesh given as a path with `{h}` for the
head, such as a target) than on the build the fit started from (`<head>_start.obj`, with the split's new vertices at their parents' midpoints). Only the skin's visible triangles count.
Slivers, the triangles under 0.05 mm² on the start, are counted apart: the new opening pinches them at the eye corners, and turning one
cannot be seen. Each other turned triangle is placed in the shared head frame (mm, the eyes' line at y = 0) and given its zone of `mesh::ZONES`, and the turned
triangles of a head are grouped into patches that share a vertex."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
import numpy as np
from common import obj
from jaw_design_frame import HIDDEN, TRIS, LOCAL, EXT, N0

FITS, OUT = sys.argv[1:3]
MESH = sys.argv[3] if len(sys.argv) > 3 else f"{FITS}/{{h}}_split1_l10.obj"
ZONES = ["none", "forehead", "brows", "around the eyes", "nose", "cheeks", "mouth", "jaw", "neck"]
label = np.array(json.load(open(f"{FITS}/flags.json"))["label"])
heads = sorted(h for h in (f[:-len("_start.obj")] for f in os.listdir(FITS) if f.endswith("_start.obj")) if os.path.exists(MESH.format(h=h)))
vis = ~HIDDEN[TRIS].any(1)


def normals(p):
    return np.cross(p[TRIS[:, 1]] - p[TRIS[:, 0]], p[TRIS[:, 2]] - p[TRIS[:, 0]])


def patches(tris):
    """The turned triangles grouped by shared vertices."""
    left, out = list(range(len(tris))), []
    while left:
        group = [left.pop(0)]
        verts = set(tris[group[0]])
        grew = True
        while grew:
            grew = False
            for k in list(left):
                if verts & set(tris[k]):
                    group.append(k); verts |= set(tris[k]); left.remove(k); grew = True
        out.append(group)
    return out


res, slivers = {}, {}
for h in heads:
    start = LOCAL(EXT(obj(f"{FITS}/{h}_start.obj")[0]))
    fit = LOCAL(obj(MESH.format(h=h))[0])
    flip = ((normals(start) * normals(fit)).sum(1) < 0) & vis
    sliver = np.linalg.norm(normals(start), axis=1) / 2 < 0.05
    slivers[h] = int((flip & sliver).sum())
    bad = np.flatnonzero(flip & ~sliver)
    if not len(bad): continue
    res[h] = []
    for g in patches([tuple(TRIS[t]) for t in bad]):
        v = np.unique(TRIS[bad[g]])
        c = start[v].mean(0)
        zone = ZONES[int(np.bincount([label[i] for i in v if i < N0] or [0]).argmax())]
        res[h].append({"triangles": len(g), "x": round(float(c[0]), 1), "y": round(float(c[1]), 1), "z": round(float(c[2]), 1), "zone": zone,
                       "moved": round(float(np.linalg.norm(fit[v] - start[v], axis=1).max()), 2)})
    res[h].sort(key=lambda p: -p["triangles"])
json.dump(res, open(OUT, "w"), indent=1)
tot = sum(p["triangles"] for ps in res.values() for p in ps)
print(f"{tot} turned triangles on {len(res)} heads, and {sum(slivers.values())} slivers on {sum(v > 0 for v in slivers.values())} heads")
for h, ps in sorted(res.items(), key=lambda kv: -sum(p["triangles"] for p in kv[1])):
    print(f"{h:18s} " + "; ".join(f"{p['triangles']} at x {p['x']} y {p['y']} z {p['z']} ({p['zone']}, moved {p['moved']} mm)" for p in ps[:5]))

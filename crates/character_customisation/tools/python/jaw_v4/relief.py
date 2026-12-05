"""Bumps, dents and grooves on our head, a fault reading of link 3. Our mesh is smoothed by Taubin's method, which removes bumps a few
triangles wide without shrinking the head, and each vertex's relief is how far it stands out of the smoothed skin along the normal, in mm.
Each vertex takes the part of the nearest vertex of KOTOR's head, cut by `parts.split`. Per part the reading is the 98th percentile of the
relief's size and the share of vertices over `LIMIT` mm. KOTOR is not read: its low-poly facets are drawn with smooth normals in the game,
so its own creases never show.

`relief.py <scratch> <head> <mesh> ...` prints the reading of each mesh of our topology: "live:<file>" for viewer 2's build (`v2build.mjs`)
or an .obj of `jaw_ceiling`."""
import sys, os, numpy as np
from scipy.sparse import coo_matrix, diags
from scipy.spatial import cKDTree
from common import obj, frame, D
from parts import split, PARTS

LIMIT = 0.3
GROUP = np.fromfile(f"{D}/group.bin", "<u4")
HIDDEN = np.fromfile(f"{D}/hidden.bin", "<u1").astype(bool)
_t = GROUP[np.fromfile(f"{D}/tris.bin", "<u4").reshape(-1, 3)]
TRIS = _t[(_t[:, 0] != _t[:, 1]) & (_t[:, 1] != _t[:, 2]) & (_t[:, 0] != _t[:, 2])].astype(int)
N = int(GROUP.max()) + 1


def load(h, path, S):
    """Our merged vertices in the head frame (mm)."""
    if path.startswith("live:"):
        v = np.fromfile(path[5:], "<f4").reshape(-1, 3).astype(float)
        m = np.zeros((N, 3)); m[GROUP] = v
    else:
        m, _ = obj(path)
    return frame(h, f"{S}/k0")(m)


def smoothing():
    e = np.r_[TRIS[:, [0, 1]], TRIS[:, [1, 2]], TRIS[:, [2, 0]]]
    e = np.r_[e, e[:, ::-1]]
    A = coo_matrix((np.ones(len(e)), (e[:, 0], e[:, 1])), shape=(N, N)).tocsr()
    A.data[:] = 1
    return diags(1 / np.maximum(A.sum(1).A1, 1)) @ A


W = smoothing()


def normals(v):
    n = np.zeros_like(v)
    f = np.cross(v[TRIS[:, 1]] - v[TRIS[:, 0]], v[TRIS[:, 2]] - v[TRIS[:, 0]])
    for k in range(3): np.add.at(n, TRIS[:, k], f)
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-12)


def relief(v, rounds=10):
    s = v.copy()
    for _ in range(rounds):
        s = s + 0.5 * (W @ s - s)
        s = s - 0.53 * (W @ s - s)
    return ((v - s) * normals(v)).sum(1)


def labels(h, S, v):
    kv, _, part = split(h, S)
    d, i = cKDTree(kv).query(v)
    lab = part[i].copy()
    lab[(d > 6) | HIDDEN] = -1
    return lab


def reading(r, lab):
    out = {}
    for k in range(1, 7):
        x = np.abs(r[lab == k])
        out[PARTS[k]] = (float(np.percentile(x, 98)), float((x > LIMIT).mean())) if len(x) else (np.nan, np.nan)
    return out


if __name__ == "__main__":
    S, h = sys.argv[1:3]
    lab = None
    print(" " * 26 + "  ".join(f"{p[:12]:>14s}" for p in PARTS[1:]))
    for path in sys.argv[3:]:
        v = load(h, path, S)
        if lab is None: lab = labels(h, S, v)
        r = reading(relief(v), lab)
        print(f"{os.path.basename(path)[:26]:26s}" + "  ".join(f"{a:6.2f} {b:6.1%}" for a, b in r.values()))

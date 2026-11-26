"""The skin of the top of the face on the viewer's own mesh (mhbuild.mjs with FULL=1), for the fault readings top_vfaults.py and
top_ends.py. A triangle counts when its three vertices are visible skin, its centre on the head at rest lies in the top of the face's
region (from 25 mm under the eyes' line up, within 66 mm of the middle, not behind 35 mm back of the eyes' line), it is not a sliver
(0.05 mm^2 or more at rest), and it lies off the opening's edge and off the socket's lining:
- the opening's edge is every visible vertex of a triangle that also has a hidden one, near an eye, and RINGS (4) rings of vertices round
  it: the eye's curve owns that skin (its rim lies three rings out, and the smoothing holds the fourth), and the old chain found faults
  there under a millimetre across, which cannot be seen;
- the inside of the head round the eyes: the skin behind the eyes' centres (z < 0) within 50 mm of the middle and from 25 mm under to 25 mm
  over the eyes' line, which the eyeballs and the face hide."""
import os
import numpy as np
from lib import *

RINGS = int(os.environ.get("RINGS", "4"))


def load(d):
    T = np.fromfile(need(os.path.join(d, "full_tris.bin")), np.uint32).astype(np.int64).reshape(-1, 3)
    pa = np.fromfile(need(os.path.join(d, "full_parents.bin")), np.uint32).astype(np.int64).reshape(-1, 3)
    skin = u8("skin").astype(bool)
    return T, np.r_[skin, skin[pa].all(1)]


def region(T, skin, V0):
    """The triangles of T that count, on V0 (head-frame mm, the head at rest)."""
    eyes = np.array([[31.5, 0, 0], [-31.5, 0, 0]])
    near = np.min([np.linalg.norm(V0 - c, axis=1) for c in eyes], 0)
    mixed = T[(~skin[T]).any(1) & skin[T].any(1)]
    edge = np.zeros(len(V0), bool)
    edge[np.unique(mixed[skin[mixed]])] = True
    edge &= near < 24
    for _ in range(RINGS):
        edge[np.unique(T[edge[T].any(1)])] = True
    lining = (V0[:, 2] < 0) & (np.abs(V0[:, 0]) < 50) & (np.abs(V0[:, 1]) < 25)
    c = V0[T].mean(1)
    a = 0.5 * np.linalg.norm(np.cross(V0[T[:, 1]] - V0[T[:, 0]], V0[T[:, 2]] - V0[T[:, 0]]), axis=1)
    keep = skin[T].all(1) & (c[:, 1] > -25) & (np.abs(c[:, 0]) < 66) & (c[:, 2] > -35) & (a >= 0.05)
    keep &= ~edge[T].any(1) & ~lining[T].any(1)
    return T[keep]


def pairs(F):
    edges = {}
    for t, tri in enumerate(F):
        for a, b in ((0, 1), (1, 2), (2, 0)):
            edges.setdefault(tuple(sorted((tri[a], tri[b]))), []).append(t)
    return np.array([v for v in edges.values() if len(v) == 2])


def normals(V, F):
    n = np.cross(V[F[:, 1]] - V[F[:, 0]], V[F[:, 2]] - V[F[:, 0]])
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-15)


def angles(n, P):
    return np.degrees(np.arccos(np.clip((n[P[:, 0]] * n[P[:, 1]]).sum(1), -1, 1)))

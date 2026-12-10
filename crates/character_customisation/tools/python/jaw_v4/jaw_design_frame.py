"""Our merged mesh and the shared head frame of `Frame::head`, for the jaw's slider design."""
import json, os
import numpy as np
from common import D, obj

GROUP = np.fromfile(f"{D}/group.bin", "<u4")
FIRST = np.fromfile(f"{D}/first.bin", "<u4")
HIDDEN = np.fromfile(f"{D}/hidden.bin", "<u1").astype(bool)
_t = GROUP[np.fromfile(f"{D}/tris.bin", "<u4").reshape(-1, 3)]
TRIS = _t[(_t[:, 0] != _t[:, 1]) & (_t[:, 1] != _t[:, 2]) & (_t[:, 0] != _t[:, 2])].astype(int)
N = len(FIRST)
N0 = N
# JAW_SPLIT=<fits dir> adds the new vertices of `jaw_ceiling`'s split (the fits' `split1_parents.json`, and the triangles of any
# `*_split1_*.obj` there): each lies on the edge between two of the 4,553 and is held at their midpoint until a slider moves it.
PARENTS = None
if os.environ.get("JAW_SPLIT"):
    _f = os.environ["JAW_SPLIT"]
    PARENTS = np.array(json.load(open(f"{_f}/split1_parents.json")), int)
    _any = next(f for f in sorted(os.listdir(_f)) if "_split1_" in f)
    TRIS = obj(f"{_f}/{_any}")[1]
    HIDDEN = np.concatenate([HIDDEN, HIDDEN[PARENTS].any(1)])
    N = N0 + len(PARENTS)


def EXT(a):
    """The merged vertices' array `a` (axis -2 over the 4,553) with the new vertices after them, at their parents' midpoints."""
    if PARENTS is None: return a
    return np.concatenate([a, a[..., PARENTS, :].mean(-2)], axis=-2)


def EXT1(a):
    """A per-vertex array over the 4,553 (a flag, a zone label or a weight) with the new vertices after them, taken from their first parent."""
    if PARENTS is None: return np.asarray(a)
    a = np.asarray(a)
    return np.concatenate([a, a[PARENTS[:, 0]]])


def head_frame():
    """`Frame::head` of `measure.rs`: the base head's eyes, x across them, y up, z forward, 63 mm between the eyes."""
    e = np.fromfile(f"{D}/base_eyes.bin", "<f8").reshape(2, 3)
    o = e.mean(0); x = e[0] - e[1]; apart = np.linalg.norm(x); x /= apart
    y = np.array([0, 1.0, 0]) - x[1] * x; y /= np.linalg.norm(y)
    z = np.cross(x, y); z = -z if z[2] < 0 else z
    R = np.stack([x, y, z]); sc = 63.0 / apart
    return (lambda p: (p - o) @ R.T * sc), (lambda q: q / sc @ R + o)


LOCAL, WORLD = head_frame()

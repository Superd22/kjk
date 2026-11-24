"""Our merged mesh and the shared head frame of `Frame::head`, for the jaw's slider design."""
import numpy as np
from common import D

GROUP = np.fromfile(f"{D}/group.bin", "<u4")
FIRST = np.fromfile(f"{D}/first.bin", "<u4")
HIDDEN = np.fromfile(f"{D}/hidden.bin", "<u1").astype(bool)
_t = GROUP[np.fromfile(f"{D}/tris.bin", "<u4").reshape(-1, 3)]
TRIS = _t[(_t[:, 0] != _t[:, 1]) & (_t[:, 1] != _t[:, 2]) & (_t[:, 0] != _t[:, 2])].astype(int)
N = len(FIRST)


def head_frame():
    """`Frame::head` of `measure.rs`: the base head's eyes, x across them, y up, z forward, 63 mm between the eyes."""
    e = np.fromfile(f"{D}/base_eyes.bin", "<f8").reshape(2, 3)
    o = e.mean(0); x = e[0] - e[1]; apart = np.linalg.norm(x); x /= apart
    y = np.array([0, 1.0, 0]) - x[1] * x; y /= np.linalg.norm(y)
    z = np.cross(x, y); z = -z if z[2] < 0 else z
    R = np.stack([x, y, z]); sc = 63.0 / apart
    return (lambda p: (p - o) @ R.T * sc), (lambda q: q / sc @ R + o)


LOCAL, WORLD = head_frame()

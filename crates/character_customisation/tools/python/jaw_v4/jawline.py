"""The jaw line's shape, a likeness reading of link 4. Each side's smoothed jaw line is resampled to 40 points at equal steps of its length,
mirrored onto the head's left, moved to its own centre and scaled to its own length. The reading compares two such lines in a view: from
below (x, z), from the front (x, y) or from the side (z, y). `part` is "whole" for the line from the chin to the ear, or "lower" for the
lower edge, from the chin to where the back of the jaw starts."""
import numpy as np
from lm import smooth_line
from parts import back_start

VIEWS = {"below": [0, 2], "front": [0, 1], "side": [2, 1], "3d": [0, 1, 2]}


def line(J, s, part="whole", n=40):
    R = smooth_line(np.array(J[f"jaw_ridge_{s}"])[:, :3])
    if part == "lower": R = R[:back_start(R, J[f"ear_bottom_{s}"]) + 1]
    if s == "right": R = R * [-1, 1, 1] + [2 * J["mirror_x"], 0, 0]
    cum = np.r_[0, np.cumsum(np.linalg.norm(np.diff(R, axis=0), axis=1))]
    u = np.linspace(0, cum[-1], n)
    return np.stack([np.interp(u, cum, R[:, k]) for k in range(3)], 1)


def shape(L, view):
    q = L[:, VIEWS[view]]
    q = q - q.mean(0)
    return q / np.linalg.norm(np.diff(q, axis=0), axis=1).sum()


def gap(a, b, view):
    """The mean distance between matching points of two lines' shapes, in thousandths of the line's length."""
    return 1000 * np.linalg.norm(shape(a, view) - shape(b, view), axis=1).mean()


def slices(J, s, step=4.0, lower=12, back=8):
    """The jaw line read on slices, in mm in the head frame, mirrored onto the head's left. The lower edge gives its width (x) and height
    (y) at `lower` depths every `step` mm behind the line's start. The back edge gives its width (x) and depth (z) at `back` heights every
    `step` mm above where the back of the jaw starts. A slice the line does not reach is NaN. Returns (lower (n, 2), back (m, 2))."""
    R = smooth_line(np.array(J[f"jaw_ridge_{s}"])[:, :3])
    if s == "right": R = R * [-1, 1, 1] + [2 * J["mirror_x"], 0, 0]
    R[:, 0] -= J["mirror_x"]
    k = back_start(R + [J["mirror_x"], 0, 0], J[f"ear_bottom_{s}"] * np.array([1 if s == "left" else -1, 1, 1]) + [0 if s == "left" else 2 * J["mirror_x"], 0, 0])
    lo, bk = R[:k + 1], R[k:]
    zs = lo[0, 2] - step * np.arange(lower)
    ys = bk[0, 1] + step * np.arange(back)
    o = np.argsort(-lo[:, 2])
    L = np.stack([np.interp(-zs, -lo[o, 2], lo[o, k2], left=np.nan, right=np.nan) for k2 in (0, 1)], 1)
    o = np.argsort(bk[:, 1])
    B = np.stack([np.interp(ys, bk[o, 1], bk[o, k2], left=np.nan, right=np.nan) for k2 in (0, 2)], 1)
    return L, B

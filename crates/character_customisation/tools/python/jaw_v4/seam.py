"""The seam between under the jaw and the neck, a likeness reading of link 4. `read` cuts the head across the seam line (`neck_seam_*` of
`lm.json`) at fractions of its length from the throat's corner, and reads the same turn and sharp turn as the jaw edge (`edge.turns`).
`path` reads the seam line itself, mirrored onto the head's left: its height (y) and depth (z) at widths every 4 mm out from the
head's mirror line, which is the line seen from the front and from below. A width the line does not reach is NaN."""
import numpy as np
from lm import smooth_line
from edge import turns


def line(J, side):
    return smooth_line(np.array(J[f"neck_seam_{side}"])[:, :3], sigma=3.0)


def read(v, t, J, side, fractions=(0.2, 0.35, 0.5, 0.65)):
    R = line(J, side)
    cum = np.r_[0, np.cumsum(np.linalg.norm(np.diff(R, axis=0), axis=1))]
    out = []
    for f in fractions:
        i = int(np.searchsorted(cum, f * cum[-1]))
        tan = R[min(i + 4, len(R) - 1)] - R[max(i - 4, 0)]
        out.append(turns(v, t, R[i], tan))
    return np.array(out)


def path(J, side, step=4.0, n=11):
    R = line(J, side)
    x = np.abs(R[:, 0] - J["mirror_x"])
    # the stretch under the jaw, out to where the line stops widening and turns back under the ear
    end = int(np.argmax(x >= x.max() - 2.0)) + 1
    x, R = x[:end], R[:end]
    o = np.argsort(x)
    xs = step * np.arange(1, n + 1)
    return np.stack([np.interp(xs, x[o], R[o, k], left=np.nan, right=np.nan) for k in (1, 2)], 1)

"""The jaw edge's cross-section, a likeness reading of link 4. At points along the lower edge of the jaw line, the head is cut by the plane
across the line, and the cut is read within 20 mm of the line on each side. `turn` is the angle in degrees between the cheek's direction
(the cut 8 to 20 mm above the line) and the underside's direction (8 to 20 mm below it). `sharp` is the largest turn, in degrees, found within
any 8 mm of the cut between 10 mm below and 10 mm above the line. A crisp edge turns most of its angle within 8 mm. Dividing it by `turn`
was tried and was unstable where the turn is small."""
import numpy as np
from common import slice_plane, chain
from lm import smooth_line
from parts import back_start


MAXD = 3.0


def cut(v, t, p, tangent):
    n = tangent / np.linalg.norm(tangent)
    best = None
    for L in chain(slice_plane(v, t, n, n @ p)):
        d = np.linalg.norm(L - p, axis=1); i = int(np.argmin(d))
        if best is None or d[i] < best[1]: best = (L, d[i], i)
    if best is None or best[1] > MAXD: return None
    L, _, i = best
    cum = np.r_[0, np.cumsum(np.linalg.norm(np.diff(L, axis=0), axis=1))]
    s = cum - cum[i]
    # orient so that going forward along s goes up the cheek
    ahead = L[np.argmin(np.abs(s - 10))]; behind = L[np.argmin(np.abs(s + 10))]
    if ahead[1] < behind[1]: s = -s
    return L, s


def turns(v, t, p, tan):
    """The cut across a line at `p`, whose direction is `tan`: (turn, sharp) in degrees, NaN where the cut cannot be read."""
    c = cut(v, t, p, tan)
    if c is None: return (np.nan, np.nan)
    L, s = c
    o = np.argsort(s); L, s = L[o], s[o]
    m = (s > -20) & (s < 20)
    L, s = L[m], s[m]
    if len(s) < 6: return (np.nan, np.nan)
    d = np.diff(L, axis=0); d /= np.linalg.norm(d, axis=1, keepdims=True) + 1e-12
    sm = 0.5 * (s[1:] + s[:-1])
    up = d[(sm > 8)].mean(0); dn = d[(sm < -8)].mean(0)
    if not np.isfinite(up).all() or not np.isfinite(dn).all(): return (np.nan, np.nan)
    turn = np.degrees(np.arccos(np.clip(up @ dn / np.linalg.norm(up) / np.linalg.norm(dn), -1, 1)))
    # the turn between consecutive segments, measured in the cut's own plane, accumulated along the cut
    u = tan / np.linalg.norm(tan)
    a = np.cross(u, np.eye(3)[np.argmin(np.abs(u))]); a /= np.linalg.norm(a); b = np.cross(u, a)
    q = np.c_[d @ a, d @ b]
    step = np.degrees(np.arctan2(q[:-1, 0] * q[1:, 1] - q[:-1, 1] * q[1:, 0], (q[:-1] * q[1:]).sum(1)))
    mid = s[1:-1]
    sign = np.sign(step.sum()) or 1
    acc = np.r_[0, np.cumsum(step * sign)]
    pos = np.r_[mid[0] - 1e-6, mid]
    best = 0.0
    for x0 in np.arange(-10, 2.01, 0.5):
        best = max(best, np.interp(x0 + 8, pos, acc) - np.interp(x0, pos, acc))
    return (turn, best)


def read(v, t, J, side, fractions=(0.3, 0.45, 0.6, 0.75), stretch="lower"):
    """The edge on the lower edge (`stretch` "lower", fractions of the chin-to-corner length) or on the back edge ("back", fractions of
    the corner-to-ear length)."""
    R = smooth_line(np.array(J[f"jaw_ridge_{side}"])[:, :3])
    k = back_start(R, J[f"ear_bottom_{side}"])
    cum = np.r_[0, np.cumsum(np.linalg.norm(np.diff(R, axis=0), axis=1))]
    out = []
    for f in fractions:
        i = int(np.searchsorted(cum, f * cum[k])) if stretch == "lower" else int(np.searchsorted(cum, cum[k] + f * (cum[-1] - cum[k])))
        tan = R[min(i + 4, len(R) - 1)] - R[max(i - 4, 0)]
        out.append(turns(v, t, R[i], tan))
    return np.array(out)


def corner_angle(J, side, reach=15.0):
    """The angle in degrees at the jaw's corner, between the lower edge's direction over its last `reach` mm and the back edge's over its
    first `reach` mm, seen from the side. 180 is a straight line."""
    R = smooth_line(np.array(J[f"jaw_ridge_{side}"])[:, :3])
    k = back_start(R, J[f"ear_bottom_{side}"])
    cum = np.r_[0, np.cumsum(np.linalg.norm(np.diff(R, axis=0), axis=1))]
    a = R[np.searchsorted(cum, max(cum[k] - reach, 0))] - R[k]
    b = R[min(np.searchsorted(cum, cum[k] + reach), len(R) - 1)] - R[k]
    a, b = a[1:], b[1:]
    return float(np.degrees(np.arccos(np.clip(a @ b / np.linalg.norm(a) / np.linalg.norm(b), -1, 1))))

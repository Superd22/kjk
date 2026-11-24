"""The jaw edge's cross-section, a likeness reading of link 4. At points along the lower edge of the jaw line, the head is cut by the plane
across the line, and the cut is read within 20 mm of the line on each side. `turn` is the angle in degrees between the cheek's direction
(the cut 8 to 20 mm above the line) and the underside's direction (8 to 20 mm below it). `width` is the length of cut, in mm, over which
the middle 80% of that turn happens. A crisp edge has a small width."""
import numpy as np
from common import slice_plane, chain
from lm import smooth_line
from parts import back_start


def cut(v, t, p, tangent):
    n = tangent / np.linalg.norm(tangent)
    best = None
    for L in chain(slice_plane(v, t, n, n @ p)):
        d = np.linalg.norm(L - p, axis=1); i = int(np.argmin(d))
        if best is None or d[i] < best[1]: best = (L, d[i], i)
    if best is None or best[1] > 3: return None
    L, _, i = best
    cum = np.r_[0, np.cumsum(np.linalg.norm(np.diff(L, axis=0), axis=1))]
    s = cum - cum[i]
    # orient so that going forward along s goes up the cheek
    ahead = L[np.argmin(np.abs(s - 10))]; behind = L[np.argmin(np.abs(s + 10))]
    if ahead[1] < behind[1]: s = -s
    return L, s


def read(v, t, J, side, fractions=(0.3, 0.45, 0.6, 0.75)):
    R = smooth_line(np.array(J[f"jaw_ridge_{side}"])[:, :3])
    k = back_start(R, J[f"ear_bottom_{side}"])
    cum = np.r_[0, np.cumsum(np.linalg.norm(np.diff(R, axis=0), axis=1))]
    out = []
    for f in fractions:
        i = int(np.searchsorted(cum, f * cum[k]))
        tan = R[min(i + 4, len(R) - 1)] - R[max(i - 4, 0)]
        c = cut(v, t, R[i], tan)
        if c is None: out.append((np.nan, np.nan)); continue
        L, s = c
        o = np.argsort(s); L, s = L[o], s[o]
        m = (s > -20) & (s < 20)
        L, s = L[m], s[m]
        if len(s) < 6: out.append((np.nan, np.nan)); continue
        d = np.diff(L, axis=0); d /= np.linalg.norm(d, axis=1, keepdims=True) + 1e-12
        sm = 0.5 * (s[1:] + s[:-1])
        up = d[(sm > 8)].mean(0); dn = d[(sm < -8)].mean(0)
        if not np.isfinite(up).all() or not np.isfinite(dn).all(): out.append((np.nan, np.nan)); continue
        turn = np.degrees(np.arccos(np.clip(up @ dn / np.linalg.norm(up) / np.linalg.norm(dn), -1, 1)))
        # the turn accumulated along the cut, from the underside's direction
        ang = np.degrees(np.arccos(np.clip(d @ (dn / np.linalg.norm(dn)), -1, 1)))
        acc = np.maximum.accumulate(np.clip(ang, 0, turn))
        lo = sm[np.argmax(acc >= 0.1 * turn)]; hi = sm[np.argmax(acc >= 0.9 * turn)]
        out.append((turn, hi - lo))
    return np.array(out)

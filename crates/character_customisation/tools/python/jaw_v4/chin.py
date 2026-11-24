"""The chin's and the underside's likeness readings of link 4. Profile readings are taken on the middle cut from `lm.profile_landmarks`;
`profile` takes the mirror line as an argument so the cut can be moved by 0.5 mm for the noise check. Squareness is read on level slices
through the chin, on each side, mirrored onto the head's left."""
import numpy as np
from common import slice_plane, chain
from lm import profile_landmarks


def angle(a, b):
    return np.degrees(np.arccos(np.clip(a @ b / np.linalg.norm(a) / np.linalg.norm(b), -1, 1)))


def profile(v, t, xm):
    """Proportions in mm and angles in degrees, from the middle cut at x = xm."""
    p = profile_landmarks(v, t, xm)
    cf, cb, cc = p["chin_front"], p["chin_bottom"], p["chin_corner"]
    fold = p["chin_fold"] if p["chin_fold"] is not None else cf + [0, 10, 0]
    tc = p["throat_corner"] if p["throat_corner"] is not None else p["neck_front"]
    under = tc - cb
    return {
        "chin height": fold[1] - cb[1],
        "chin projection": cf[2] - fold[2],
        "chin depth": cf[2] - cb[2],
        "chin corner angle": angle(cf - cc, cb - cc),
        "underside slope": np.degrees(np.arctan2(-under[1], -under[2])),
        "throat angle": p["throat_angle"],
        "underside length": np.linalg.norm(under[1:]),
    }


def square(v, t, xm, p, side, fractions=(0.45, 0.6, 0.75), reach=30.0, window=8.0):
    """On level slices at fractions of the chin's height, the chin's corner on one side: the place between 6 and `reach` mm from the
    middle where the slice turns most within `window` mm. The first 6 mm are left out, because a cleft in the chin turns there. Only the front of
    each slice is read, within 12 mm behind its front-most point, and the slices start at 45% of the chin's height. Returns rows of (corner width in mm from the middle, turn within the window in degrees)."""
    cb, cf = p["chin_bottom"], p["chin_front"]
    fold = p["chin_fold"] if p["chin_fold"] is not None else cf + [0, 10, 0]
    out = []
    for f in fractions:
        y = cb[1] + f * (fold[1] - cb[1])
        best = None
        for L in chain(slice_plane(v, t, np.array([0, 1.0, 0]), y)):
            # the front of the face on this slice: the run of the slice in front of the chin's bottom, on this side of the middle
            x = (L[:, 0] - xm) * side
            m = (x > -1) & (x < reach + 5) & (L[:, 2] > cb[2] - 15)
            if m.sum() < 6: continue
            q = L[m]
            # only the front of the slice: a slice low on the chin wraps round under it, and that fold is not the chin's corner
            q = q[q[:, 2] > q[:, 2].max() - 12]
            if len(q) < 6: continue
            q = q[np.argsort((q[:, 0] - xm) * side)]
            x = (q[:, 0] - xm) * side
            if x.min() > 2: continue
            d = np.diff(q[:, [0, 2]], axis=0); seg = np.linalg.norm(d, axis=1); ok = seg > 1e-6
            d, seg, q, x = d[ok], seg[ok], q[np.r_[True, ok]], x[np.r_[True, ok]]
            ang = np.degrees(np.unwrap(np.arctan2(d[:, 1], d[:, 0] * side)))
            s = np.r_[0, np.cumsum(seg)]
            mid = 0.5 * (s[1:] + s[:-1])
            for s0 in np.arange(0, s[-1] - window, 0.5):
                xa = np.interp(s0 + window / 2, s, x)
                if xa > reach: break
                if xa < 6: continue
                turn = abs(np.interp(s0 + window, mid, ang) - np.interp(s0, mid, ang))
                if best is None or turn > best[1]: best = (xa, turn)
        out.append(best if best else (np.nan, np.nan))
    return np.array(out, float)


def front_drop(v, t, xm, p, side, fractions=(0.45, 0.6, 0.75), offsets=(8.0, 16.0)):
    """How far the chin's front falls back from the middle, in mm, at `offsets` mm out to one side, on level slices at fractions of the
    chin's height. A square chin stays flat and then drops, a round one falls back steadily. Returns rows of drops, one row per height."""
    cb, cf = p["chin_bottom"], p["chin_front"]
    fold = p["chin_fold"] if p["chin_fold"] is not None else cf + [0, 10, 0]
    out = []
    for f in fractions:
        y = cb[1] + f * (fold[1] - cb[1])
        row = [np.nan] * len(offsets)
        for L in chain(slice_plane(v, t, np.array([0, 1.0, 0]), y)):
            x = (L[:, 0] - xm) * side
            m = (x > -2) & (x < max(offsets) + 4) & (L[:, 2] > cb[2] - 5)
            if m.sum() < 4 or x[m].min() > 1: continue
            q = L[m]; xs = (q[:, 0] - xm) * side; o = np.argsort(xs)
            z0 = np.interp(0, xs[o], q[o, 2])
            row = [z0 - np.interp(d, xs[o], q[o, 2], right=np.nan) for d in offsets]
            break
        out.append(row)
    return np.array(out, float)


def outline_below(v, t, xm, p, side, step=2.0, reach=24.0):
    """The chin's outline seen from below: for each step out from the chin's tip, how far back (mm) the head's silhouette sits from the
    tip, among the skin below the fold above the chin and in front of the throat's corner, read on cuts facing sideways so it comes from
    the surface and not from KOTOR's sparse vertices. The tip is the silhouette's front-most point within 6 mm of the mirror line, so a mirror line set 1 to 2 mm off does not shift the outline. Read on one side of the tip."""
    cf = p["chin_front"]
    fold = p["chin_fold"] if p["chin_fold"] is not None else cf + [0, 10, 0]
    tc = p["throat_corner"] if p["throat_corner"] is not None else p["neck_front"]
    def front_at(x):
        segs = slice_plane(v, t, np.array([1.0, 0, 0]), xm + x).reshape(-1, 3)
        k = (segs[:, 1] < fold[1]) & (segs[:, 2] > tc[2])
        return segs[k, 2].max() if k.any() else np.nan
    bins = np.arange(-6, 6.01, 0.5)
    sil = np.array([front_at(b) for b in bins])
    tip = bins[np.nanargmax(sil)]; front = np.nanmax(sil)
    return np.array([front - front_at(tip + side * d) for d in np.arange(step, reach + 0.01, step)])

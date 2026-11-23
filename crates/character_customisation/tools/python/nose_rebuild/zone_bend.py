"""Curvature of the zone's depth maps: the two principal curvatures of the depth (1/mm) after both maps are smoothed by SIGMA mm."""
import numpy as np
from scipy.ndimage import gaussian_filter


def smooth(Z, sigma, step):
    w = np.isfinite(Z).astype(float)
    a = gaussian_filter(np.nan_to_num(Z), sigma / step) / np.maximum(gaussian_filter(w, sigma / step), 1e-9)
    a[gaussian_filter(w, sigma / step) < 0.99] = np.nan
    return a


def curvatures(Z, sigma, step):
    """The larger and the smaller eigenvalue of the depth's Hessian. Negative is convex (a ridge or a peak), positive is concave
    (a crease or a pit)."""
    a = smooth(Z, sigma, step)
    zy, zx = np.gradient(a, step)
    zyy, zyx = np.gradient(zy, step)
    zxy, zxx = np.gradient(zx, step)
    tr, det = zxx + zyy, zxx * zyy - 0.25 * (zxy + zyx) ** 2
    disc = np.sqrt(np.maximum(tr ** 2 / 4 - det, 0))
    return tr / 2 + disc, tr / 2 - disc

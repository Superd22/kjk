"""Faults of the zone between the eyes' inner corners: creases, pits, ridges and peaks of our skin that KOTOR's skin does not have
nearby. At each point, our crease strength (the larger principal curvature where it is concave) and ridge strength (the convex one),
both maps smoothed by SIGMA mm, are compared with the strongest crease and ridge KOTOR has within NEAR mm. What ours exceeds by more
than MARGIN /mm, summed over the zone's area, is the fault score (mm²). Comparing with KOTOR's strongest bend nearby, not at the same
point, keeps a bend that sits 1 mm off KOTOR's from counting."""
import os, sys, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from scipy.ndimage import maximum_filter
from zone_bend import curvatures

SIGMA, NEAR, MARGIN = float(os.environ.get("SIGMA", 0.75)), float(os.environ.get("NEAR", 2.0)), float(os.environ.get("MARGIN", 0.1))


def bends(Z, step):
    k1, k2 = curvatures(Z, SIGMA, step)
    return np.nan_to_num(np.maximum(k1, 0)), np.nan_to_num(np.maximum(-k2, 0)), np.isfinite(k1)


def faults(A, K, mask, step):
    """The fault score over mask (mm²) and the map of how far ours exceeds KOTOR's at each point (1/mm)."""
    ca, ra, oka = bends(A, step)
    ck, rk, okk = bends(K, step)
    size = int(2 * NEAR / step) + 1
    e = np.maximum(ca - maximum_filter(ck, size=size) - MARGIN, 0) + np.maximum(ra - maximum_filter(rk, size=size) - MARGIN, 0)
    e[~(mask & oka & okk)] = 0
    return e.sum() * step * step, e

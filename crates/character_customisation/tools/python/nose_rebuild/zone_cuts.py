"""Vertical cuts through the nose and the zone between the eyes' inner corners, seen from the side: the cut of the skin by the plane
x = X (mm from the middle), from YLO mm below the eye line to YHI mm above it. Only the front of the cut is kept, the skin within
DEPTH mm of the front-most skin at the same height, so the eye socket behind the corners does not count. Unlike a depth map seen from
the front, a cut keeps skin that folds over the skin below it."""
import os, numpy as np

YLO, YHI, DEPTH = float(os.environ.get("YLO", -34)), float(os.environ.get("YHI", 22)), float(os.environ.get("DEPTH", 5))


def cut(P, X):
    """Segments (n, 2, 2) of (y, z) where the triangles P (m, 3, 3) cross the plane x = X."""
    P = P[(P[:, :, 0].min(1) <= X) & (P[:, :, 0].max(1) >= X) & (P[:, :, 1].max(1) >= YLO) & (P[:, :, 1].min(1) <= YHI)]
    segs = []
    for tri in P:
        xs = tri[:, 0] - X
        pts = []
        for a, b in ((0, 1), (1, 2), (2, 0)):
            if (xs[a] < 0) != (xs[b] < 0):
                s = xs[a] / (xs[a] - xs[b])
                pts.append((tri[a] + s * (tri[b] - tri[a]))[1:])
        if len(pts) == 2: segs.append(pts)
    return np.array(segs).reshape(-1, 2, 2)


def front(segs, step=0.25):
    """Points every `step` mm along the segments, keeping the front of the cut only."""
    if not len(segs): return np.zeros((0, 2))
    pts = []
    for p, q in segs:
        n = max(int(np.linalg.norm(q - p) / step), 1)
        pts.append(p + (q - p) * np.linspace(0, 1, n + 1)[:, None])
    pts = np.concatenate(pts)
    pts = pts[(pts[:, 0] >= YLO) & (pts[:, 0] <= YHI)]
    bins = np.floor(pts[:, 0] / 1.0).astype(int)
    top = {b: pts[bins == b, 1].max() for b in np.unique(bins)}
    return pts[np.array([pts[i, 1] >= top[b] - DEPTH for i, b in enumerate(bins)])]

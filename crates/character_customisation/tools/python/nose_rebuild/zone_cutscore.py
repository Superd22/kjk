"""Scores of the vertical cuts through the zone between the eyes' inner corners, every 2 mm from the middle out to 12 mm on both
sides, from WLO mm below the eye line to WHI mm above it (past the brow). Per cut:
Each cut is split into the nose, the root's top and the brow at the nasion and the glabella of KOTOR's middle profile (see bounds),
and the parts are scored apart. The arrays are (head, cut, part, reading).
- place (mm): the mean distance between our cut's line and KOTOR's, both ways, in the head frame;
- shape (mm): the same after the one forward or backward shift that brings them closest;
- kinks (mm): along the front profile (the front-most skin at each height, every 0.25 mm, smoothed by SIGMA mm), how far our line's
  bend exceeds the strongest bend of the same way that KOTOR's line has within NEAR mm, beyond MARGIN /mm, summed along the height.
The proof on KOTOR's game heads: wobble (a head's cut at -x against its own cut at +x) and spread (two heads at the same x), and how
many heads have their own other side as their nearest match.
python zone_cutscore.py <targets dir> <kotor folder> <out.npz> name=dump.bin ..."""
import os, sys, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from scipy.spatial import cKDTree
from scipy.ndimage import gaussian_filter1d, maximum_filter1d
from zonecommon import meta, kotor, skin_triangles, builds
from zone_cuts import cut, front

WLO, WHI = float(os.environ.get("WLO", -10)), float(os.environ.get("WHI", 22))
SIGMA, NEAR, MARGIN = float(os.environ.get("SIGMA", 0.75)), float(os.environ.get("NEAR", 2.0)), float(os.environ.get("MARGIN", 0.1))
XS = [-12, -10, -8, -6, -4, -2, 0, 2, 4, 6, 8, 10, 12]
YS = np.arange(WLO, WHI + 1e-9, 0.25)


def profile(P, X):
    """One cut's front points in the window, and its front profile z(y) every 0.25 mm."""
    f = front(cut(P, X))
    f = f[(f[:, 0] >= WLO - 1) & (f[:, 0] <= WHI + 1)]
    prof = np.full(len(YS), np.nan)
    if len(f):
        b = np.round((f[:, 0] - WLO) / 0.25).astype(int)
        ok = (b >= 0) & (b < len(YS))
        for k in np.unique(b[ok]): prof[k] = f[ok][b[ok] == k, 1].max()
    return f[(f[:, 0] >= WLO) & (f[:, 0] <= WHI)], prof


def read(P):
    """Every cut of XS, as profile() reads it."""
    return [profile(P, X) for X in XS]


def bend(prof):
    if np.isnan(prof).any():
        idx = np.arange(len(prof)); ok = ~np.isnan(prof)
        if ok.sum() < 10: return None
        prof = np.interp(idx, idx[ok], prof[ok])
    a = gaussian_filter1d(prof, SIGMA / 0.25)
    d1 = np.gradient(a, 0.25); d2 = np.gradient(d1, 0.25)
    return d2 / (1 + d1 ** 2) ** 1.5


def gap(a, b):
    if not len(a) or not len(b): return np.nan
    return 0.5 * (cKDTree(b).query(a)[0].mean() + cKDTree(a).query(b)[0].mean())


PARTS = ("nose", "root top", "brow")


def bounds(kr):
    """The heights that split the cuts into PARTS, read on KOTOR's middle profile: the nasion (its deepest point from 6 mm below the
    eye line to 12 mm above it) and the glabella (its most forward point between the nasion and WHI)."""
    prof = kr[XS.index(0)][1]
    ok = (YS >= -6) & (YS <= 12) & np.isfinite(prof)
    n = float(YS[ok][np.argmin(prof[ok])]) if ok.any() else 2.0
    ok = (YS > n) & np.isfinite(prof)
    g = float(YS[ok][np.argmax(prof[ok])]) if ok.any() else WHI
    return [WLO, n, max(g, n + 1), WHI]


def kinks(pa, pk):
    """How far our profile's bend exceeds KOTOR's nearby bend of the same way, at each height (1/mm)."""
    ba, bk = bend(pa), bend(pk)
    if ba is None or bk is None: return None
    size = int(2 * NEAR / 0.25) + 1
    return np.maximum(np.maximum(ba, 0) - maximum_filter1d(np.maximum(bk, 0), size) - MARGIN, 0) + \
        np.maximum(np.maximum(-ba, 0) - maximum_filter1d(np.maximum(-bk, 0), size) - MARGIN, 0)


def score(ours, kot, b):
    """Place, shape and kinks in each of PARTS, split at the heights b: an array (3, 3)."""
    (fa, pa), (fk, pk) = ours, kot
    e = kinks(pa, pk)
    out = np.full((len(PARTS), 3), np.nan)
    for part, (lo, hi) in enumerate(zip(b[:-1], b[1:])):
        a, k = fa[(fa[:, 0] >= lo) & (fa[:, 0] < hi)], fk[(fk[:, 0] >= lo) & (fk[:, 0] < hi)]
        out[part, 0] = gap(a, k)
        if len(a) and len(k):
            out[part, 1] = np.nanmin([gap(a + [0, s], k) for s in np.arange(-4, 4.01, 0.25)])
        if e is not None:
            out[part, 2] = e[(YS >= lo) & (YS < hi)].sum() * 0.25
    return out


if __name__ == "__main__":
    S, K, out = sys.argv[1], sys.argv[2], sys.argv[3]
    m, *_ = meta(S); heads = m["heads"]
    B = builds(S, sys.argv[4:])
    T, _, _ = skin_triangles(next(iter(B.values())).shape[1])
    KR = [read(kotor(K, h)) for h in heads]
    split = [bounds(kr) for kr in KR]
    mir = lambda r: [(np.c_[f[:, 0], f[:, 1]], p) for f, p in r[::-1]]  # cut at -x read as the cut at +x
    res = {"heads": np.array(heads), "xs": np.array(XS), "split": np.array(split)}
    res["kotor_wobble"] = np.array([[score(mir(KR[i])[c], KR[i][c], split[i]) for c in range(len(XS))] for i in range(len(heads))])
    for name, D in B.items():
        R = [read(D[i][T]) for i in range(len(heads))]
        res[name] = np.array([[score(R[i][c], KR[i][c], split[i]) for c in range(len(XS))] for i in range(len(heads))])
    game = [i for i in range(len(heads)) if not heads[i].startswith("mod_")]
    res["kotor_spread"] = np.array([[score(KR[a][c], KR[b][c], split[b]) for c in range(len(XS))] for a in game for b in game if a < b])
    np.savez(out, **res)

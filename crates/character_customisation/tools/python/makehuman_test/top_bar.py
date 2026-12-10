"""The brow bar that the old chain's targets lack, measured on KOTOR's raw skin (round 3 of the top of the face, head-notes/
kjk-makehuman-slider-test-2026-11-25.md). The targets were fitted to KOTOR's mass and not to its facet folds (David, 2026-11-25), and with
them they lost the bar: top_browbar.py reads a turn of 19 degrees within 6 mm on the targets, against KOTOR's 39.

For each head, every vertex of the brow band gets the distance from its target to KOTOR's raw skin, along the target's normal (the nearest
point of KOTOR's skin sampled every 0.3 mm). That difference holds the bar, and also the folds of KOTOR's low-poly facets. It is smoothed
with a reach of ALONG (12) mm along the brow and ACROSS (1.5) mm across it: a diffusion over the band whose edges weigh by how much they
run across (x) or up and forward (y, z). The facet folds change along the brow and go, the bar's profile across the brow stays. The result
fades in from 6 to 9 mm over the eyes' line and out from 30 to 34 mm, beyond 46 to 54 mm from the middle, within 5 to 8 mm of the
opening's edge, near the nose (top_lib.NOSE_W, when the nose's border is on) and under the hairline less 3 mm, and is capped at CAP (3) mm.

Usage: python -I top_bar.py   writes <lasting>/bar_targets.npz ({heads, D: the movement per head, mm, head frame, on top_lib's N vertices}).
top_lib.py adds it to the targets with BAR=1."""
import os, sys
import numpy as np
from scipy.sparse import coo_matrix, diags
from scipy.sparse.linalg import splu
from scipy.spatial import cKDTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
os.environ["BAR"] = "0"
from lib import *
import top_lib
from top_lib import THEADS, target, triangles, HIDDEN, MEAN, hairline_y, LASTING, N, bar_band
from top_rough import objf, sample, vnormals, K0

ALONG = float(os.environ.get("ALONG", "12"))
ACROSS = float(os.environ.get("ACROSS", "1.5"))
CAP = float(os.environ.get("CAP", "3"))


T = triangles()
S = T[~HIDDEN[T].any(1)]
fade = bar_band()
if hasattr(top_lib, "NOSE_W"):
    fade = fade * (1 - top_lib.NOSE_W)
band = np.nonzero(fade > 0)[0]
pos = -np.ones(N, int); pos[band] = np.arange(len(band))
e = np.unique(np.sort(np.r_[S[:, [0, 1]], S[:, [1, 2]], S[:, [2, 0]]], 1), axis=0)
e = e[(pos[e[:, 0]] >= 0) & (pos[e[:, 1]] >= 0)]
d = MEAN[e[:, 1]] - MEAN[e[:, 0]]
l2 = np.maximum((d ** 2).sum(1), 0.04)
# the diffusion's weight of an edge: its share along the brow (x) times ALONG^2, its share across (y, z) times ACROSS^2, over its length^2
w = 0.5 * (d[:, 0] ** 2 / l2 * ALONG ** 2 + (d[:, 1] ** 2 + d[:, 2] ** 2) / l2 * ACROSS ** 2) / l2
a, b = pos[e[:, 0]], pos[e[:, 1]]
n = len(band)
W = coo_matrix((np.r_[w, w], (np.r_[a, b], np.r_[b, a])), shape=(n, n)).tocsr()
lu = splu((diags(np.ones(n)) + diags(np.asarray(W.sum(1)).ravel()) - W).tocsc())

out = np.zeros((len(THEADS), N, 3))
for i, h in enumerate(THEADS):
    Tg = target(h)
    kv, kt = objf(os.path.join(K0, f"{h}_kotor.obj"))
    c = kv[kt].mean(1)
    kt = kt[(np.abs(c[:, 0]) < 62) & (c[:, 1] > -10) & (c[:, 1] < 50) & (c[:, 2] > -12)]
    KP, _ = sample(kv, kt, 0.3)
    nrm = vnormals(Tg, S)[band]
    dist, j = cKDTree(KP).query(Tg[band])
    s = ((KP[j] - Tg[band]) * nrm).sum(1)
    s = np.where(dist < 6, s, 0.0)
    s = lu.solve(s)
    f = fade[band] * (Tg[band, 1] < hairline_y(h, Tg[band, 0]) - 3)
    s = np.clip(s * f, -CAP, CAP)
    out[i, band] = s[:, None] * nrm
    print(h, f"bar movement: largest {np.abs(s).max():.2f} mm, mean {np.abs(s[f > 0.5]).mean():.2f} mm", flush=True)
np.savez_compressed(os.path.join(LASTING, "bar_targets.npz"), heads=np.array(THEADS), D=out.astype(np.float32))

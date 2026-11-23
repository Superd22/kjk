"""Scores of the zone between the eyes' inner corners, from zone.py's depth maps, with each score's proof. Read within XMAX mm of the
middle and YMAX mm of the eye line, where both heads have skin.
- form (mm): the mean depth gap to KOTOR after one offset for the whole zone is taken out, both maps smoothed by FORM_SIGMA mm. It
  reads the root's width and depth and the hollows beside it.
- faults (mm²): where our skin bends more sharply than KOTOR's, the area weighted by how far the stronger principal curvature (both
  maps smoothed by BEND_SIGMA mm) differs from KOTOR's beyond MARGIN /mm. It reads creases, pits and peaks that KOTOR does not have.
The proof, on KOTOR's game heads: each score's wobble (a head's left half against its own mirrored right half) beside KOTOR's spread
(two different heads), and how many heads have their own other half as their nearest match.
python zone_score.py <maps.npz> [build ...]"""
import os, sys, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from zone_bend import smooth, curvatures

XMAX, YMAX = float(os.environ.get("XMAX", 12)), float(os.environ.get("YMAX", 8))
FORM_SIGMA, BEND_SIGMA, MARGIN = float(os.environ.get("FORM_SIGMA", 1.5)), float(os.environ.get("BEND_SIGMA", 0.75)), float(os.environ.get("MARGIN", 0.2))
d = np.load(sys.argv[1])
builds = sys.argv[2:] or ["live", "rebuilt", "fitroot"]
xs, ys = d["xs"], d["ys"]
step = float(xs[1] - xs[0])
heads = list(d["heads"])
zone = (np.abs(xs)[None, :] <= XMAX + 1e-9) & (np.abs(ys)[:, None] <= YMAX + 1e-9)
left = zone & (xs[None, :] < 0)


def strongest(Z):
    k1, k2 = curvatures(Z, BEND_SIGMA, step)
    return np.where(np.abs(k1) > np.abs(k2), k1, k2)


def scores(A, K, mask):
    a, k = smooth(A, FORM_SIGMA, step), smooth(K, FORM_SIGMA, step)
    m = mask & np.isfinite(a) & np.isfinite(k)
    g = (a - k)[m]
    form = np.mean(np.abs(g - g.mean()))
    ba, bk = strongest(A), strongest(K)
    mb = mask & np.isfinite(ba) & np.isfinite(bk)
    e = np.where(np.abs(ba) > np.abs(bk), np.maximum(np.abs(ba - bk) - MARGIN, 0), 0)
    return form, e[mb].sum() * step * step


if __name__ == "__main__":
    K = d["kotor"]
    mirror = lambda Z: Z[:, ::-1]
    game = [i for i in range(len(heads)) if not heads[i].startswith("mod_")]
    wob = np.array([scores(mirror(K[i]), K[i], left) for i in game])
    spr = np.array([scores(mirror(K[b]), K[a], left) for a in game for b in game if a != b])
    own = [0, 0]
    for i in game:
        sc = np.array([scores(mirror(K[j]), K[i], left) for j in game])
        for s in range(2):
            own[s] += game[int(np.argmin(sc[:, s]))] == i
    for s, name in enumerate(("form", "faults")):
        print(f"{name:6s} wobble median {np.median(wob[:, s]):.3f}, spread median {np.median(spr[:, s]):.3f}, ratio "
              f"{np.median(spr[:, s]) / max(np.median(wob[:, s]), 1e-9):.1f}; own half nearest for {own[s]} of {len(game)}")
    R = {b: np.array([scores(d[b][i], K[i], zone) for i in range(len(heads))]) for b in builds}
    for b in builds:
        r = R[b]
        print(f"{b:8s} form median {np.median(r[:, 0]):.2f} mm, faults median {np.median(r[:, 1]):.1f} mm²")
        for s, name in enumerate(("form", "faults")):
            print(f"    worst {name}: " + ", ".join(f"{heads[i]} {r[i, s]:.2f}" for i in np.argsort(-r[:, s])[:12]))
    np.savez(os.path.splitext(sys.argv[1])[0] + "_scores.npz", heads=np.array(heads), wobble=wob, spread=spr, **R)

"""Link 9's coverage count for the top of the face: for each zone, how far a plain PCA of the heads' movements with k modes leaves the skin
from its target. That is the best any set of k sliders can do on the zone, as the jaw's `coverage_targets.py` counts it.
`coverage.py <fits> <targets> <out.json>`.

A head's movement is its target (`targets.py`) minus the build it started from, which has the new opening and every brow slider at rest
(link 8's `start6`), so it is what the new sliders must add. The zones are those of `targets.py`, with the top of the nose, which follows
the brow since 2026-11-25, as one more zone. Only the skin the fit moves freely counts. The numbers are the median over the heads of each
head's mean distance from its target, in mm."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
from common import obj
from jaw_design_frame import HIDDEN, TRIS, LOCAL, EXT, EXT1
from scipy.spatial import cKDTree
import numpy as np

FITS, TARGETS, OUT = sys.argv[1:4]
heads = sorted(f[:-len("_target.obj")] for f in os.listdir(TARGETS) if f.endswith("_target.obj"))
flags = json.load(open(f"{FITS}/flags.json"))
label, weight = EXT1(flags["label"]), EXT1(flags["zone"])
start = np.array([EXT(LOCAL(obj(f"{FITS}/{h}_start.obj")[0])) for h in heads])
target = np.array([LOCAL(obj(f"{TARGETS}/{h}_target.obj")[0]) for h in heads])
T = target - start
ref = start.mean(0)
x, y = ref[:, 0], ref[:, 1]
free = (weight >= 0.9) & ~HIDDEN
open_edge = np.zeros(len(ref), bool)
for t in TRIS:
    if HIDDEN[t].any():
        for i in t: open_edge[i] |= not HIDDEN[i]
d_open, _ = cKDTree(ref[open_edge]).query(ref)
top = np.isin(label, [1, 2, 3])
zones = {"glabella": free & top & (np.abs(x) < 12) & (y < 30), "temples": free & top & (np.abs(x) > 48)}
rest = ~(zones["glabella"] | zones["temples"])
zones["brows"] = free & (label == 2) & rest
zones["forehead"] = free & (label == 1) & rest
zones["lid ledge"] = free & (label == 3) & rest & (d_open < 4) & (y > 0)
zones["around the eyes"] = free & (label == 3) & rest & ~zones["lid ledge"]
zones["top of the nose"] = free & (label == 4)
zones["whole feature"] = np.any([m for k, m in zones.items()], axis=0)


def curve(m, kmax):
    X = T[:, m].reshape(len(heads), -1)
    Xc = X - X.mean(0)
    u, s, vt = np.linalg.svd(Xc, full_matrices=False)
    out = []
    for k in range(kmax + 1):
        R = (Xc - (u[:, :k] * s[:k]) @ vt[:k]).reshape(len(heads), -1, 3)
        out.append(float(np.median(np.linalg.norm(R, axis=2).mean(1))))
    # with no slider at all the skin stays at the start, so the 0 column is the whole movement, not the movement about its mean
    out[0] = float(np.median(np.linalg.norm(T[:, m], axis=2).mean(1)))
    return out


res = {}
K = (0, 1, 2, 3, 4, 6, 8, 10, 12)
print("| Zone | Vertices | " + " | ".join(f"{k} modes" for k in K) + " |")
print("|---|---|" + "---|" * len(K))
for name, m in zones.items():
    c = curve(m, 30 if name == "whole feature" else 12)
    res[name] = {"vertices": int(m.sum()), "pca": c}
    print(f"| {name} | {int(m.sum())} | " + " | ".join(f"{c[k]:.2f}" for k in K) + " |")
c = res["whole feature"]["pca"]
print("whole feature, modes for 0.5, 0.4, 0.3 and 0.2 mm:", [next((k for k, v in enumerate(c) if v <= q), None) for q in (0.5, 0.4, 0.3, 0.2)])
json.dump(res, open(OUT, "w"))

# TODAY=<folder of viewer 2's builds of today's heads>: how far today's head, with its own brow sliders and today's opening, lies from the
# targets in each zone, as a reference for the counts above
if os.environ.get("TODAY"):
    from jaw_design_frame import FIRST
    today = np.array([LOCAL(np.fromfile(f"{os.environ['TODAY']}/{h}.bin", "<f4").reshape(-1, 3).astype(float)[FIRST]) for h in heads])
    print("today's head from the targets: " + ", ".join(f"{n} {np.median(np.linalg.norm((target - today)[:, m], axis=2).mean(1)):.2f}" for n, m in zones.items()))

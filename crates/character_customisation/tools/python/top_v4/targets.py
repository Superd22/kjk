"""Link 7 of the top of the face: the targets, and how far each stage lies from KOTOR's skin, zone by zone.
`targets.py <scratch> <fits> <today> <out>` reads each head's fit (`<fits>/<head>_split0_l10.obj`, from `top_ceiling` at the bend penalty
of 10, or `_split1_l10.obj` with `JAW_SPLIT=<fits>`), the build it started from (`<head>_start.obj`) and viewer 2's build of today's head (`<today>/<head>.bin`, from `v2build.mjs`).

The target is the build with the new opening plus the fit's movement made mirror-symmetric, as the jaw's design does: each vertex takes
the mean of its own movement and its mirror point's, flipped across the face. The opening itself stays each eye's own, since the eye curve
builds it. The targets go to `<out>/<head>_target.obj`.

Each stage is scored by how far our skin lies from KOTOR's raw skin (`k0`, sampled every 0.5 mm): the median over the heads of each head's
median and 90th percentile, in mm, per zone. The zones are the mesh's own (`mesh::ZONES`) cut further by place in the shared head frame
(mm, the eyes' line at y = 0): the glabella is the skin within 12 mm of the middle and under 30 mm above the eyes' line, the temples lie
over 48 mm from the middle, and the lid's ledge is the visible skin of "around the eyes" within 4 mm of the opening. Only the skin the fit
moves freely counts (its zone weight at least 0.9 in `flags.json`), and skin behind the eye's centre, the lining of the socket, is left
out."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
from common import *
from gap import sample
from jaw_design_frame import FIRST, HIDDEN, TRIS, LOCAL, WORLD, EXT, EXT1, PARENTS
from scipy.spatial import cKDTree

S, FITS, TODAY, OUT = sys.argv[1:5]
os.makedirs(OUT, exist_ok=True)
FIT = f"_split{0 if PARENTS is None else 1}_l10.obj"
heads = sorted(f[:-len(FIT)] for f in os.listdir(FITS) if f.endswith(FIT))
flags = json.load(open(f"{FITS}/flags.json"))
label, weight = EXT1(flags["label"]), EXT1(flags["zone"])
start = np.array([EXT(LOCAL(obj(f"{FITS}/{h}_start.obj")[0])) for h in heads])
fit = np.array([LOCAL(obj(f"{FITS}/{h}{FIT}")[0]) for h in heads])
today = np.array([EXT(LOCAL(np.fromfile(f"{TODAY}/{h}.bin", "<f4").reshape(-1, 3).astype(float)[FIRST])) for h in heads])
ref = start.mean(0)
x, y = ref[:, 0], ref[:, 1]
free = (weight >= 0.9) & ~HIDDEN


def closest(p, a, b, c):
    """The nearest point of a triangle to p, as weights."""
    ab, ac, ap = b - a, c - a, p - a
    m = np.array([[ab @ ab, ab @ ac], [ab @ ac, ac @ ac]])
    u, v = np.linalg.solve(m, [ab @ ap, ac @ ap])
    if u >= 0 and v >= 0 and u + v <= 1: return np.array([1 - u - v, u, v])
    best = None
    for i, j in ((0, 1), (1, 2), (2, 0)):
        P = (a, b, c); e = P[j] - P[i]; t = np.clip((p - P[i]) @ e / (e @ e), 0, 1); q = P[i] + t * e
        w = np.zeros(3); w[i] = 1 - t; w[j] = t
        if best is None or ((q - p) ** 2).sum() < best[0]: best = (((q - p) ** 2).sum(), w)
    return best[1]


# each moved vertex's mirror point on our mean skin, as a triangle and its weights
skin = TRIS[~HIDDEN[TRIS].any(1)]
cent = ref[skin].mean(1)
mirror = {}
moved = np.abs(fit - start).max((0, 2)) > 1e-3
for i in np.where(moved & ~HIDDEN)[0]:
    q = ref[i] * [-1, 1, 1]
    best = None
    for t in np.argsort(((cent - q) ** 2).sum(1))[:24]:
        w = closest(q, *ref[skin[t]])
        d = ((w @ ref[skin[t]] - q) ** 2).sum()
        if best is None or d < best[0]: best = (d, skin[t], w)
    mirror[i] = best[1:]
FLIP = np.array([-1.0, 1.0, 1.0])
T = fit - start
Ts = T.copy()
for i, (t, w) in mirror.items():
    Ts[:, i] = 0.5 * (T[:, i] + (T[:, t] * w[:, None]).sum(-2) * FLIP)
target = start + Ts
# NOSE_SMOOTH=<rounds> smooths each target with Taubin's method in the band outside the validated nose, which the fit holds: the glabella
# moved onto KOTOR's while the nose stayed, and their border creased (pmha02, David on 2026-11-25). The band is the skin within 8 mm of
# the nose, fading out by 14 mm, and the nose itself does not move.
if os.environ.get("NOSE_SMOOTH"):
    from scipy.sparse import coo_matrix, diags
    _e = np.r_[TRIS[:, [0, 1]], TRIS[:, [1, 2]], TRIS[:, [2, 0]]]; _e = np.r_[_e, _e[:, ::-1]]
    _A = coo_matrix((np.ones(len(_e)), (_e[:, 0], _e[:, 1])), shape=(len(ref), len(ref))).tocsr(); _A.data[:] = 1
    _W = diags(1 / np.maximum(_A.sum(1).A1, 1)) @ _A
    _nose = label == 4
    _d, _ = cKDTree(ref[_nose]).query(ref)
    _w = (np.clip(1 - (_d - 8) / 6, 0, 1) * ~_nose * ~HIDDEN)[:, None]
    for _h in range(len(heads)):
        _p = target[_h]
        for _ in range(int(os.environ["NOSE_SMOOTH"])):
            _s = _p + 0.5 * (_W @ _p - _p); _s = _s - 0.53 * (_W @ _s - _s)
            _p = _w * _s + (1 - _w) * _p
        target[_h] = _p
# UNTANGLE=<rings> smooths each target's movement where its visible skin turns triangles over against the start: the vertices of the
# turned triangles and <rings> rings of neighbours round them, a step at a time until none is turned. The split fits turn small patches
# round the eye openings, and the mirror spreads each one to the other side. Smoothing the positions instead shrank the skin and turned
# new triangles next to the held lid ring, which does not move. Slivers, the triangles under 0.05 mm² on the start (a typical one is
# 2.2 mm²), are left as they are: they sit at the eye corners, where the new opening pinches the skin, and turning one cannot be seen.
if os.environ.get("UNTANGLE"):
    from scipy.sparse import coo_matrix, diags
    _e = np.r_[TRIS[:, [0, 1]], TRIS[:, [1, 2]], TRIS[:, [2, 0]]]; _e = np.r_[_e, _e[:, ::-1]]
    _A = coo_matrix((np.ones(len(_e)), (_e[:, 0], _e[:, 1])), shape=(len(ref), len(ref))).tocsr(); _A.data[:] = 1
    _W = diags(1 / np.maximum(_A.sum(1).A1, 1)) @ _A
    _still = HIDDEN | EXT1(flags["held"]).astype(bool)
    _n = lambda p: np.cross(p[TRIS[:, 1]] - p[TRIS[:, 0]], p[TRIS[:, 2]] - p[TRIS[:, 0]])
    _left, _moved = {}, []
    for _h in range(len(heads)):
        _p, _n0 = target[_h].copy(), _n(start[_h])
        _vis = ~HIDDEN[TRIS].any(1) & (np.linalg.norm(_n0, axis=1) / 2 >= 0.05)
        for _ in range(300):
            _bad = ((_n0 * _n(_p)).sum(1) < 0) & _vis
            if not _bad.any(): break
            _r = np.zeros(len(ref)); _r[TRIS[_bad].ravel()] = 1
            for _k in range(int(os.environ["UNTANGLE"])): _r = np.maximum(_r, (_A @ _r > 0).astype(float))
            _r = (_r > 0) & ~_still
            _d = _p - start[_h]
            _p[_r] += 0.5 * (_W @ _d - _d)[_r]
        if _bad.any(): _left[heads[_h]] = int(_bad.sum())
        _moved.append(np.linalg.norm(_p - target[_h], axis=1).max())
        target[_h] = _p
    print("untangled: largest move per head, median %.2f mm, worst %.2f (%s); heads still turned: %s"
          % (np.median(_moved), max(_moved), heads[int(np.argmax(_moved))], _left or "none"))
tris = obj(f"{FITS}/{heads[0]}{FIT}")[1]
for k, h in enumerate(heads):
    with open(f"{OUT}/{h}_target.obj", "w") as fo:
        fo.write("".join(f"v {a:.7f} {b:.7f} {c:.7f}\n" for a, b, c in WORLD(target[k])))
        fo.write("".join(f"f {a + 1} {b + 1} {c + 1}\n" for a, b, c in tris))

# the zones
near_open = np.zeros(len(ref), bool)
open_edge = np.zeros(len(ref), bool)
for t in TRIS:
    if HIDDEN[t].any():
        for i in t:
            open_edge[i] |= not HIDDEN[i]
d_open, _ = cKDTree(ref[open_edge]).query(ref)
names = ["forehead", "brows", "around the eyes"]
zones = {
    "glabella": free & np.isin(label, [1, 2, 3]) & (np.abs(x) < 12) & (y < 30),
    "temples": free & np.isin(label, [1, 2, 3]) & (np.abs(x) > 48),
}
rest = ~(zones["glabella"] | zones["temples"])
zones["brows"] = free & (label == 2) & rest
zones["forehead"] = free & (label == 1) & rest
zones["lid ledge"] = free & (label == 3) & rest & (d_open < 4) & (y > 0)
zones["around the eyes"] = free & (label == 3) & rest & ~zones["lid ledge"]
ORDER = ["brows", "glabella", "forehead", "temples", "around the eyes", "lid ledge"]
stages = {"today": today, "new opening": start, "fit": fit, "target": target}
res = {s: {z: [] for z in ORDER} for s in stages}
per_head = {}
for k, h in enumerate(heads):
    f = frame(h, f"{S}/k0")
    kv, kt = obj(f"{S}/k0/{h}_kotor.obj")
    K = cKDTree(sample(kv, kt, 0.5))
    lm = json.load(open(f"{S}/lm.json"))[h]
    ez = min(lm["eye_centre_left"][2], lm["eye_centre_right"][2])
    per_head[h] = {}
    for s, P in stages.items():
        q = f(WORLD(P[k]))
        d, _ = K.query(q)
        front = q[:, 2] > ez
        per_head[h][s] = {}
        for z in ORDER:
            m = zones[z] & front
            if m.sum() < 5: continue
            res[s][z].append((np.median(d[m]), np.percentile(d[m], 90)))
            per_head[h][s][z] = float(np.median(d[m]))
json.dump({"zones": {z: int(m.sum()) for z, m in zones.items()}, "heads": per_head}, open(f"{OUT}/scores.json", "w"))
print("| Stage | " + " | ".join(ORDER) + " |")
print("|---|" + "---|" * len(ORDER))
for s in stages:
    print(f"| {s} | " + " | ".join("%.2f / %.2f" % tuple(np.median(np.array(res[s][z]), 0)) for z in ORDER) + " |")
print("vertices per zone:", {z: int(m.sum()) for z, m in zones.items()})
asym = np.linalg.norm(T - Ts, axis=2)[:, list(mirror)]
print("the fit's movement off its mirror: median %.2f mm, 90th %.2f, worst head %s" % (np.median(asym), np.percentile(asym, 90), heads[int(np.argmax(np.median(asym, 1)))]))

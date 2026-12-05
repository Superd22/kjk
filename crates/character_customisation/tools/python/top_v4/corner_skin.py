"""The depth of the skin just outside each eye's outer corner, ours against KOTOR's (item 6 of the top of the face).
`corner_skin.py <scratch> <builds dir> <out.json> [heads...]` reads our builds (`<builds dir>/<head>_handles.obj`, from `eye_ceiling`, or
any mesh in the fit's frame given by `CORNER_MESH=<path with {h}>`, such as a target or a slider build) and
KOTOR's skin (`k0`), in the head frame of `common.frame` (mm, z forward), with KOTOR's outer corners from `lm.json`.

From KOTOR's outer corner, points are taken outward toward the temple at 2, 4, 6 and 8 mm, each at the corner's height and 2 mm above and
below it. At each point the skin's depth is where a ray from straight ahead first meets the skin. The reading is our skin's depth minus
KOTOR's, in mm, positive when ours stands further forward. Each head's eyeball sits at KOTOR's eyeball centre, so the two skins compare as
they are."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
from common import *

S, B, OUT = sys.argv[1:4]
MESH = os.environ.get("CORNER_MESH", f"{B}/{{h}}_handles.obj")
heads = sys.argv[4:] or sorted(f[:-len("_handles.obj")] for f in os.listdir(B) if f.endswith("_handles.obj"))
OUTWARD = (2, 4, 6, 8)
UP = (-2, 0, 2)
LM = json.load(open(f"{S}/lm.json"))


def front_depth(xy, tri):
    """The largest z where a ray along -z through each (x, y) meets the triangles, NaN where it meets none."""
    A, E1, E2 = tri[:, 0], tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0]
    out = np.full(len(xy), np.nan)
    for i, (x, y) in enumerate(xy):
        # barycentric test of (x, y) in each triangle's projection on the xy plane
        d = E1[:, 0] * E2[:, 1] - E1[:, 1] * E2[:, 0]
        ok = np.abs(d) > 1e-12
        px, py = x - A[:, 0], y - A[:, 1]
        u = np.where(ok, (px * E2[:, 1] - py * E2[:, 0]) / np.where(ok, d, 1), -1)
        v = np.where(ok, (E1[:, 0] * py - E1[:, 1] * px) / np.where(ok, d, 1), -1)
        hit = ok & (u >= 0) & (v >= 0) & (u + v <= 1)
        if hit.any():
            out[i] = (A[hit, 2] + u[hit] * E1[hit, 2] + v[hit] * E2[hit, 2]).max()
    return out


res = {}
for h in heads:
    if h not in LM: continue
    f = frame(h, f"{S}/k0")
    kv, kt = obj(f"{S}/k0/{h}_kotor.obj")
    if not os.path.exists(MESH.format(h=h)): continue
    ov, ot = obj(MESH.format(h=h))
    kskin, oskin = kv[kt], f(ov)[ot]
    res[h] = {}
    for side in ("left", "right"):
        c = np.array(LM[h][f"outer_corner_{side}"])
        s = 1.0 if c[0] > 0 else -1.0
        xy = np.array([[c[0] + s * dx, c[1] + dy] for dx in OUTWARD for dy in UP])
        dk, do = front_depth(xy, kskin), front_depth(xy, oskin)
        diff = (do - dk).reshape(len(OUTWARD), len(UP))
        res[h][side] = {"by_outward": [float(np.nanmean(r)) for r in diff], "mean": float(np.nanmean(diff))}
    print(h, {k: round(v["mean"], 2) for k, v in res[h].items()}, flush=True)
json.dump(res, open(OUT, "w"), indent=0)

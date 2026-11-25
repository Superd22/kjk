"""How much each slider of a top-of-the-face design crumples the skin at the ends of its range (David, 2026-11-25: "most features when
pushed hard make the skin crumple rather than move realistically"). `JAW_SPLIT=<fits> crumple.py <heads> name=<design.npz> ...`, run
from `top_face_v4_inputs`, with heads joined by ",".

Each slider is set to its lowest and its highest value over the heads, on each head given, with the head's other values kept. For each
visible edge, the reading is how much the angle between its two triangles changes against the head as it is, in degrees. A slider that
moves the skin as a smooth swell bends each edge by a degree or two; a crumple bends single edges by ten or more. The table gives the
99th percentile and the largest change over the edges the slider moves, slivers left out, the worse of its two ends, as the median over the heads."""
import sys, os
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
import numpy as np
from jaw_design_frame import HIDDEN, TRIS

vis = TRIS[~HIDDEN[TRIS].any(1)]
# each interior edge with its two triangles
_e = {}
for f, t in enumerate(vis):
    for a, b in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0])):
        _e.setdefault((min(a, b), max(a, b)), []).append(f)
pairs = np.array([(k[0], k[1], f[0], f[1]) for k, f in _e.items() if len(f) == 2])


def bends(p):
    n = np.cross(p[vis[:, 1]] - p[vis[:, 0]], p[vis[:, 2]] - p[vis[:, 0]])
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-12)
    return np.degrees(np.arccos(np.clip((n[pairs[:, 2]] * n[pairs[:, 3]]).sum(1), -1, 1)))


def big(p):
    """The edges whose two triangles are 0.05 mm² or more on the head as it is. Slivers pinched at the eye's corners flip at the slightest
    move and cannot be seen (`top_design.py`'s turned triangles leave them out for the same reason)."""
    a = np.linalg.norm(np.cross(p[vis[:, 1]] - p[vis[:, 0]], p[vis[:, 2]] - p[vis[:, 0]]), axis=1) / 2
    return (a[pairs[:, 2]] >= 0.05) & (a[pairs[:, 3]] >= 0.05)


heads_wanted = sys.argv[1].split(",")
for spec in sys.argv[2:]:
    name, path = spec.split("=", 1)
    d = np.load(path)
    heads = [str(h) for h in d["heads"]]
    M, values = d["M"], d["values"]
    print(f"\n{name}\n\n| Slider | Bend change, 99th percentile (degrees) | Largest |\n|---|---|---|")
    rows = []
    for k, n in enumerate(d["names"]):
        moved = np.linalg.norm(M[k], axis=1) > 1e-6
        on = moved[pairs[:, 0]] | moved[pairs[:, 1]]
        p99, mx = [], []
        for h in heads_wanted:
            i = heads.index(h)
            own = d["start"][i] + d["base"] + np.tensordot(values[i], M, 1)
            b0, ok = bends(own), big(own) & on
            worst = (0, 0)
            for end in (values[:, k].min(), values[:, k].max()):
                c = np.abs(bends(own + (end - values[i, k]) * M[k]) - b0)[ok]
                worst = max(worst, (np.percentile(c, 99), c.max()))
            p99.append(worst[0]); mx.append(worst[1])
        rows.append((np.median(p99), np.median(mx)))
        print(f"| {n} | {rows[-1][0]:.1f} | {rows[-1][1]:.1f} |")
    r = np.array(rows)
    print(f"\nmedian over the sliders: 99th percentile {np.median(r[:, 0]):.1f}, largest {np.median(r[:, 1]):.1f}")

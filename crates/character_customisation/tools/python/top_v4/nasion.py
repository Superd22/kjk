"""The crease where the nose meets the brow. David on 2026-11-25: pmha02's target "folds/creates a crease in the nose to brow transition".
`nasion.py <scratch> <out.json> <label>:<folder>:<kind> ... ` reads `<folder>/<head>_<kind>.obj` (our meshes in the fit's frame, metres),
`<folder>/<head>.bin` when kind is "bin" (viewer 2's builds), or KOTOR's skin when the label is "kotor" (`k1all`, smoothed once, since its
raw facets bend sharply anywhere).

Five vertical slices are cut through the nose's top, at 0, 3 and 6 mm either side of the head's middle. Each is followed along the front
of the skin from 25 mm below the eyes' line to 25 mm above it. At each point the skin's lean is the angle of its direction over the next
1.5 mm, and the bend is the lean 1.5 mm above minus the lean 1.5 mm below. The skin turns forward from the nose's bridge into the brow, so
that bend is positive. KOTOR's facets bend 14 to 138 degrees there, so a crease is read as a bend much sharper than today's head's. The reading is the sharpest bend, in degrees,
over the five slices, from 20 mm below the eyes' line to 20 mm above it, and its height."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
from common import *
from lm import X, dense
from jaw_design_frame import FIRST, TRIS

OFFS = (-6, -3, 0, 3, 6)
STEP = 1.5


def front_line(v, t, x):
    """The slice at x, as the front-most piece of skin from 25 mm below the eyes' line to 25 mm above it, going up."""
    best = None
    for L in chain(slice_plane(v, t, X, x)):
        L = dense(L, 0.1)
        m = (L[:, 1] > -25) & (L[:, 1] < 25) & (L[:, 2] > 0)
        if m.sum() < 50: continue
        if best is None or np.median(L[m, 2]) > np.median(best[:, 2]):
            best = L[m]
    if best is None: return None
    return best if best[-1, 1] > best[0, 1] else best[::-1]


def sharpest(L):
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(L[:, 1:], axis=0), axis=1))]
    out = (-np.inf, None)
    for i in range(len(L)):
        a, b = np.searchsorted(s, s[i] - STEP), np.searchsorted(s, s[i] + STEP)
        if a == i or b >= len(L): continue
        lo, hi = L[i] - L[a], L[b] - L[i]
        bend = np.degrees(np.arctan2(hi[2], hi[1]) - np.arctan2(lo[2], lo[1]))
        if -20 < L[i, 1] < 20 and bend > out[0]: out = (bend, float(L[i, 1]))
    return out


if __name__ == "__main__":
    S, outp = sys.argv[1], sys.argv[2]
    runs = [a.split(":") for a in sys.argv[3:]]
    J = json.load(open(f"{S}/lm.json"))
    heads = sorted(f[:-len("_target.obj")] for f in os.listdir(runs[-1][1]) if f.endswith("_target.obj")) if runs[-1][2] == "target" else sorted(J)
    # viewer 2's builds may cover only some heads
    heads = [h for h in heads if all(k != "bin" or os.path.exists(f"{d}/{h}.bin") for _, d, k in runs)]
    out = {}
    for h in heads:
        f, xm = frame(h, f"{S}/k0"), J[h]["mirror_x"]
        out[h] = {}
        for lab, folder, kind in runs:
            if lab == "kotor": v, t = obj(f"{S}/k1all/{h}_kotor.obj")
            elif kind == "bin": v, t = f(np.fromfile(f"{folder}/{h}.bin", "<f4").reshape(-1, 3).astype(float)[FIRST]), TRIS
            else:
                v, t = obj(f"{folder}/{h}_{kind}.obj"); v = f(v)
            best = (-np.inf, None, None)
            for o in OFFS:
                L = front_line(v, t, xm + o)
                if L is None: continue
                b, y = sharpest(L)
                if b > best[0]: best = (b, y, o)
            out[h][lab] = {"bend": float(best[0]), "height": best[1], "offset": best[2]}
        print(h, {k: round(r["bend"], 1) for k, r in out[h].items()}, flush=True)
    json.dump(out, open(outp, "w"))

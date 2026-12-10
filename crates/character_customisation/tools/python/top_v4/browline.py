"""The brow ridge's line from the middle of the face to the end of the brow, against KOTOR's. David on 2026-11-25: Jolee's brow, from the
middle of the nose to the end of the eyebrow, looks nothing like KOTOR's from the front. `browline.py <scratch> <out.json> <label>:<path
with {h}> ...` reads our meshes in the fit's frame (metres) and KOTOR's skin smoothed once (`k1all`).

Vertical slices are cut 0, 8, 16, 24, 32, 40 and 48 mm from the head's middle on its left and right. On each, the brow ridge is the
front-most point between 0 and 35 mm above the eyes' line. The reading is the mean over the slices and both sides of how far ours lies
from KOTOR's in height and in depth, in mm."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
from common import *
from lm import X, dense

OFFS = (0, 8, 16, 24, 32, 40, 48)


def ridge(v, t, x):
    best = None
    for L in chain(slice_plane(v, t, X, x)):
        L = dense(L, 0.2)
        m = (L[:, 1] > 0) & (L[:, 1] < 35)
        if m.sum() < 5: continue
        p = L[m][np.argmax(L[m, 2])]
        if best is None or p[2] > best[2]: best = p
    return best


def line(v, t, xm):
    return {f"{s}{dx}": (None if (p := ridge(v, t, xm + s * dx)) is None else p[1:].tolist()) for s in (1, -1) for dx in OFFS if not (s == -1 and dx == 0)}


if __name__ == "__main__":
    S, outp = sys.argv[1], sys.argv[2]
    runs = [a.split(":", 1) for a in sys.argv[3:]]
    J = json.load(open(f"{S}/lm.json"))
    heads = sorted(h for h in J if all(os.path.exists(p.format(h=h)) for _, p in runs))
    out = {}
    for h in heads:
        f, xm = frame(h, f"{S}/k0"), J[h]["mirror_x"]
        k = line(*obj(f"{S}/k1all/{h}_kotor.obj"), xm)
        out[h] = {}
        for lab, p in runs:
            v, t = obj(p.format(h=h))
            o = line(f(v), t, xm)
            dh = [abs(o[c][0] - k[c][0]) for c in k if k[c] and o[c]]
            dz = [abs(o[c][1] - k[c][1]) for c in k if k[c] and o[c]]
            out[h][lab] = {"height": float(np.mean(dh)), "depth": float(np.mean(dz))}
        print(h, {l: (round(r["height"], 1), round(r["depth"], 1)) for l, r in out[h].items()}, flush=True)
    json.dump(out, open(outp, "w"))
    for lab, _ in runs:
        print(f"{lab}: height off by a median {np.median([out[h][lab]['height'] for h in out]):.2f} mm, depth {np.median([out[h][lab]['depth'] for h in out]):.2f} mm")

"""The inverted V from the top of the nose to the inner corners of the eyes, seen from the front (David, 2026-11-25: "it shows an inverted V
from the top of the nose to the corner of the eyes on the front view"). `vfront.py <scratch> <out.json> <label>:<folder>:<kind> ...` reads
meshes as `nasion.py` does.

The front of the skin is sampled on a grid seen from the front: 1 mm steps from 2 to 16 mm out from the head's middle, both sides, and from
12 mm below to 8 mm above the eyes' line. At each point the skin's sideways slope is how fast it falls back going outward, as an angle (0 is
facing the front, 90 is facing the side). A side of the nose that turns steeply toward the side faces away from the light and draws the
dark lines of the V. The readings are the mean angle over the grid, and `line`, the mean angle within 1.5 mm of the straight line seen
from the front from the top of the nose (2 mm out, 4 mm above the eyes' line) to each inner corner of KOTOR's opening, where the V's dark
lines lie. The map of angles is kept for the pictures."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
from common import *
from jaw_design_frame import FIRST, TRIS

XS = np.arange(2, 16.5, 1.0)
YS = np.arange(-12, 8.5, 1.0)


def front_depth(v, t, P):
    """The front-most depth of the mesh at each (x, y) of P, or nan."""
    A, B, C = v[t[:, 0]], v[t[:, 1]], v[t[:, 2]]
    lo, hi = np.minimum(np.minimum(A, B), C), np.maximum(np.maximum(A, B), C)
    out = np.full(len(P), np.nan)
    for i, p in enumerate(P):
        k = np.nonzero((lo[:, 0] <= p[0]) & (hi[:, 0] >= p[0]) & (lo[:, 1] <= p[1]) & (hi[:, 1] >= p[1]))[0]
        if not len(k): continue
        a, b, c = A[k], B[k], C[k]
        v0, v1, v2 = b[:, :2] - a[:, :2], c[:, :2] - a[:, :2], p[:2] - a[:, :2]
        d = v0[:, 0] * v1[:, 1] - v0[:, 1] * v1[:, 0]
        ok = np.abs(d) > 1e-12
        d = np.where(ok, d, 1)
        u = (v2[:, 0] * v1[:, 1] - v2[:, 1] * v1[:, 0]) / d
        w = (v0[:, 0] * v2[:, 1] - v0[:, 1] * v2[:, 0]) / d
        hit = ok & (u >= -1e-9) & (w >= -1e-9) & (u + w <= 1 + 1e-9)
        if hit.any(): out[i] = (a[hit, 2] + u[hit] * (b[hit, 2] - a[hit, 2]) + w[hit] * (c[hit, 2] - a[hit, 2])).max()
    return out


def read(v, t, xm, ey, inner):
    """The angle map (side, y, x) in degrees, its mean, and the mean along the line to each inner corner (`inner`: {sign: (x out, y up)})."""
    maps, line = [], []
    for sg in (1, -1):
        G = np.array([[xm + sg * x, ey + y, 0] for y in YS for x in XS])
        z = front_depth(v, t, G).reshape(len(YS), len(XS))
        if os.environ.get("VF_DOWN"):
            # the skin facing down instead: how fast it falls back going down, as an angle
            slope = np.gradient(z, YS, axis=0)
        else:
            slope = -np.gradient(z, XS, axis=1)
        a = np.degrees(np.arctan(slope)); maps.append(a)
        if sg in inner:
            p0, p1 = np.array([2.0, 4.0]), np.array(inner[sg])
            X, Y = np.meshgrid(XS, YS); q = np.c_[X.ravel(), Y.ravel()]
            u = np.clip(((q - p0) @ (p1 - p0)) / ((p1 - p0) @ (p1 - p0)), 0, 1)
            near = (np.linalg.norm(q - (p0 + u[:, None] * (p1 - p0)), axis=1) < 1.5) & (u < 0.9)
            line.append(np.nanmean(a.ravel()[near]))
    m = np.array(maps)
    if os.environ.get("VF_DOWN"):
        # the V's height: where the skin turns from facing down (the brow's underside) to facing up, scanning down each column, at the
        # bridge (2 to 6 mm out) minus near the inner corners (11 to 15 mm out)
        def border(col):
            for k in range(len(YS) - 1, 0, -1):
                if YS[k] <= 10 and col[k] >= 0 and col[k - 1] < 0: return YS[k] - 0.5
            return np.nan
        b = np.array([[border(m[s_, :, j]) for j in range(len(XS))] for s_ in range(m.shape[0])])
        mid, out_ = (XS >= 2) & (XS <= 6), (XS >= 11) & (XS <= 15)
        return m, float(np.nanmean(m)), float(np.nanmean(b[:, mid]) - np.nanmean(b[:, out_]))
    return m, float(np.nanmean(m)), float(np.nanmean(line)) if line else float("nan")


if __name__ == "__main__":
    S, outp = sys.argv[1], sys.argv[2]
    runs = [a.split(":") for a in sys.argv[3:]]
    J = json.load(open(f"{S}/lm.json"))
    heads = sorted(f[:-len("_target.obj")] for f in os.listdir(runs[-1][1]) if f.endswith("_target.obj")) if runs[-1][2] == "target" else sorted(J)
    heads = [h for h in heads if all(k != "bin" or os.path.exists(f"{d}/{h}.bin") for _, d, k in runs)]
    if os.environ.get("HEADS"): heads = [h for h in heads if h in os.environ["HEADS"].split(",")]
    out, maps = {}, {}
    for h in heads:
        f, xm = frame(h, f"{S}/k0"), J[h]["mirror_x"]
        ey = np.mean([J[h][f"eye_centre_{s}"][1] for s in ("left", "right") if f"eye_centre_{s}" in J[h]])
        out[h], maps[h] = {}, {}
        inner = {}
        for side, sg in (("left", 1), ("right", -1)):
            if f"rim_{side}" not in J[h]: continue
            rim = np.array(J[h][f"rim_{side}"]); c = rim[np.argmin((rim[:, 0] - xm) * sg)]
            inner[sg] = ((c[0] - xm) * sg, c[1] - ey)
        for lab, folder, kind in runs:
            if lab == "kotor": v, t = obj(f"{S}/k1all/{h}_kotor.obj")
            elif kind == "bin": v, t = f(np.fromfile(f"{folder}/{h}.bin", "<f4").reshape(-1, 3).astype(float)[FIRST]), TRIS
            else:
                v, t = obj(f"{folder}/{h}_{kind}.obj"); v = f(v)
            m, mean, line = read(v, t, xm, ey, inner)
            out[h][lab] = {"mean": mean, "line": line}; maps[h][lab] = np.nan_to_num(m, nan=-1).round(1).tolist()
        print(h, {k: round(x["line"], 1) for k, x in out[h].items()}, flush=True)
    json.dump({"mean": out, "maps": maps, "xs": XS.tolist(), "ys": YS.tolist()}, open(outp, "w"))

"""Link 3, bumps on the meshes. For each vertex of the brow band, a quadric is fitted to the skin within R mm around it, and the vertex's
distance from that quadric along the normal is its bump. A bump or a kink stands off the quadric; a smooth ridge, however strong, does not.
The same reading runs on KOTOR's twice-smoothed skin (`k2all`), so ours can be read against KOTOR's at the same place.
Usage: `bumps.py <scratch> <out.json> [R mm]`, with our heads dumped by `jaw_v4/dumpmesh.mjs` into `<scratch>/ours`.

The brow band is 8 to 55 mm from the head's middle and 4 to 30 mm above the eye line, on skin that faces forward. Each side of the
picture is read apart, because David names the side he sees: the picture's left is the head's right (x < 0)."""
import sys, os, json, numpy as np
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__))]
sys.path.append(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4"))
from scipy.spatial import cKDTree


def weld(v, t, tol=1e-3):
    key = np.round(v / tol).astype(np.int64)
    _, first, inv = np.unique(key, axis=0, return_index=True, return_inverse=True)
    return v[first], inv.ravel()[t]


def normals(v, t):
    n = np.zeros_like(v)
    fn = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    for k in range(3): np.add.at(n, t[:, k], fn)
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-12)


def bumps(v, t, xm, R):
    v, t = weld(v, t)
    n = normals(v, t)
    x, y = v[:, 0] - xm, v[:, 1]
    band = (np.abs(x) >= 8) & (np.abs(x) < 55) & (y >= 4) & (y < 30) & (n[:, 2] > 0.3)
    tree = cKDTree(v)
    out = np.full(len(v), np.nan)
    for i in np.flatnonzero(band):
        idx = tree.query_ball_point(v[i], R)
        if len(idx) < 12: continue
        P = v[idx] - v[i]
        # a frame on the vertex's normal: the quadric is height over the tangent plane
        nn = n[i]; a = np.cross(nn, [0, 1, 0] if abs(nn[1]) < 0.9 else [1, 0, 0]); a /= np.linalg.norm(a); b = np.cross(nn, a)
        u, w, h = P @ a, P @ b, P @ nn
        far = np.hypot(u, w) > 0.5 * R
        if far.sum() < 8: continue
        A = np.c_[np.ones(far.sum()), u[far], w[far], u[far] ** 2, u[far] * w[far], w[far] ** 2]
        c, *_ = np.linalg.lstsq(A, h[far], rcond=None)
        out[i] = -c[0]                     # the vertex's own height over the quadric fitted to its surroundings
    return v, out, band


def score(v, b, xm):
    res = {}
    for side, sel in (("pic_left", v[:, 0] - xm < 0), ("pic_right", v[:, 0] - xm >= 0)):
        a = np.abs(b[sel & np.isfinite(b)])
        if len(a) < 20: continue
        res[side] = {"p95": float(np.percentile(a, 95)), "max": float(a.max()), "over03": float((a > 0.3).mean())}
    return res


if __name__ == "__main__":
    S, outp = sys.argv[1], sys.argv[2]
    R = float(sys.argv[3]) if len(sys.argv) > 3 else 6.0
    os.environ["JAW_OURS"] = f"{S}/ours"
    import common
    common.OURS = f"{S}/ours"
    J = json.load(open(f"{S}/lm.json"))
    out = {}
    for h in sorted(J):
        xm = J[h]["mirror_x"]
        vo, to, _ = common.ours(h, f"{S}/k0")
        vo, bo, _ = bumps(vo, to, xm, R)
        vk, tk = common.obj(f"{S}/k2all/{h}_kotor.obj")
        vk, bk, _ = bumps(vk, tk, xm, R)
        out[h] = {"ours": score(vo, bo, xm), "kotor": score(vk, bk, xm)}
        print(h, {s: round(r["p95"], 2) for s, r in out[h]["ours"].items()}, "kotor", {s: round(r["p95"], 2) for s, r in out[h]["kotor"].items()}, flush=True)
    json.dump(out, open(outp, "w"))

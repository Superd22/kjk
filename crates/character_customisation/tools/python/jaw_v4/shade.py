"""Broad shading per part, a likeness reading of link 4 from version 4's menu. Each head is drawn from the five views with smooth
normals and with its parts, by the same camera in the head frame for KOTOR and for us. The normals are blurred over 3 mm, which removes
the local part (folds, facets and creases are fault readings), and the reading is the mean angle between our blurred normals and KOTOR's
over the pixels of one KOTOR part where both heads are drawn.

`shade.py draw <scratch> <out dir> <head> ...` writes each head's pictures as .npz (set JAW_OURS for our side)."""
import sys, json, numpy as np
from draw import VIEWS, rot

SIZE, SCALE = 320, 2.2


def vertex_normals(v, t):
    n = np.zeros_like(v)
    fn = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    for k in range(3): np.add.at(n, t[:, k], fn)
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-12)


def raster(v, t, part, R, centre, mirror=False):
    """Camera-space normals (SIZE, SIZE, 3, zero where nothing is drawn) and part ids (-1 where nothing is drawn)."""
    q = (v - centre) @ R.T
    n = vertex_normals(v, t) @ R.T
    if mirror: q[:, 0] *= -1; n[:, 0] *= -1
    px = np.c_[SIZE / 2 + q[:, 0] * SCALE, SIZE / 2 - q[:, 1] * SCALE, q[:, 2]]
    zb = np.full((SIZE, SIZE), -1e9); N = np.zeros((SIZE, SIZE, 3)); P = np.full((SIZE, SIZE), -1)
    for tri in t:
        a, b, c = px[tri]
        x0, x1 = int(max(0, min(a[0], b[0], c[0]))), int(min(SIZE - 1, max(a[0], b[0], c[0])))
        y0, y1 = int(max(0, min(a[1], b[1], c[1]))), int(min(SIZE - 1, max(a[1], b[1], c[1])))
        if x1 < x0 or y1 < y0: continue
        den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1])
        if abs(den) < 1e-9: continue
        X, Y = np.meshgrid(np.arange(x0, x1 + 1) + 0.5, np.arange(y0, y1 + 1) + 0.5)
        w0 = ((b[1] - c[1]) * (X - c[0]) + (c[0] - b[0]) * (Y - c[1])) / den
        w1 = ((c[1] - a[1]) * (X - c[0]) + (a[0] - c[0]) * (Y - c[1])) / den
        w2 = 1 - w0 - w1
        m = (w0 >= 0) & (w1 >= 0) & (w2 >= 0)
        z = w0 * a[2] + w1 * b[2] + w2 * c[2]
        sub = zb[y0:y1 + 1, x0:x1 + 1]; m &= z > sub; sub[m] = z[m]
        nn = w0[m, None] * n[tri[0]] + w1[m, None] * n[tri[1]] + w2[m, None] * n[tri[2]]
        N[y0:y1 + 1, x0:x1 + 1][m] = nn
        P[y0:y1 + 1, x0:x1 + 1][m] = np.bincount(part[tri], minlength=8).argmax()
    N /= np.linalg.norm(N, axis=2, keepdims=True) + 1e-12
    return N, P


def blur(N, P, sigma_mm=3.0):
    """The normals blurred over `sigma_mm`, counting only drawn pixels."""
    from scipy.ndimage import gaussian_filter
    s = sigma_mm * SCALE
    w = gaussian_filter((P >= 0).astype(float), s)
    B = np.stack([gaussian_filter(N[..., k].astype(float), s) for k in range(3)], -1) / (w[..., None] + 1e-9)
    return B / (np.linalg.norm(B, axis=2, keepdims=True) + 1e-12)


def angle(A, B):
    return np.degrees(np.arccos(np.clip((A * B).sum(-1), -1, 1)))


if __name__ == "__main__" and sys.argv[1] == "draw":
    from parts import split
    S, out = sys.argv[2], sys.argv[3]
    J = json.load(open(f"{S}/lm.json"))
    for h in sys.argv[4:]:
        v, t, part = split(h, S)
        xm = J[h]["mirror_x"]; centre = np.array([xm, -95.0, -30.0])
        res = {}
        for name, yaw, pitch in VIEWS:
            R = rot(yaw, pitch)
            res[f"{name}_n"], res[f"{name}_p"] = raster(v, t, part, R, centre)
            if name == "front": res["mirror_n"], res["mirror_p"] = raster(v, t, part, R, centre, mirror=True)
        np.savez_compressed(f"{out}/{h}.npz", **{k: (x.astype(np.float16) if x.dtype.kind == "f" else x.astype(np.int8)) for k, x in res.items()})
        print(h, flush=True)

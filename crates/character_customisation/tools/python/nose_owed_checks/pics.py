"""Pictures of the nose in viewer 2's "In game" light (a sky light of 0.75 from white above to 0x444444 below, and a key light of 0.75 from
(-0.5, 0.6, 1.0)), from the mesh's smooth normals, with no paint and no hair. Views: front, turned (three quarters, 55 degrees) and below.
"""
import numpy as np
from PIL import Image, ImageDraw

KEY = np.array([-0.5, 0.6, 1.0]) / np.linalg.norm([-0.5, 0.6, 1.0])
G0 = 0x44 / 255
ROT = np.radians(55)
RY = np.array([[np.cos(ROT), 0, np.sin(ROT)], [0, 1, 0], [-np.sin(ROT), 0, np.cos(ROT)]])
RX = np.array([[1, 0, 0], [0, np.cos(-ROT), -np.sin(-ROT)], [0, np.sin(-ROT), np.cos(-ROT)]])
VIEWS = {"front": None, "turned": RY, "below": RX}


def game(n):
    return 0.75 * (G0 + (1 - G0) * (0.5 * n[..., 1] + 0.5)) + 0.75 * np.clip((n * KEY).sum(-1), 0, None)


def vnormals(V, F):
    fn = np.cross(V[F[:, 1]] - V[F[:, 0]], V[F[:, 2]] - V[F[:, 0]])
    n = np.zeros_like(V)
    for k in range(3): np.add.at(n, F[:, k], fn)
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-12)


def sample(V, F, GX, GY, st):
    """Normals and depth (z) of the front-most skin at each grid point (x, y)."""
    X0, Y0 = GX[0, 0], GY[0, 0]
    N = vnormals(V, F)
    keep = (V[F][:, :, 0].max(1) >= X0 - 1) & (V[F][:, :, 0].min(1) <= GX[0, -1] + 1) & (V[F][:, :, 1].max(1) >= Y0 - 1) & (V[F][:, :, 1].min(1) <= GY[-1, 0] + 1)
    F = F[keep]
    depth = np.full(GX.shape, -np.inf); out = np.full(GX.shape + (3,), np.nan)
    for f in F:
        p = V[f]; a, b, c = p[:, :2]
        d = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1])
        if abs(d) < 1e-12: continue
        i0, i1 = int(np.floor((p[:, 0].min() - X0) / st)), int(np.ceil((p[:, 0].max() - X0) / st))
        j0, j1 = int(np.floor((p[:, 1].min() - Y0) / st)), int(np.ceil((p[:, 1].max() - Y0) / st))
        i0, j0 = max(i0, 0), max(j0, 0); i1, j1 = min(i1, GX.shape[1] - 1), min(j1, GX.shape[0] - 1)
        if i1 < i0 or j1 < j0: continue
        gx, gy = GX[j0:j1 + 1, i0:i1 + 1], GY[j0:j1 + 1, i0:i1 + 1]
        l1 = ((b[1] - c[1]) * (gx - c[0]) + (c[0] - b[0]) * (gy - c[1])) / d
        l2 = ((c[1] - a[1]) * (gx - c[0]) + (a[0] - c[0]) * (gy - c[1])) / d
        l3 = 1 - l1 - l2
        ins = (l1 >= -1e-9) & (l2 >= -1e-9) & (l3 >= -1e-9)
        z = l1 * p[0, 2] + l2 * p[1, 2] + l3 * p[2, 2]
        sub = depth[j0:j1 + 1, i0:i1 + 1]
        win = ins & (z > sub)
        if not win.any(): continue
        sub[win] = z[win]
        n = l1[..., None] * N[f[0]] + l2[..., None] * N[f[1]] + l3[..., None] * N[f[2]]
        n /= np.linalg.norm(n, axis=-1, keepdims=True) + 1e-12
        o = out[j0:j1 + 1, i0:i1 + 1]; o[win] = n[win]
    return out, depth


def oriented(n):
    """The normals face outward; a mesh with reversed triangles has them flipped."""
    return -n if np.nanmean(n[..., 2]) < 0 else n


def picture(V, F, view="front", box=(-40, 40, -75, 20), st=0.3, width=220):
    """One picture. V: vertices in the head frame (mm). View 'front', 'turned' or 'below' turns the head about the nose's middle."""
    if VIEWS[view] is not None: V = (V - [0, -40, 30]) @ VIEWS[view].T + [0, -40, 0]
    GX, GY = np.meshgrid(np.arange(box[0], box[1] + 1e-9, st), np.arange(box[2], box[3] + 1e-9, st))
    s = game(oriented(sample(V, F, GX, GY, st)[0])); s = np.clip(np.nan_to_num(s, nan=0) / 1.5, 0, 1) ** 1.4
    return Image.fromarray((s[::-1] * 255).astype(np.uint8)).resize((width, int(width * GX.shape[0] / GX.shape[1]))).convert("RGB")


def sheet(rows, labels, out, title=None, cell=None):
    """rows: lists of images per row. labels: one text per row."""
    w, h = rows[0][0].size; top = 16
    im = Image.new("RGB", (len(rows[0]) * (w + 2), len(rows) * (h + top + 2) + (18 if title else 0)), "white"); d = ImageDraw.Draw(im)
    y0 = 18 if title else 0
    if title: d.text((3, 3), title, fill="black")
    for r, (row, lab) in enumerate(zip(rows, labels)):
        d.text((3, y0 + r * (h + top + 2) + 2), lab, fill="black")
        for c, p in enumerate(row): im.paste(p, (c * (w + 2), y0 + r * (h + top + 2) + top))
    im.save(out)

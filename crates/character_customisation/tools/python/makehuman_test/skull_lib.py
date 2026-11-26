"""Shared loaders for the skull, the cheeks and the back of the head on the shared base (head-notes/kjk-makehuman-slider-test-2026-11-25.md,
"The skull, the cheeks and the back of the head").

Everything is in the head frame of `Frame::head` (mm, as jaw_lib.py): x across the face (the head's left is +x), y up, z forward, with the
origin between the eyes. KOTOR's raw meshes (jaw_v4_scratch/k0) and viewer builds (mhbuild.mjs, FULL=1) share that frame once the builds go
through LOCAL. The bald references of decision 71 (top_face_v4_inputs/bald/ref) are on our 4,553 merged vertices, in mm."""
import json, os
import numpy as np
from lib import *

K0 = os.path.join(DATA, "jaw_v4_scratch", "k0")
BALD = os.path.join(DATA, "top_face_v4_inputs", "bald")
HAIRED = sorted(f[:-8] for f in os.listdir(need(os.path.join(BALD, "ref"))) if f.endswith("_ref.bin"))
first = np.fromfile(need(os.path.join(INPUT, "first.bin")), np.uint32).astype(np.int64)
group = np.fromfile(need(os.path.join(INPUT, "group.bin")), np.uint32).astype(np.int64)
N0 = len(first)


def frame():
    e = base_eyes()
    o = e.mean(0); x = e[0] - e[1]; apart = np.linalg.norm(x); x /= apart
    y = np.array([0, 1.0, 0]) - x[1] * x; y /= np.linalg.norm(y)
    z = np.cross(x, y); z = -z if z[2] < 0 else z
    R = np.stack([x, y, z]); sc = 63.0 / apart
    return (lambda p: (p - o) @ R.T * sc), R, sc


LOCAL, FR, FSC = frame()


def objf(p):
    v, t = [], []
    for l in open(need(p)):
        if l.startswith("v "):
            v.append([float(x) for x in l.split()[1:4]])
        elif l.startswith("f "):
            t.append([int(x.split("/")[0]) - 1 for x in l.split()[1:4]])
    return np.array(v), np.array(t)


def kotor(h):
    """KOTOR's raw face mesh of head h, in the head frame (mm): vertices and triangles."""
    return objf(os.path.join(K0, f"{h}_kotor.obj"))


def bald(h):
    """The bald reference of a haired head on our merged vertices (mm), and which of them lie on KOTOR's real skin. None for the others."""
    if h not in HAIRED:
        return None, None
    r = np.fromfile(need(os.path.join(BALD, "ref", f"{h}_ref.bin")), np.float64).reshape(-1, 3)
    real = np.fromfile(need(os.path.join(BALD, "ref", f"{h}_real.bin")), np.uint8).astype(bool)
    return r, real


def merged_tris():
    t = group[tris()]
    return t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 0] != t[:, 2])]


def build(bdir, h):
    """A finished build on our merged vertices, in the head frame (mm)."""
    return LOCAL(f32(os.path.join(bdir, f"{h}.bin"))[first])


def build_full(bdir, h):
    """The viewer's own mesh of a FULL=1 build: every vertex in the head frame (mm), and the triangles it draws."""
    v = LOCAL(f32(os.path.join(bdir, f"{h}.full.bin")))
    t = np.fromfile(need(os.path.join(bdir, "full_tris.bin")), np.uint32).reshape(-1, 3).astype(np.int64)
    return v, t


def sample(v, t, step):
    """Points every `step` mm over the triangles t of v, and the index of the triangle each lies on."""
    out, which = [], []
    for k, (a, b, c) in enumerate(v[t]):
        e = max(np.linalg.norm(b - a), np.linalg.norm(c - b), np.linalg.norm(a - c))
        n = max(1, int(np.ceil(e / step)))
        u, w = np.meshgrid(np.arange(n + 1), np.arange(n + 1))
        m = u + w <= n
        u, w = u[m] / n, w[m] / n
        out.append(a + u[:, None] * (b - a) + w[:, None] * (c - a)); which.append(np.full(len(u), k))
    return np.concatenate(out), np.concatenate(which)


def normals(v, t):
    n = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-12)


class Surface:
    """A mesh sampled densely for closest points: query(p) gives each point's distance to the surface, the closest point and the
    surface's normal there (as the triangles are wound)."""
    def __init__(self, v, t, step=0.6):
        from scipy.spatial import cKDTree
        self.p, which = sample(v, t, step)
        self.n = normals(v, t)[which]
        self.tree = cKDTree(self.p)

    def query(self, q):
        d, i = self.tree.query(q)
        return d, self.p[i], self.n[i]


def slice_segments(v, t, y):
    """The segments where the plane at height y (mm) cuts the triangles t of v, as (n, 2, 2) points in (x, z)."""
    d = v[:, 1] - y
    dt = d[t]
    cut = (dt.min(1) < 0) & (dt.max(1) > 0)
    out = []
    for tri in t[cut]:
        p = []
        for a, b in ((0, 1), (1, 2), (2, 0)):
            da, db = d[tri[a]], d[tri[b]]
            if (da < 0) != (db < 0):
                s = da / (da - db)
                q = v[tri[a]] + s * (v[tri[b]] - v[tri[a]])
                p.append([q[0], q[2]])
        if len(p) == 2:
            out.append(p)
    return np.array(out).reshape(-1, 2, 2)


def radial(seg, centre, ang):
    """For rays from centre (x, z) at angles ang (radians, 0 = straight forward +z, positive toward +x), the distance to the outermost
    segment each ray crosses (nan where none)."""
    if len(seg) == 0:
        return np.full(len(ang), np.nan)
    dirs = np.c_[np.sin(ang), np.cos(ang)]
    a = seg[:, 0] - centre; e = seg[:, 1] - seg[:, 0]
    # centre + r*dir = a_pt + s*e  ->  r*dir - s*e = a
    den = dirs[:, None, 0] * (-e[None, :, 1]) - dirs[:, None, 1] * (-e[None, :, 0])
    with np.errstate(divide="ignore", invalid="ignore"):
        r = (a[None, :, 0] * (-e[None, :, 1]) - a[None, :, 1] * (-e[None, :, 0])) / den
        s = (dirs[:, None, 0] * a[None, :, 1] - dirs[:, None, 1] * a[None, :, 0]) / den
    ok = (s >= 0) & (s <= 1) & (r > 0) & np.isfinite(r)
    r = np.where(ok, r, -np.inf).max(1)
    return np.where(np.isfinite(r), r, np.nan)


def front_profile(v, t, ys, half=2.0):
    """The face's front (largest z) at each height ys, over the skin within `half` mm of the middle (x = 0): cut by the planes at
    x = -half, 0 and half, the middle one first."""
    out = np.full(len(ys), np.nan)
    for x0 in (0.0, -half, half):
        w = v[:, [1, 0, 2]].copy(); w[:, 1] -= x0
        seg = slice_segments(w, t, 0.0)  # in (y, z)
        if not len(seg):
            continue
        for i, y in enumerate(ys):
            if not np.isnan(out[i]):
                continue
            a, b = seg[:, 0], seg[:, 1]
            c = (np.minimum(a[:, 0], b[:, 0]) <= y) & (np.maximum(a[:, 0], b[:, 0]) >= y) & (a[:, 0] != b[:, 0])
            if c.any():
                s = (y - a[c, 0]) / (b[c, 0] - a[c, 0])
                out[i] = (a[c, 1] + s * (b[c, 1] - a[c, 1])).max()
    return out


def landmarks(v, t):
    """Heights (y, mm) on a head's middle profile: the nose's tip, the nose's base (subnasale), the mouth (the deepest point between the
    lips), the chin's front (pogonion) and the chin's underside (menton, where the front has fallen 12 mm behind the pogonion)."""
    ys = np.arange(-5.0, -140.0, -0.5)
    z = front_profile(v, t, ys)
    zs = z.copy()
    good = ~np.isnan(zs)
    zs[good] = np.convolve(np.pad(z[good], 2, mode="edge"), np.ones(5) / 5, "valid")
    def arg(lo, hi, f):
        m = (ys <= lo) & (ys >= hi) & good
        i = np.nonzero(m)[0]
        return i[f(zs[i])]
    tip = arg(-10, -50, np.argmax)
    # subnasale: the deepest point within 25 mm below the tip
    sub = arg(ys[tip] - 3, ys[tip] - 25, np.argmin)
    # the upper lip's front, then the mouth's deepest point below it
    ul = arg(ys[sub] - 2, ys[sub] - 22, np.argmax)
    mo = arg(ys[ul] - 1, ys[ul] - 14, np.argmin)
    ll = arg(ys[mo] - 1, ys[mo] - 15, np.argmax)
    fold = arg(ys[ll] - 1, ys[ll] - 20, np.argmin)
    pog = arg(ys[fold] - 1, ys[fold] - 30, np.argmax)
    below = np.nonzero((ys < ys[pog]) & good & (zs < zs[pog] - 12))[0]
    men = below[0] if len(below) else len(ys) - 1
    return {"tip": ys[tip], "subnasale": ys[sub], "mouth": ys[mo], "pogonion": ys[pog], "menton": ys[men],
            "tip_z": zs[tip], "pogonion_z": zs[pog]}

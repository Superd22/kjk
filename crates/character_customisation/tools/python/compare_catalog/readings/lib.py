"""Shared loaders and drawing for the MakeHuman slider test (docs/research/head-notes/kjk-makehuman-slider-test-2026-11-25.md).

Every loader fails loudly when a file or a key is missing, because quiet fallbacks have cost days on the head work."""
import json, os, sys
import numpy as np

HOME = os.path.expanduser("~")
LF = os.path.join(HOME, ".claude/tools/likeness-fit")
DATA = os.path.join(HOME, ".claude/tools/likeness-fit-data")
SL = os.path.join(DATA, "sliders")
WEB = os.path.join(SL, "web")
INPUT = os.path.join(SL, "input")
VC = 4750
# MakeHuman's head is larger than our base (makehuman review, section 4)
MH_SCALE = 0.96


def need(path):
    if not os.path.exists(path):
        raise SystemExit(f"missing file: {path}")
    return path


def f32(path, shape=(-1, 3)):
    a = np.fromfile(need(path), np.float32).astype(np.float64)
    return a.reshape(shape)


def heads():
    """The 57 heads, or only those CATALOG_HEADS names (comma separated), since a catalog run can read a few heads."""
    names = [h["name"] for h in json.load(open(need(os.path.join(WEB, "heads.json"))))]
    want = os.environ.get("CATALOG_HEADS")
    return [n for n in names if n in want.split(",")] if want else names


def base():
    b = f32(os.path.join(WEB, "base.bin"))
    if b.shape != (VC, 3):
        raise SystemExit(f"base.bin has shape {b.shape}")
    return b


def starts():
    s = f32(os.path.join(WEB, "starts_all.bin")).reshape(-1, VC, 3)
    if len(s) != len(heads()):
        raise SystemExit(f"starts_all.bin holds {len(s)} heads, heads.json {len(heads())}")
    return s


def tris():
    return np.fromfile(need(os.path.join(WEB, "triangles.bin")), np.uint32).reshape(-1, 3).astype(np.int64)


def manifest():
    return json.load(open(need(os.path.join(INPUT, "manifest.json"))))


def u8(name):
    return np.fromfile(need(os.path.join(INPUT, name + ".bin")), np.uint8)


def base_eyes():
    return np.fromfile(need(os.path.join(INPUT, "base_eyes.bin")), np.float64).reshape(2, 3)


def head_array(name, key):
    m = manifest()["arrays"]
    k = f"heads/{name}/{key}"
    if k not in m:
        raise SystemExit(f"no array {k} in the manifest")
    a = np.fromfile(need(os.path.join(INPUT, "heads", name, key + ".bin")), m[k]["dtype"])
    return a.reshape(m[k]["shape"])


def zones():
    """Each vertex's zone on the base: the eight face zones of kotor_fit.zones, then the eye's own area (within 14 mm of an eyeball's
    centre), the neck (below the chin), the ears and sides, and the skull and the back of the head for the rest."""
    names = manifest()["zones"]
    z = u8("zone")
    b = base()
    e = base_eyes()
    near_eye = np.min([np.linalg.norm(b - c, axis=1) for c in e], 0)
    skin = u8("skin").astype(bool)
    lm = np.fromfile(need(os.path.join(INPUT, "landmarks.bin")), np.uint32)
    out = np.array([names[k - 1] if k else "" for k in z], dtype=object)
    ey, ez = e[:, 1].mean(), e[:, 2].mean()
    chin_y = b[lm, 1].min()
    rest = out == ""
    out[rest & (near_eye < 0.014)] = "eye area"
    rest = out == ""
    out[rest & (b[:, 1] < chin_y - 0.01)] = "neck"
    rest = out == ""
    out[rest & (np.abs(b[:, 0]) > 0.062) & (b[:, 1] < ey + 0.01) & (b[:, 2] < ez - 0.05)] = "ears and sides"
    rest = out == ""
    out[rest] = "skull and back"
    out[~skin] = "hidden"
    return out


ZONE_ORDER = ["forehead", "brows", "around the eyes", "eye area", "nose", "cheeks", "mouth", "chin", "jaw", "ears and sides",
              "neck", "skull and back"]


def rigid(src, dst, w=None):
    """The turn R and shift t that bring src onto dst by least squares (Kabsch), with optional weights."""
    w = np.ones(len(src)) if w is None else w
    w = w / w.sum()
    ms, md = w @ src, w @ dst
    H = ((src - ms) * w[:, None]).T @ (dst - md)
    U, _, Vt = np.linalg.svd(H)
    d = np.sign(np.linalg.det(Vt.T @ U.T))
    R = Vt.T @ np.diag([1, 1, d]) @ U.T
    return R, md - ms @ R.T


# ---------- drawing ----------

def rot(yaw, pitch=0.0):
    a, b = np.radians(yaw), np.radians(pitch)
    Ry = np.array([[np.cos(a), 0, -np.sin(a)], [0, 1, 0], [np.sin(a), 0, np.cos(a)]])
    Rx = np.array([[1, 0, 0], [0, np.cos(b), -np.sin(b)], [0, np.sin(b), np.cos(b)]])
    return Rx @ Ry


def render(v, t, R, centre, size=360, scale=1.6, colour=None, two_sided=False):
    """A z-buffered picture, lit from the camera's upper left. v in mm. colour is one RGB per vertex in 0..1, or None for clay.
    two_sided draws triangles facing either way, for meshes whose winding is not ours (KOTOR's). Returns an RGB uint8 array."""
    q = (v - centre) @ R.T
    px = np.c_[size / 2 + q[:, 0] * scale, size / 2 - q[:, 1] * scale, q[:, 2]]
    zb = np.full((size, size), -1e9)
    img = np.full((size, size, 3), 255.0)
    light = np.array([-0.4, 0.5, 0.77]); light /= np.linalg.norm(light)
    n = np.cross(q[t[:, 1]] - q[t[:, 0]], q[t[:, 2]] - q[t[:, 0]])
    n /= np.linalg.norm(n, axis=1, keepdims=True) + 1e-12
    col = np.full((len(v), 3), 0.82) if colour is None else colour
    for k, tri in enumerate(t):
        if n[k, 2] <= 0 and not two_sided:
            continue
        a, b, c = px[tri]
        x0, x1 = int(max(0, min(a[0], b[0], c[0]))), int(min(size - 1, max(a[0], b[0], c[0])))
        y0, y1 = int(max(0, min(a[1], b[1], c[1]))), int(min(size - 1, max(a[1], b[1], c[1])))
        if x1 < x0 or y1 < y0:
            continue
        X, Y = np.meshgrid(np.arange(x0, x1 + 1) + 0.5, np.arange(y0, y1 + 1) + 0.5)
        den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1])
        if abs(den) < 1e-9:
            continue
        w0 = ((b[1] - c[1]) * (X - c[0]) + (c[0] - b[0]) * (Y - c[1])) / den
        w1 = ((c[1] - a[1]) * (X - c[0]) + (a[0] - c[0]) * (Y - c[1])) / den
        w2 = 1 - w0 - w1
        inside = (w0 >= -1e-6) & (w1 >= -1e-6) & (w2 >= -1e-6)
        if not inside.any():
            continue
        Z = w0 * a[2] + w1 * b[2] + w2 * c[2]
        yy, xx = Y[inside].astype(int), X[inside].astype(int)
        zz = Z[inside]
        front = zz > zb[yy, xx]
        yy, xx, zz = yy[front], xx[front], zz[front]
        zb[yy, xx] = zz
        nk = n[k] if n[k, 2] > 0 else -n[k]
        sh = 0.35 + 0.65 * max(0.0, float(nk @ light))
        cc = (w0[inside][front, None] * col[tri[0]] + w1[inside][front, None] * col[tri[1]] + w2[inside][front, None] * col[tri[2]])
        img[yy, xx] = 255 * np.clip(cc * sh, 0, 1)
    return img.astype(np.uint8)


def heat(d, top):
    """A colour per value from 0 (white-blue) to top (red), for the size of a movement in mm."""
    x = np.clip(d / top, 0, 1)[:, None]
    stops = np.array([[0.85, 0.88, 0.95], [0.35, 0.6, 0.95], [0.3, 0.85, 0.4], [0.98, 0.85, 0.2], [0.9, 0.15, 0.1]])
    pos = x[:, 0] * (len(stops) - 1)
    i = np.minimum(pos.astype(int), len(stops) - 2)
    f = (pos - i)[:, None]
    return stops[i] * (1 - f) + stops[i + 1] * f


def label(img, text, xy=(6, 4), fill=(0, 0, 0)):
    from PIL import Image, ImageDraw
    im = Image.fromarray(img) if not hasattr(img, "save") else img
    ImageDraw.Draw(im).text(xy, text, fill=fill)
    return np.asarray(im)

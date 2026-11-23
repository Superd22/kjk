"""Shading reading: the angle between our normals and KOTOR's, per part, from viewer 2's normal and position pictures.
python -I shade.py <shots dir> <out.json>"""
import json, sys, glob, os, numpy as np
from PIL import Image
from scipy.ndimage import binary_erosion, label

D, OUT = (sys.argv[1:3] + ["", ""])[:2]
VIEWS = ("front", "three")
PARTS = {
    "root": lambda x, y: (np.abs(x) < 9) & (y >= -4) & (y < 12),
    "bridge": lambda x, y: (np.abs(x) < 7) & (y >= -22) & (y < -4),
    "tip": lambda x, y: (np.abs(x) < 5) & (y >= -40) & (y < -22),
    "wings": lambda x, y: (np.abs(x) >= 5) & (np.abs(x) < 20) & (y >= -40) & (y < -22),
}


def img(f):
    return np.asarray(Image.open(f).convert("RGB")).astype(float) / 255


def normals(f):
    a = img(f)
    n = a * 2 - 1
    n /= np.linalg.norm(n, axis=2, keepdims=True) + 1e-9
    return n, a.sum(2) > 0.05


def positions(f, m):
    a = img(f)
    p = (a - 0.5) * m["R"] + np.array(m["C"])
    eye_y = (m["eyeL"][1] + m["eyeR"][1]) / 2
    return (p[..., 0] - m["mid"]) * 1000, (p[..., 1] - eye_y) * 1000, a.sum(2) > 0.05


def patch(m):
    """The largest connected patch, in pixels."""
    lab, n = label(m)
    return int(np.bincount(lab.ravel())[1:].max()) if n else 0


def read(tag, view):
    m = json.load(open(f"{D}/{tag}.json"))["marks"]
    no, so = normals(f"{D}/{tag}_ours_{view}_normal.png")
    nk, sk = normals(f"{D}/{tag}_kotor_{view}_normal.png")
    x, y, sp = positions(f"{D}/{tag}_ours_{view}_pos.png", m)
    both = binary_erosion(so & sk & sp, iterations=3)
    ang = np.degrees(np.arccos(np.clip((no * nk).sum(2), -1, 1)))
    out = {}
    for name, f in PARTS.items():
        sel = both & f(x, y)
        a = ang[sel]
        out[name] = {"n": int(sel.sum()), "median": float(np.median(a)) if len(a) else None,
                     "p90": float(np.percentile(a, 90)) if len(a) else None, "over10": float((a > 10).mean()) if len(a) else None, "patch15": patch(sel & (ang > 15))}
    return out, ang, both, x, y


if __name__ == "__main__":
    res = {}
    for f in sorted(glob.glob(f"{D}/*.json")):
        tag = os.path.basename(f)[:-5]
        try:
            res[tag] = {v: read(tag, v)[0] for v in VIEWS}
        except FileNotFoundError:
            pass
    json.dump(res, open(OUT, "w"), indent=0)
    print(len(res), "builds read")

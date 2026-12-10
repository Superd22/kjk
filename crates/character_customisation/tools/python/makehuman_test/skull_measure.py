"""The skull's readings, on KOTOR's heads or on viewer builds (head-notes/kjk-makehuman-slider-test-2026-11-25.md, "The skull, the cheeks
and the back of the head").

KOTOR's surface of a head is its raw mesh (skull_lib.kotor), or on the 21 haired heads its bald reference (decision 71), whose filled skull
is marked. A build is lined up on nothing: it shares KOTOR's frame, as the top of the face found.

1. The outline from above. Planes at six heights cut both meshes: the brow (12 mm over the eyes' line), the eyes (0), the cheekbone (35% of
   the way down to the nose's base), the nose's base, the mouth and the jaw (halfway from the mouth to the chin's underside). The heights come
   from KOTOR's own middle profile (skull_lib.landmarks). On each plane, rays from a point 40 mm behind the eyes, every 2 degrees, find the
   outermost skin. The outline runs from the front round each side until KOTOR's skin passes 80 mm behind the eyes, which is in front of
   the ear's root. The gap is the difference of the two radii, in three parts: the front (within 25 degrees of straight ahead), the corner
   (25 to 60 degrees, the cheekbones on the lower planes) and the side (from 60 degrees to the ear's root). Rays that land on a bald
   reference's filled skull are not read.
   Proportions per plane: the half width (the largest |x| in front of the ear's root) and the front's depth (how far the outline stands
   ahead at half of the half width, against at 80% of it).
2. Bulges. At points every 3 mm over the skin of five regions (the temples, the side over the ear, the top, the back, and the skin below
   the ear behind the jaw), the stand-off: how far the skin stands outside KOTOR's surface along KOTOR's normal (negative inside). A
   build's stand-off minus its own mean within 40 mm is its local bulge, which leaves out a skull that is only too large or too small.
   The height over the mean of the skin within 25 mm is also kept, as a reading of the skin's own bending. On builds, the ears' flaps
   (ears/ears_v4.json) are not read: the ear's own shape is its own construction.
3. The rough skull: the width (twice the largest |x| from 45 to 90 mm over the eyes), the length (from the forehead's front at 40 mm over
   the eyes to the back's furthest point), the height (the top over the eyes' line) and the back's slope (the angle of the middle profile
   at the back of the head between 0 and 60 mm over the eyes).

Usage: python -I skull_measure.py kotor <out.json>
       python -I skull_measure.py pairs <out.json> <nearest.json>   (each KOTOR head read against its nearest other KOTOR head)
       python -I skull_measure.py <build dir> <out.json>"""
import json, os, sys
import numpy as np
from scipy.spatial import cKDTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skull_lib import *

CENTRE_Z = -40.0
EAR_Z = -80.0
ANG = np.radians(np.arange(-110, 111, 2.0))
PARTS = {"front": (0, 25), "corner": (25, 60), "side": (60, 111)}
BULGE_R = 25.0
REGIONS = ["temple", "side over the ear", "top", "back", "below the ear"]
LMK = os.path.join(os.path.dirname(os.path.abspath(__file__)), "skull_kotor_landmarks.json")


def region(p):
    """Each point's region of the bulge reading by its place in the head frame (mm), or "" outside them."""
    x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
    out = np.full(len(p), "", dtype=object)
    ear = (x > 50) & (y > -45) & (y < 22) & (z > -118) & (z < -62)
    out[(y > 0) & (y < 45) & (z > -55) & (z < -8) & (x > 38)] = "temple"
    out[(y > -10) & (y < 60) & (z <= -55) & (z > -120) & (x > 45) & ~ear] = "side over the ear"
    out[(y >= 60) & (out == "")] = "top"
    out[(z <= -120) & (y > -50) & (y < 60)] = "back"
    out[(y >= -65) & (y <= -35) & (z > -112) & (z < -75) & (x > 30) & ~ear] = "below the ear"
    return out


def heights(h):
    L = json.load(open(need(LMK)))[h]
    return {"brow": 12.0, "eyes": 0.0, "cheekbone": 0.35 * L["subnasale"], "nose base": L["subnasale"], "mouth": L["mouth"],
            "jaw": 0.5 * (L["mouth"] + L["menton"])}


def outline(v, t, y):
    seg = slice_segments(v, t, y)
    r = radial(seg, np.array([0.0, CENTRE_Z]), ANG)
    return r, seg


def ray_points(r):
    return np.c_[np.sin(ANG) * r, CENTRE_Z + np.cos(ANG) * r]


def proportions(seg):
    """The half width in front of the ear's root and the front's depth, from an outline's segments."""
    if not len(seg):
        return np.nan, np.nan
    p = seg.reshape(-1, 2)
    p = p[p[:, 1] > EAR_Z]
    if not len(p):
        return np.nan, np.nan
    W = np.abs(p[:, 0]).max()
    def front_at(x0):
        z = []
        for s in seg:
            a, b = s
            for sg in (1, -1):
                xa, xb = sg * a[0], sg * b[0]
                if (xa - x0) * (xb - x0) <= 0 and xa != xb:
                    z.append(a[1] + (x0 - xa) / (xb - xa) * (b[1] - a[1]))
        return max(z) if z else np.nan
    return float(W), float(front_at(0.5 * W) - front_at(0.8 * W))


def bulge(v, t, centre=np.array([0.0, -20.0, -70.0])):
    """The bulge reading at points every 3 mm over the skin: (points, height over the local mean in mm, region)."""
    pts, which = sample(v, t, 1.0)
    n = normals(v, t)[which]
    flip = np.sign(np.einsum("ij,ij->i", n, pts - centre))
    n = n * flip[:, None]
    tree = cKDTree(pts)
    keep = np.unique((pts / 3.0).round().astype(np.int64), axis=0, return_index=True)[1]
    q, qn = pts[keep], n[keep]
    reg = region(q)
    on = reg != ""
    q, qn, reg = q[on], qn[on], reg[on]
    nb = tree.query_ball_point(q, BULGE_R)
    mean = np.array([pts[i].mean(0) for i in nb])
    return q, np.einsum("ij,ij->i", qn, q - mean), reg


def skull_rough(v, t):
    v = sample(v, t, 1.0)[0]
    p = v[(v[:, 1] > 45) & (v[:, 1] < 90)]
    width = 2 * np.abs(p[:, 0]).max() if len(p) else np.nan
    mid = v[np.abs(v[:, 0]) < 4]
    top = v[np.abs(v[:, 0]) < 30][:, 1].max()
    f = mid[(mid[:, 1] > 36) & (mid[:, 1] < 44)]
    back = v[(v[:, 1] > -20) & (np.abs(v[:, 0]) < 30)][:, 2].min()
    length = (f[:, 2].max() - back) if len(f) else np.nan
    b = mid[(mid[:, 2] < -100) & (mid[:, 1] > 0) & (mid[:, 1] < 60)]
    slope = np.nan
    if len(b) > 3:
        # the back's slope: the profile's z against y, in degrees from the vertical (positive leans back toward the top)
        k = np.polyfit(b[:, 1], b[:, 2], 1)[0]
        slope = float(np.degrees(np.arctan(-k)))
    return {"width": float(width), "length": float(length), "height": float(top), "back slope": slope}


def standoff(q, h, k_cache={}):
    """How far the points q stand outside KOTOR's surface of head h along its normal (mm), and whether the nearest KOTOR skin is filled."""
    if h not in k_cache:
        kv, kt, fl = kotor_surface(h)
        S = Surface(kv, kt, 1.0)
        c = np.array([0.0, -20.0, -70.0])
        S.n = S.n * np.sign(np.einsum("ij,ij->i", S.n, S.p - c))[:, None]
        k_cache.clear()
        k_cache[h] = (S, kv, fl)
    S, kv, fl = k_cache[h]
    d, cp, n = S.query(q)
    s = np.einsum("ij,ij->i", q - cp, n)
    filled = fl[cKDTree(kv).query(cp)[1]] if fl is not None else np.zeros(len(q), bool)
    return s, filled


def local(q, s, r=40.0):
    tree = cKDTree(q)
    return s - np.array([s[i].mean() for i in tree.query_ball_point(q, r)])


def read(v, t, h, filled=None, against=False, skip=None):
    """Every reading of one head. filled marks v's vertices that a bald reference filled (their rays are not read)."""
    out = {"outline": {}, "props": {}}
    for nm, y in heights(h).items():
        r, seg = outline(v, t, y)
        out["outline"][nm] = r.tolist()
        out["props"][nm] = proportions(seg)
        if filled is not None:
            pp = ray_points(r)
            ok = np.isfinite(r)
            fl = np.zeros(len(r), bool)
            if ok.any():
                tv = cKDTree(v[:, [0, 2]][np.abs(v[:, 1] - y) < 6]) if (np.abs(v[:, 1] - y) < 6).any() else None
                if tv is not None:
                    idx = np.nonzero(np.abs(v[:, 1] - y) < 6)[0]
                    fl[ok] = filled[idx[tv.query(pp[ok])[1]]]
            out.setdefault("filled", {})[nm] = fl.tolist()
        out.setdefault("z", {})[nm] = ray_points(r)[:, 1].tolist()
    q, hb, reg = bulge(v, t)
    if skip is not None:
        keep = ~skip[cKDTree(v).query(q)[1]]
        q, hb, reg = q[keep], hb[keep], reg[keep]
    if filled is not None:
        fq = filled[cKDTree(v).query(q)[1]]
    else:
        fq = np.zeros(len(q), bool)
    out["bulge"] = {"p": q.round(2).tolist(), "h": hb.round(3).tolist(), "region": reg.tolist(), "filled": fq.tolist()}
    if against:
        so, kf = standoff(q, h)
        out["bulge"]["standoff"] = so.round(3).tolist()
        out["bulge"]["local"] = local(q, so).round(3).tolist()
        out["bulge"]["kfilled"] = kf.tolist()
    out["rough"] = skull_rough(v, t)
    return out


def kotor_surface(h):
    """KOTOR's surface of head h: (vertices, triangles, filled marks or None)."""
    ref, real = bald(h)
    if ref is not None:
        T = merged_tris()
        hid = u8("hidden").astype(bool)
        return ref, T[~hid[T].any(1)], ~real
    kv, kt = kotor(h)
    return kv, kt, None


def _kotor_one(h):
    v, t, fl = kotor_surface(h)
    return read(v, t, h, fl)


def _build_one(src, h, T):
    from skull_solve_masks import FLAPS
    skip = np.zeros(N0, bool)
    for ring, inner in FLAPS:
        skip[inner] = True
    return read(build(src, h), T, h, against=True, skip=skip)


def _pair_one(h, o):
    """KOTOR head o read as if it were a build of head h: the stand-off between two real heads, for the marks."""
    v, t, fl = kotor_surface(o)
    r = read(v, t, h, fl, against=True)
    return {"bulge": r["bulge"]}


if __name__ == "__main__":
    src, out_f = sys.argv[1:3]
    names = heads()
    if not os.path.exists(LMK):
        L = {}
        for h in names:
            kv, kt = kotor(h)
            L[h] = {k: float(x) for k, x in landmarks(kv, kt).items()}
        json.dump(L, open(LMK, "w"), indent=0)
    res = {}
    if src == "pairs":
        # each KOTOR head against its nearest other KOTOR head by the outline (skull_report.py's NEAREST, from a file)
        near = json.load(open(sys.argv[3]))
        from multiprocessing import Pool
        with Pool(8) as pool:
            res = dict(zip(names, pool.starmap(_pair_one, [(h, near[h]) for h in names])))
    elif src == "kotor":
        from multiprocessing import Pool
        with Pool(8) as pool:
            res = dict(zip(names, pool.map(_kotor_one, names)))
    else:
        T = merged_tris()
        hid = u8("hidden").astype(bool)
        T = T[~hid[T].any(1)]
        from multiprocessing import Pool
        with Pool(8) as pool:
            res = dict(zip(names, pool.starmap(_build_one, [(src, h, T) for h in names])))
    json.dump(res, open(out_f, "w"))

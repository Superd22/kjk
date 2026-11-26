"""Where the face's features sit in KOTOR's own frame, ours against KOTOR's, per head, from the profile down the middle of the face.

Both meshes are read over a band 2.5 mm each side of the middle in the head frame of `Frame::head`, which our builds share with KOTOR's meshes (the top
of the face puts our eyeballs at KOTOR's eye centres in it). Read on each: the nose tip (the most forward point between 20 and 60 mm under
the eyes), and the rest near the line between the lips (see landmarks). Heights are y, depths z, in mm.
Usage: python -I face_place.py <out.json> <label=build dir> ...   (KOTOR is read from each head's own mesh)"""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from mouth_lib import *

BAND = 2.5  # mm each side of the middle
NAMES = ["nose tip", "nose base", "upper lip", "lip line", "lower lip", "chin fold", "chin front", "chin bottom"]


def profile(v, f, top=10, bottom=-140, zmin=0):
    """The middle profile as points (y, z): the front-most skin at each height, every 0.5 mm, over a band BAND mm each side of the middle,
    read on points sampled over the triangles about 0.3 mm apart. A single cut falls through holes in KOTOR's meshes, between the
    nostrils and in an open slit."""
    a, b, c = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]
    near = (np.minimum(np.minimum(np.abs(a[:, 0]), np.abs(b[:, 0])), np.abs(c[:, 0])) < BAND + 10) & (np.maximum(np.maximum(a[:, 2], b[:, 2]), c[:, 2]) > zmin)
    a, b, c = a[near], b[near], c[near]
    area = np.linalg.norm(np.cross(b - a, c - a), axis=1)
    pts = []
    for t in range(len(a)):
        k = int(np.ceil(np.sqrt(area[t] / 2) / 0.3)) + 1
        u, w = np.meshgrid(np.arange(k + 1), np.arange(k + 1)); m = u + w <= k
        u, w = u[m] / k, w[m] / k
        pts.append(a[t] + u[:, None] * (b[t] - a[t]) + w[:, None] * (c[t] - a[t]))
    P = np.concatenate(pts)
    P = P[(np.abs(P[:, 0]) < BAND) & (P[:, 2] > zmin)]
    ys = np.arange(bottom, top, 0.5)
    z = np.full(len(ys), np.nan)
    k = np.round((P[:, 1] - ys[0]) / 0.5).astype(int)
    ok = (k >= 0) & (k < len(ys))
    np.fmax.at(z, k[ok], P[ok, 2])
    return ys, z


def landmarks(ys, z, line_y):
    """The landmarks on a middle profile, anchored on the height of the line between the lips (line_y), which the lip measure reads on
    KOTOR's meshes and the lip paint's opening gives on ours. Every other pick searches near it, so none falls on the nose's underside or
    a moustache. The nose's base and the fold over the chin are the points deepest behind the straight line between their neighbours (the
    nose tip and the line, the lower lip and the chin's bulge). The upper lip's and the chin's fronts are the points furthest in front of theirs."""
    def pick(lo, hi, f, edge=False):
        """The point chosen by f over the heights lo to hi. A crest that lands on either end of its window is no crest, and reads None."""
        m = (ys >= lo) & (ys <= hi) & ~np.isnan(z)
        if not m.any(): return None
        k = f(z[m]); i = np.nonzero(m)[0][k]
        if not edge and k in (0, m.sum() - 1): return None
        return np.array([ys[i], z[i]])

    def deepest(a, b):
        """The point deepest behind the chord from a to b (between them in height)."""
        m = (ys > min(a[0], b[0])) & (ys < max(a[0], b[0])) & ~np.isnan(z)
        if not m.any(): return None
        t = (ys[m] - a[0]) / (b[0] - a[0]); depth = a[1] + t * (b[1] - a[1]) - z[m]
        i = np.nonzero(m)[0][np.argmax(depth)]
        return np.array([ys[i], z[i]])

    def front(a, b):
        """The point furthest in front of the chord from a to b (between them in height)."""
        m = (ys > b[0]) & (ys < a[0]) & ~np.isnan(z)
        t = (ys[m] - a[0]) / (b[0] - a[0]); i = np.nonzero(m)[0][np.argmax(z[m] - (a[1] + t * (b[1] - a[1])))]
        return np.array([ys[i], z[i]])

    tip = pick(-60, -20, np.argmax, True)
    line = pick(line_y - 2.5, line_y + 2.5, np.argmin, True)  # the deepest point at the line between the lips
    base = deepest(tip, line)  # the nose's base
    ul = front(base, line)  # the upper lip's crest: the point furthest in front of the line from the nose's base to the line between the lips
    ll = pick(line[0] - 16, line[0] - 0.5, np.argmax)  # the lower lip's crest
    out = {"nose tip": tip, "nose base": base, "upper lip": ul, "lip line": line, "lower lip": ll}
    if ll is None:
        return out
    m = (ys < ll[0]) & ~np.isnan(z) & (z > ll[1] - 30)
    cb = np.array([ys[m].min(), z[m][np.argmin(ys[m])]])  # the chin's bottom
    fold = deepest(ll, front(ll, cb))  # the fold over the chin, behind the line from the lower lip to the chin's bulge
    cf = front(fold, cb)  # the chin's front: the point furthest in front of the line from the fold to the bottom
    return out | {"chin fold": fold, "chin front": cf, "chin bottom": cb}


def kotor_line(h, _c={}):
    """The height of KOTOR's line between the lips in the middle, as the lip measure reads it (`sliders lips dump` of KOTOR's meshes)."""
    if not _c:
        _c.update(json.load(open(os.environ.get("KOTOR_LIPS", os.path.join(DATA, "makehuman_test/mouth/values/lips_kotor.json")))))
    return _c[h]["columns"][0][0]["line"][1]


def our_line(P):
    """The height of our line between the lips in the middle: the lip paint's opening, midway along it."""
    return (OPENING @ P)[21, 1]


_SHIFT = json.load(open(os.environ["SHIFT"])) if os.environ.get("SHIFT") else {}  # face_shift.py's, read in KOTOR laid on our upper face


def main():
    out = {"kotor": {}}
    for h in heads():
        kv, kf = kotor_mesh(h)
        out["kotor"][h] = {k: (None if v is None else v.tolist()) for k, v in landmarks(*profile(kv, kf), kotor_line(h)).items()}
    FT = T[SKIN[T].all(1)]
    for arg in sys.argv[2:]:
        lab, d = arg.split("=", 1)
        out[lab] = {}
        for h in heads():
            P = read_dir(d, h) - np.array(_SHIFT.get(h, [0, 0, 0])[:3])
            out[lab][h] = {k: (None if v is None else v.tolist()) for k, v in landmarks(*profile(P, FT), our_line(P)).items()}
        print(f"{lab}: ours minus KOTOR, median over the heads (height y, depth z), and the median miss")
        for n in NAMES:
            dd = np.array([np.subtract(out[lab][h][n], out["kotor"][h][n]) for h in heads() if out[lab][h].get(n) and out["kotor"][h].get(n)])
            unread = sum(1 for h in heads() if not (out[lab][h].get(n) and out["kotor"][h].get(n)))
            print(f"  {n:12s} unread {unread:2d}  bias y {np.median(dd[:, 0]):+5.1f} z {np.median(dd[:, 1]):+5.1f}   miss y {np.median(abs(dd[:, 0])):4.1f} z {np.median(abs(dd[:, 1])):4.1f}   worst |y| {abs(dd[:, 0]).max():4.1f}")
    json.dump(out, open(sys.argv[1], "w"))


if __name__ == "__main__":
    main()

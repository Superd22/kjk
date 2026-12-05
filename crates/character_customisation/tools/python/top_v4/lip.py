"""The skin lip round the eye opening, for link 8 of the top of the face: how much the skin just outside the opening bulges out.
`lip.py <scratch> <out.json> <dir:kind,...> [heads...]` reads KOTOR's heads (kind "kotor") and our builds of `eye_ceiling`
(`<dir>/<head>_<kind>.obj`, rims from `<dir>/read.json`, eyeballs from `<dir>/<head>_balls.json`).

The skin is sampled every 0.3 mm and only what is seen from the front is kept. Each sample's height is its distance from the eyeball's
centre minus that of the nearest point of the opening's edge. The lid normally climbs away from the eye, which is not a lip, so the lip is
the height 0.5 to 1 mm outside the opening seen from the front, above the straight line from the edge to the height 2.5 to 3 mm out. A lip
that bulges reads positive. KOTOR's upper lid is broadly convex and reads positive too, so this compares our builds with each other.
`off_<place>` is the stand-off, which also compares with KOTOR: the skin's height 0.5 to 1.5 mm outside the opening above the sphere
through the opening's edge. It is
read in four places: the upper lid and the lower lid (their middle 60%, from corner to corner), and the inner and outer corners (within
4 mm of each tip)."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
from common import *
from gap import sample
from eye_target import our_balls
from matplotlib.path import Path

PLACES = ("upper", "lower", "inner", "outer")


def seen(P, cell=0.25, depth=0.6):
    """The points of P seen from the front: within `depth` mm of the front-most point in their cell."""
    ij = np.floor(P[:, :2] / cell).astype(int)
    key = ij[:, 0] * 100003 + ij[:, 1]
    order = np.argsort(key)
    k, z = key[order], P[order, 2]
    starts = np.r_[0, np.flatnonzero(np.diff(k)) + 1]
    top = np.maximum.reduceat(z, starts)
    front = np.repeat(top, np.diff(np.r_[starts, len(k)]))
    keep = np.zeros(len(P), bool)
    keep[order] = z > front - depth
    return P[keep]


def lip(P, rim, c, xm, s):
    """The lip in each place, in mm, for one eye: P the skin samples seen from the front, rim the opening (head frame), c the eye's centre."""
    near = np.abs(P[:, :2] - rim[:, :2].mean(0)).max(1) < 25
    Q = P[near]
    out = ~Path(rim[:, :2]).contains_points(Q[:, :2])
    A, B = rim[:, :2], np.roll(rim[:, :2], -1, 0)
    AB = B - A
    t = np.clip((((Q[:, None, :2] - A[None]) * AB[None]).sum(-1)) / ((AB ** 2).sum(-1) + 1e-12), 0, 1)
    d = np.linalg.norm(Q[:, None, :2] - (A[None] + t[..., None] * AB[None]), axis=-1)
    i = d.argmin(1)
    dd = d.min(1)
    near_ring, far_ring = out & (dd > 0.5) & (dd < 1.0), out & (dd > 2.5) & (dd < 3.0)
    edge_r = np.linalg.norm(rim - c, axis=1)
    rise = np.linalg.norm(Q - c, axis=1) - edge_r[i]
    away = (rim[:, 0] - xm) * s
    lo_a, hi_a = away.min(), away.max()
    share = ((rim[:, 0] - xm) * s - lo_a) / (hi_a - lo_a)
    upper = rim[:, 1] > np.interp(rim[:, 0], rim[[away.argmin(), away.argmax()], 0][np.argsort(rim[[away.argmin(), away.argmax()], 0])],
                                  rim[[away.argmin(), away.argmax()], 1][np.argsort(rim[[away.argmin(), away.argmax()], 0])])
    mid = (share > 0.2) & (share < 0.8)
    where = {"upper": upper & mid, "lower": ~upper & mid, "inner": away < lo_a + 4, "outer": away > hi_a - 4}
    r = {}
    # the stand-off: how far the skin 0.5 to 1.5 mm outside the opening stands from the sphere through the opening's edge (its mean
    # distance from the eye's centre), the same on KOTOR's heads and ours, so a recessed eye such as pmhc04's reads high on both
    ball = np.linalg.norm(Q - c, axis=1) - edge_r.mean()
    off_ring = out & (dd > 0.5) & (dd < 1.5)
    for name, m in where.items():
        a, b = near_ring & m[i], far_ring & m[i]
        if a.sum() >= 5 and b.sum() >= 5:
            # the height 0.75 mm out, above the straight line from the edge to the height 2.75 mm out
            r[name] = float(np.median(rise[a]) - np.median(rise[b]) * 0.75 / 2.75)
        if (off_ring & m[i]).sum() >= 5:
            r["off_" + name] = float(np.median(ball[off_ring & m[i]]))
    return r


if __name__ == "__main__":
    S, out_path = sys.argv[1], sys.argv[2]
    runs = [x.split(":") for x in sys.argv[3].split(",")]
    J = json.load(open(f"{S}/lm.json"))
    heads = sys.argv[4:] or sorted(J)
    out = {}
    for h in heads:
        j, xm, f = J[h], J[h]["mirror_x"], frame(h, f"{S}/k0")
        out[h] = {}
        for d, kind in runs:
            if kind == "kotor":
                v, t = obj(f"{S}/k0/{h}_kotor.obj")
                eyes = {s: (np.array(j[f"rim_{s}"]), np.array(j[f"eye_centre_{s}"])) for s in ("left", "right") if f"rim_{s}" in j}
            else:
                p = f"{d}/{h}_{kind}.obj"
                if not os.path.exists(p): continue
                v, t = obj(p)
                v = f(v)
                R = json.load(open(f"{d}/read.json")).get(h, {}).get(kind, {})
                balls = our_balls(h, f"{S}/k0", d)
                eyes = {}
                for c, _ in balls:
                    s = "left" if c[0] > xm else "right"
                    if s in R: eyes[s] = (np.array(R[s]["rim"]), c)
            P = seen(sample(v, t, 0.3))
            out[h][kind if kind == "kotor" else f"{os.path.basename(d)}:{kind}"] = {
                s: lip(P, rim, c, xm, 1 if s == "left" else -1) for s, (rim, c) in eyes.items()}
        print(h, json.dumps(out[h])[:200], flush=True)
    json.dump(out, open(out_path, "w"))

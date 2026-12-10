"""How close our eye openings built by `eye_ceiling` come to KOTOR's, for link 8 of the top of the face.
`eye_read.py <scratch> <ceiling dir> <out.json> <kinds> [heads...]` reads `<ceiling dir>/<head>_<kind>.obj` for each kind (a comma list
such as "own,free,handles") and our eyeballs from `<ceiling dir>/<head>_balls.json`.

Each opening is read as `lm.rim` reads KOTOR's: the place seen from the front where the eyeball lies ahead of the skin. Per side it gives:
- `gap`, the mean distance in mm, seen from the front, from each point of KOTOR's rim to our rim and back, with no line-up, since the
  opening's place on the face counts;
- `gap_max`, the largest of those distances;
- `width`, `height` and `inner`, our opening's width and height and its inner corner's distance from the head's middle, minus KOTOR's;
- `inner_depth` and `outer_depth`, each corner's depth behind its own eyeball's centre, ours minus KOTOR's, over the last 4 mm toward it.
With EYE_CLEAN set, KOTOR's rim is the cleaned one of `eye_target.py`."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
from common import *
from lm import rim, opening
from eye_target import our_balls, kotor_arches, NOT_A_TARGET

CORNER_SPAN = 4.0


def sphere(c, r, n=48):
    """A sphere's triangles, for the front view of `lm.rim`."""
    th, ph = np.meshgrid(np.linspace(0, np.pi, n // 2 + 1), np.linspace(0, 2 * np.pi, n + 1), indexing="ij")
    P = np.stack([np.sin(th) * np.cos(ph), np.sin(th) * np.sin(ph), np.cos(th)], -1) * r + c
    tri = []
    for i in range(n // 2):
        for k in range(n):
            a, b, d, e = P[i, k], P[i, k + 1], P[i + 1, k], P[i + 1, k + 1]
            tri += [[a, d, e], [a, e, b]]
    return np.array(tri)


def to_seg(P, Q):
    """Each point of P's distance to the closed outline Q (2D)."""
    A, B = Q, np.roll(Q, -1, 0)
    AB = B - A
    t = np.clip((((P[:, None] - A[None]) * AB[None]).sum(-1)) / ((AB ** 2).sum(-1) + 1e-12), 0, 1)
    return np.linalg.norm(P[:, None] - (A[None] + t[..., None] * AB[None]), axis=-1).min(1)


def measures(o, xm, s):
    w = (o["outer_corner"][0] - o["inner_corner"][0]) * s
    return w, o["upper_top"][1] - o["lower_bottom"][1], (o["inner_corner"][0] - xm) * s


if __name__ == "__main__":
    S, C, out_path, kinds = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4].split(",")
    J = json.load(open(f"{S}/lm.json"))
    heads = sys.argv[5:] or sorted(J)
    out = {}
    for h in heads:
        if not os.path.exists(f"{C}/{h}_balls.json"): continue
        j, f, xm = J[h], frame(h, f"{S}/k0"), J[h]["mirror_x"]
        balls = our_balls(h, f"{S}/k0", C)
        out[h] = {}
        for kind in kinds:
            p = f"{C}/{h}_{kind}.obj"
            if not os.path.exists(p): continue
            v, t = obj(p)
            v = f(v)
            r = {}
            for c, rad in balls:
                side = "left" if c[0] > xm else "right"
                if f"rim_{side}" not in j: continue
                s = 1 if side == "left" else -1
                ours = rim(v, t, sphere(c, rad), c)
                if ours is None: continue
                # where our opening reaches past the eyeball's outline seen from the front, the skin beside the edge is the inside of the
                # head seen through the opening, behind the eyeball; those points keep their place seen from the front but take the depth
                # of the nearest point whose skin lies in front of the eyeball's back
                bad = ours[:, 2] < c[2] - rad
                if bad.all(): continue
                good = np.where(~bad)[0]
                for i in np.where(bad)[0]:
                    ours[i, 2] = ours[good[np.argmin(np.abs(good - i))], 2]
                # KOTOR's rim, cleaned when EYE_CLEAN is set (`eye_target.py`)
                up, lo = kotor_arches(j, side)
                k = np.r_[up, lo[::-1][1:-1]]
                d = np.r_[to_seg(k[:, :2], ours[:, :2]), to_seg(ours[:, :2], k[:, :2])]
                ko = {n: np.array(j[f"{n}_{side}"]) for n in ("inner_corner", "outer_corner", "upper_top", "lower_bottom")}
                oo = opening(c, ours, xm, s)
                a, b = measures(oo, xm, s), measures(ko, xm, s)
                kc = np.array(j[f"eye_centre_{side}"])
                # each corner's depth behind its own eyeball's centre, ours minus KOTOR's (positive when ours is further forward), as the
                # mean depth of the rim over the last 4 mm toward the corner: at the tip itself the skin runs steeply back, and a single
                # point's depth was off by 6 mm on a tenth of our eyes (on KOTOR's outer corners, noise 0.43 mm against a spread of 2.06)
                def depth(R, inner):
                    a = (R[:, 0] - xm) * s
                    m = a < a.min() + CORNER_SPAN if inner else a > a.max() - CORNER_SPAN
                    return R[m, 2].mean()
                kr = np.array(j[f"rim_{side}"])
                r[side] = {"gap": float(d.mean()), "gap_max": float(d.max()), "width": a[0] - b[0], "height": a[1] - b[1], "inner": a[2] - b[2],
                           "inner_depth": float((depth(ours, True) - c[2]) - (depth(kr, True) - kc[2])),
                           "outer_depth": float((depth(ours, False) - c[2]) - (depth(kr, False) - kc[2])),
                           "no_depth": int(bad.sum()), "rim": ours.tolist()}
            out[h][kind] = r
        print(h, {k: {s: round(x["gap"], 2) for s, x in v.items()} for k, v in out[h].items()}, flush=True)
    json.dump(out, open(out_path, "w"))

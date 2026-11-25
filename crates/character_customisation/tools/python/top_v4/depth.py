"""How deep the eyes sit, and how sharp the ridge along the brow is: two likeness readings David named on pmha06 (2026-11-25), whose eyes
"look like they're deep in sockets" and whose brows show "a top ridge" where KOTOR's low-poly heads show a smooth curve.
`depth.py <scratch> <lm.json> <fold.json> <out.json> [heads...]`, with JAW_OURS set for our heads.

The eye's depth is read from the front of the eyeball (its centre moved forward by its radius) to three places on the skin, each in mm,
positive when the skin stands in front of the eyeball:
- the top of the opening, on the opening's rim;
- the brow, on the middle column, at KOTOR's brow height above the opening (no brow point is picked on our head);
- the cheek, the front-most skin 8 mm below the opening's lowest point, straight under the eye's centre.
The ridge is the sharpest outward bend of the skin over 2 mm, on the walks of `fold.py`, above the walk's lowest climb: where the skin
turns from coming forward to going up at the brow."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__))]
sys.path.append(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4"))
from common import *
from lm import X

KBROW = None


def front_at(v, t, x, y):
    """The front-most skin on the slice at x, at height y."""
    P = np.concatenate(chain(slice_plane(v, t, X, x)) or [np.zeros((0, 3))])
    m = np.abs(P[:, 1] - y) < 0.4
    return P[m][np.argmax(P[m, 2])] if m.any() else None


def ridge(L):
    """The sharpest outward bend over 2 mm of skin, in degrees, above the point where the walk climbs least."""
    L = np.array(L); s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(L, axis=0), axis=1))]
    th = np.unwrap(np.arctan2(np.diff(L[:, 1]), np.diff(L[:, 2]))); sm = (s[1:] + s[:-1]) / 2
    lo = int(np.argmin(th[: max(1, len(th) * 2 // 3)]))
    best = 0.0
    for i in range(lo, len(sm)):
        j = np.searchsorted(sm, sm[i] + 2.0)
        if j >= len(sm): break
        best = max(best, np.degrees(th[j] - th[i]))
    return best


if __name__ == "__main__":
    S, J, F = sys.argv[1], json.load(open(sys.argv[2])), json.load(open(sys.argv[3]))
    KBROW = json.load(open(os.environ["KOTOR_LM"])) if os.environ.get("KOTOR_LM") else J
    heads = sys.argv[5:] or sorted(J)
    out = {}
    for h in heads:
        j = J[h]; v, t = load(h, f"{S}/k0", f"{S}/k2all"); r = {}
        for side in ("left", "right"):
            if f"upper_top_{side}" not in j: continue
            c, rad = np.array(j[f"eye_centre_{side}"]), j[f"eye_radius_{side}"]
            front = c[2] + rad
            top, bot = np.array(j[f"upper_top_{side}"]), np.array(j[f"lower_bottom_{side}"])
            d = {"rim": top[2] - front}
            kb, kt = KBROW[h].get(f"brow_front_mid_{side}"), KBROW[h].get(f"upper_top_{side}")
            C = j.get(f"column_front_mid_{side}")
            if kb and kt and C:
                C = np.array(C); y = top[1] + (kb[1] - kt[1])
                if C[:, 1].min() <= y <= C[:, 1].max(): d["brow"] = float(np.interp(y, C[:, 1], C[:, 2])) - front
            p = front_at(v, t, c[0], bot[1] - 8)
            if p is not None: d["cheek"] = float(p[2] - front)
            walks = [F[h][k]["line"] for k in F.get(h, {}) if k.endswith(side)]
            if walks: d["ridge"] = max(ridge(L) for L in walks)
            r[side] = d
        out[h] = r
        print(h, {s: {k: round(x, 1) for k, x in d.items()} for s, d in r.items()}, flush=True)
    json.dump(out, open(sys.argv[4], "w"))

"""KOTOR's eye openings laid on our eyeballs, as curves for `eye_ceiling` (link 8 of the top of the face).
`eye_target.py <scratch> <balls dir> <out dir> [heads...]` reads KOTOR's rims from `<scratch>/lm.json` and our eyeballs from
`<balls dir>/<head>_balls.json` (written by `eye_ceiling`), and writes `<out dir>/<head>.json`.

Each point of KOTOR's rim, seen from the front, is moved straight back or forward onto the front of our eyeball, so that our opening
seen from the front is KOTOR's. A point that lies beyond our eyeball's outline seen from the front cannot be reached. It is pulled in to
97% of the radius and counted in `<out dir>/reach.json`. The rim is split at KOTOR's two corners into the upper and lower arches, each
from the inner corner to the outer one, and written in the fit's frame (metres)."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
from common import *

REACH = 0.97
N = 161


def our_balls(name, k0, balls_dir):
    """Our two eyeballs as the curve's maker reads them, in the head frame: (centre, radius in mm)."""
    f = frame(name, k0)
    out = []
    for b in json.load(open(f"{balls_dir}/{name}_balls.json")):
        c = np.array(b["centre"])
        cm = f(c[None])[0]
        r = np.mean([np.linalg.norm(f((c + b["radius"] * a)[None])[0] - cm) for a in np.eye(3)])
        out.append((cm, r))
    return out


def resample(P, n=N):
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    g = np.linspace(0, s[-1], n)
    return np.c_[[np.interp(g, s, P[:, k]) for k in range(P.shape[1])]].T


def arches(rim, inner, outer):
    """The rim's two paths from the inner corner to the outer one, the upper first."""
    n = len(rim)
    a = [rim[(inner + k) % n] for k in range((outer - inner) % n + 1)]
    b = [rim[(inner - k) % n] for k in range((inner - outer) % n + 1)]
    a, b = np.array(a), np.array(b)
    return (a, b) if a[:, 1].mean() > b[:, 1].mean() else (b, a)


def onto(P, c, r):
    """The points P (head frame, mm) moved onto the sphere (c, r), and how many lay beyond its outline seen from the front. With
    EYE_PROJECT=radial, each point moves toward or away from the sphere's centre, which keeps its direction and so its depth round the
    eyeball. Otherwise it moves along z onto the sphere's front, which keeps the outline seen from the front but loses the depth: KOTOR's
    outer corner sits about 12 mm behind the top of its opening, round the side of its eyeball."""
    if os.environ.get("EYE_PROJECT") == "radial":
        d = P - c
        return c + r * d / np.linalg.norm(d, axis=1, keepdims=True), 0
    d = P[:, :2] - c[:2]
    k = np.linalg.norm(d, axis=1)
    far = k > REACH * r
    d[far] *= (REACH * r / k[far])[:, None]
    z = c[2] + np.sqrt(np.maximum(r * r - (d ** 2).sum(1), 0))
    return np.c_[c[:2] + d, z], int(far.sum())


if __name__ == "__main__":
    S, B, O = sys.argv[1], sys.argv[2], sys.argv[3]
    J = json.load(open(f"{S}/lm.json"))
    heads = sys.argv[4:] or sorted(J)
    os.makedirs(O, exist_ok=True)
    reach = {}
    for h in heads:
        j = J[h]
        if not os.path.exists(f"{B}/{h}_balls.json"): continue
        back = unframe(h, f"{S}/k0")
        xm = j["mirror_x"]
        out, rr = {}, {}
        for c, r in our_balls(h, f"{S}/k0", B):
            side = "left" if c[0] > xm else "right"
            if f"rim_{side}" not in j: continue
            rim = np.array(j[f"rim_{side}"])
            s = 1 if side == "left" else -1
            away = (rim[:, 0] - xm) * s
            up, lo = arches(rim, int(np.argmin(away)), int(np.argmax(away)))
            up, nu = onto(resample(up), c, r)
            lo, nl = onto(resample(lo), c, r)
            out[side] = {"upper": back(up).tolist(), "lower": back(lo).tolist()}
            rr[side] = (nu + nl) / (2 * N)
        json.dump(out, open(f"{O}/{h}.json", "w"))
        reach[h] = rr
        print(h, {k: round(v, 2) for k, v in rr.items()}, flush=True)
    json.dump(reach, open(f"{O}/reach.json", "w"), indent=0)

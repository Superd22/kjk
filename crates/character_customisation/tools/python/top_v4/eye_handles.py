"""The eye curve's ten handles fitted to KOTOR's opening, for link 8 of the top of the face.
`eye_handles.py <targets dir> <balls dir> <values dir> <out dir> [heads...]` reads the curves of `eye_target.py`, our eyeballs from
`eye_ceiling`'s `<head>_balls.json` and each head's slider values in viewer 2, and writes `<out dir>/<head>.json` in the form of the
values files, with the ten handles replaced, for `eye_ceiling`'s `EYE_FITTED`.

The handles draw one curve that both eyes share, so they are fitted to both sides at once. Each side's target is turned into the maker's
flat map of the eyeball (`head_eye_curve::curve::flat`, times the radius, in mm), and the handles' curve (`Target::from_handles`) is
fitted to it by the distance from each point of one curve to the other. The handles are held only to wide bounds, not to the sliders'
ranges, so that the fit shows what the curve can reach. `<out dir>/fit.json` holds each head's mean distance in the flat map, and which
handles left their slider's range."""
import sys, os, json
import numpy as np
from scipy.optimize import least_squares

HANDLES = ["Inner corner place", "Inner corner height", "Outer corner place", "Outer corner height", "Upper lid height", "Upper lid peak place",
           "Lower lid depth", "Lower lid low point place", "Inner corner shape", "Outer corner shape"]
# Lower lid depth may go below 0, a lower lid that curves upward between low corners (Canderous, David on 2026-11-25). EYE_SHAPE_BOUND=<k>
# widens both corner shapes' bounds from 3 to k, to count the heads that want more.
LOW = [0, -15, 0, -15, 0, 0.05, -10, 0.05, -3, -3]
HIGH = [35, 15, 40, 15, 20, 0.95, 20, 0.95, 3, 3]
if os.environ.get("EYE_SHAPE_BOUND"):
    LOW[8] = LOW[9] = -float(os.environ["EYE_SHAPE_BOUND"]); HIGH[8] = HIGH[9] = float(os.environ["EYE_SHAPE_BOUND"])
N = 81


def arch(s, m, qi, qo):
    m = np.clip(m, 0.05, 0.95)
    t = np.where(s < m, s / m, (1 - s) / (1 - m))
    q = np.where(s < m, qi, qo)
    t = np.clip(t, 0, 1)
    return (1 - (1 - t) ** 2) ** q


def shape_q(k):
    return np.exp(-k * np.log(2.5))


def handle_curve(h):
    """The handles' upper and lower arches in the flat map (mm), as `Target::from_handles` draws them before `unflat`."""
    pin, pout = np.array([-h[0], h[1]]), np.array([h[2], h[3]])
    c = pout - pin
    e = c / max(np.linalg.norm(c), 1e-9)
    nrm = np.array([-e[1], e[0]])
    s = np.linspace(0, 1, N)
    qi, qo = shape_q(h[8]), shape_q(h[9])
    up = pin + s[:, None] * c + nrm * (h[4] * arch(s, h[5], qi, qo))[:, None]
    lo = pin + s[:, None] * c + nrm * (-h[6] * arch(s, h[7], qi, qo))[:, None]
    return up, lo


def flat(P, ball):
    """Points of the fit's frame (metres) in the maker's flat map of the eyeball (mm)."""
    A = np.array(ball["axes"]).T
    q = np.linalg.solve(A, (np.asarray(P) - ball["centre"]).T).T
    d = q / np.linalg.norm(q, axis=1, keepdims=True)
    th, ph = np.arctan2(d[:, 1], d[:, 0]), np.arctan2(np.hypot(d[:, 0], d[:, 1]), d[:, 2])
    return np.c_[ph * np.cos(th), ph * np.sin(th)] * ball["radius_mm"]


def nearest(P, Q):
    """Each point of P's distance to the polyline Q."""
    A, B = Q[:-1], Q[1:]
    AB = B - A
    t = np.clip(((P[:, None] - A[None]) * AB[None]).sum(-1) / ((AB ** 2).sum(-1) + 1e-12), 0, 1)
    return np.linalg.norm(P[:, None] - (A[None] + t[..., None] * AB[None]), axis=-1).min(1)


def _residuals(h, tg):
    up, lo = handle_curve(h)
    tu, tl = tg
    return [nearest(tu, up), nearest(up, tu), nearest(tl, lo), nearest(lo, tl)]


def fit(targets, h0):
    def res(h):
        up, lo = handle_curve(h)
        r = []
        for tu, tl in targets:
            r += [nearest(tu, up), nearest(up, tu), nearest(tl, lo), nearest(lo, tl)]
        return np.concatenate(r)
    x0 = np.clip(h0, LOW, HIGH)
    # a robust loss: beyond 0.3 mm a point's pull grows only with its distance, so one stray point of KOTOR's outline cannot drag the curve
    best = least_squares(res, x0, bounds=(LOW, HIGH), x_scale=[2, 2, 2, 2, 2, 0.1, 2, 0.1, 0.5, 0.5], loss="soft_l1", f_scale=0.3)
    return best.x, float(np.mean(res(best.x)))


if __name__ == "__main__":
    T, B, V, O = sys.argv[1:5]
    heads = sys.argv[5:] or sorted(f[:-5] for f in os.listdir(T) if f.endswith(".json") and f != "reach.json")
    os.makedirs(O, exist_ok=True)
    report = {}
    for h in heads:
        # `eye_target.py` writes no curve for the heads of its NOT_A_TARGET
        if not os.path.exists(f"{T}/{h}.json") or not os.path.exists(f"{B}/{h}_balls.json"): continue
        t, balls, vals = json.load(open(f"{T}/{h}.json")), json.load(open(f"{B}/{h}_balls.json")), json.load(open(f"{V}/{h}.json"))
        targets = []
        for side, arcs in t.items():
            c = np.mean(arcs["upper"], 0)
            ball = min(balls, key=lambda b: np.linalg.norm(np.array(b["centre"]) - c))
            targets.append((flat(arcs["upper"], ball), flat(arcs["lower"], ball)))
        if not targets: continue
        idx = [next(i for i, m in enumerate(vals["meta"]) if m["measure"] == n) for n in HANDLES]
        h0 = np.array([vals["values"][i] for i in idx])
        x, gap = fit(targets, h0)
        for i, k in enumerate(idx):
            vals["values"][k] = float(x[i])
        report[h] = {"gap": gap, "handles": dict(zip(HANDLES, map(float, x))), "start": dict(zip(HANDLES, map(float, h0)))}
        # EYE_SPLIT=<mm>: each eye is also fitted on its own, and a head whose eyes come that much closer on average to KOTOR's two
        # outlines gets its eyes split: the handles take the left eye's fit, and the right eye's differences go into the sliders whose
        # measure is the handle followed by " right" (`set::RIGHT`). Its other heads keep one curve for both eyes, with differences of 0.
        if os.environ.get("EYE_SPLIT") and len(t) == 2:
            sides = list(t)
            own = [fit([tg], x) for tg in targets]
            shared = [float(np.mean(np.concatenate(_residuals(x, tg)))) for tg in targets]
            gain = float(np.mean([a - b[1] for a, b in zip(shared, own)]))
            split = gain >= float(os.environ["EYE_SPLIT"])
            left, right = own[sides.index("left")][0], own[sides.index("right")][0]
            if split:
                for i, k in enumerate(idx):
                    vals["values"][k] = float(left[i])
            for i, n in enumerate(HANDLES):
                vals["meta"].append({"feature": "eyes", "name": f"{n} right", "kind": "curve", "measure": f"{n} right"})
                vals["values"].append(float(right[i] - left[i]) if split else 0.0)
            report[h].update({"split": split, "gain": gain, "left": dict(zip(HANDLES, map(float, left))), "right": dict(zip(HANDLES, map(float, right)))})
        json.dump(vals, open(f"{O}/{h}.json", "w"))
        print(h, round(gap, 2), np.round(x, 2), flush=True)
    json.dump(report, open(f"{O}/fit.json", "w"), indent=0)

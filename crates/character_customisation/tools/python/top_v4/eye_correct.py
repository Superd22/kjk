"""One round of correcting the curves of `eye_target.py` so that the opening seen from the front lands on KOTOR's, for link 8.
`eye_correct.py <scratch> <targets dir> <balls dir> <read.json> <out dir> [heads...]`, with the same EYE_CLEAN as the targets.

The construction lays the lid's edge on the curve and lifts the skin a little above the eyeball. Near the corners the eyeball is seen
almost edge on, so that lift hides part of it, and the opening seen from the front comes out about 1 mm narrower than its curve. Each
point of the curve stands for a point of KOTOR's outline (both arches are resampled the same way). Its distance seen from the front to
our opening as `eye_read.py` read it is added to the curve point, which is then put back on the eyeball."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
from common import *
from eye_target import our_balls, kotor_arches, resample, NOT_A_TARGET


def nearest_on(P, Q):
    """For each point of P (2D), the nearest point of the closed outline Q (2D)."""
    A, B = Q, np.roll(Q, -1, 0)
    AB = B - A
    t = np.clip((((P[:, None] - A[None]) * AB[None]).sum(-1)) / ((AB ** 2).sum(-1) + 1e-12), 0, 1)
    X = A[None] + t[..., None] * AB[None]
    i = np.argmin(np.linalg.norm(P[:, None] - X, axis=-1), axis=1)
    return X[np.arange(len(P)), i]


if __name__ == "__main__":
    S, T, B, R, O = sys.argv[1:6]
    J, read = json.load(open(f"{S}/lm.json")), json.load(open(R))
    heads = sys.argv[6:] or sorted(f[:-5] for f in os.listdir(T) if f.endswith(".json") and f != "reach.json")
    os.makedirs(O, exist_ok=True)
    moved = []
    for h in heads:
        if h in NOT_A_TARGET or h not in read or not os.path.exists(f"{T}/{h}.json"): continue
        f, back = frame(h, f"{S}/k0"), unframe(h, f"{S}/k0")
        t = json.load(open(f"{T}/{h}.json"))
        balls = our_balls(h, f"{S}/k0", B)
        out = {}
        for side, arcs in t.items():
            ours = read[h].get("free", {}).get(side)
            if ours is None: out[side] = arcs; continue
            rim = np.array(ours["rim"])[:, :2]
            k_up, k_lo = kotor_arches(J[h], side)
            c, r = min(balls, key=lambda b: np.linalg.norm(b[0] - f(np.array(arcs["upper"]))[0]))
            new = {}
            for name, K in (("upper", resample(k_up)), ("lower", resample(k_lo))):
                P = f(np.array(arcs[name]))
                shift = K[:, :2] - nearest_on(K[:, :2], rim)
                P[:, :2] += shift
                d = P - c
                P = c + r * d / np.linalg.norm(d, axis=1, keepdims=True)
                new[name] = back(P).tolist()
                moved.append(np.linalg.norm(shift, axis=1).mean())
            out[side] = new
        json.dump(out, open(f"{O}/{h}.json", "w"))
    print("mean shift seen from the front: median %.2f mm" % np.median(moved))

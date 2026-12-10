"""The fold under the brow, a fault reading for link 3. David on 2026-11-25: our brows "fold on themselves rather than just curve into the
eyes". `fold.py <scratch> <lm.json> <out.json> [heads...]`, with JAW_OURS set for our heads.

On each column over the eye (`lm.py`'s inner, middle and outer columns), the slice is followed along the skin itself, from the top of the
opening up to 25 mm above it. A front-most profile cannot see a fold, because the fold's underside hides behind its front. At each point
the skin's climb is how steeply it rises, seen from the side, over 2 mm of skin (1 mm read KOTOR's small zigzags at the lid's edge): 90 degrees runs straight up, 0 runs level, and below 0
the skin goes down. Skin that curves into the eye keeps climbing. A ledge runs level, and a fold goes down. The reading is the lowest
climb on the walk, and where on the column it is."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__))]
sys.path.append(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4"))
from common import *
from lm import X, dense

COLS = ("inner", "mid", "outer")


def walk(v, t, x, top, reach=25.0):
    """The slice at x as one line along the skin, from the top of the opening upward. The slice breaks where it crosses the opening, and
    on our heads both the upper and the lower piece touch the opening's top. So each piece is walked both ways from its point nearest the
    top, and the walk kept is the one that stands highest 8 mm along the skin and stays in front."""
    best = None
    for L in chain(slice_plane(v, t, X, x)):
        L = dense(L, 0.1)
        d = np.hypot(L[:, 1] - top[1], L[:, 2] - top[2])
        k = int(np.argmin(d))
        if d[k] > 3: continue
        for up in (L[k:], L[:k + 1][::-1]):
            if len(up) < 90: continue
            rise = up[80, 1] - top[1]
            # our skin at the hole goes on into a lining of the socket behind the eyeball, which first rises in front and then goes back,
            # so a walk that goes more than 5 mm behind the opening's top below the reading's top height is that lining and is not taken
            w = up[(up[:, 1] <= top[1] + reach) & (np.r_[0, np.cumsum(np.linalg.norm(np.diff(up, axis=0), axis=1))] < 60)]
            if w[:, 2].min() < top[2] - 5: continue
            if rise > 2 and (best is None or rise > best[0]): best = (rise, up)
    if best is None: return None
    P = best[1]
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    P = P[s < 60]
    return P[P[:, 1] <= top[1] + reach]


def heading(P, step=2.0):
    """The climb at each point, over `step` mm of skin ahead of it: how steeply the skin rises, in degrees, whether it heads to the
    front or to the back. 90 runs straight up, 0 runs level, and below 0 the skin goes down."""
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    out = []
    for i in range(len(P)):
        j = np.searchsorted(s, s[i] + step)
        if j >= len(P): break
        d = P[j] - P[i]
        out.append(np.degrees(np.arcsin(np.clip(d[1] / (np.linalg.norm(d[1:]) + 1e-12), -1, 1))))
    return np.array(out), s[:len(out)]


if __name__ == "__main__":
    S, J = sys.argv[1], json.load(open(sys.argv[2]))
    heads = sys.argv[4:] or sorted(J)
    out = {}
    for h in heads:
        j = J[h]
        v, t = load(h, f"{S}/k0", f"{S}/k2all")
        r = {}
        for side in ("left", "right"):
            top = j.get(f"upper_top_{side}")
            if top is None: continue
            for c in COLS:
                C = j.get(f"column_front_{c}_{side}")
                if not C: continue
                x = C[0][0]
                rim = np.array(j[f"rim_{side}"]); up = rim[rim[:, 1] > j[f"eye_centre_{side}"][1]]
                if not len(up): continue
                rt = up[np.argmin(np.abs(up[:, 0] - x))]
                P = walk(v, t, x, rt)
                if P is None or len(P) < 20: continue
                a, _ = heading(P)
                # skin less than 1.5 mm above the opening's top is the lid's own edge, which runs level on KOTOR's heads and is not the fold
                m = P[:len(a), 1] > rt[1] + 1.5
                if not m.any(): continue
                k = np.flatnonzero(m)[np.argmin(a[m])]
                r[f"{c}_{side}"] = {"lowest": float(a[k]), "at": P[k].tolist(), "height": float(P[k, 1] - rt[1]), "line": P[::5].tolist()}
        out[h] = r
        print(h, " ".join(f"{k}:{v['lowest']:.0f}" for k, v in r.items()), flush=True)
    json.dump(out, open(sys.argv[3], "w"))

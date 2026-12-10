"""Pins for `top_ceiling`: each vertex on the edge of our eye opening goes onto KOTOR's opening outline. KOTOR's opening is not an edge of
its skin but the line where the eyeball shows through, so pulling our skin onto KOTOR's cannot reshape our opening.
`rim_pins.py <scratch> <ceiling out> <pins dir> heads...` reads `<ceiling out>/<head>_start.obj` and the rims of `<scratch>/lm.json`, and
writes `<pins dir>/<head>.json` as a list of [vertex, x, y, z] in KOTOR's own coordinates (metres).

The mesh is closed at the eyes by hidden triangles, so our opening's edge is the border of the visible skin (`flags.json` of
`top_ceiling` gives the hidden vertices): the loop of that border nearest each of KOTOR's eye centres. Each of its vertices goes to the point of KOTOR's
rim at the same angle round the opening's middle, seen from the front, with the two outlines first scaled to the same width and height
around their middles, so that the corners go to the corners."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
from common import *
from collections import Counter


def boundary_loops(t):
    c = Counter(tuple(sorted(e)) for f in t for e in ((f[0], f[1]), (f[1], f[2]), (f[2], f[0])))
    edges = [e for e, k in c.items() if k == 1]
    adj = {}
    for a, b in edges:
        adj.setdefault(a, []).append(b); adj.setdefault(b, []).append(a)
    seen, loops = set(), []
    for s in adj:
        if s in seen: continue
        loop, cur, prev = [s], s, None
        seen.add(s)
        while True:
            nxt = [x for x in adj[cur] if x != prev and x not in seen]
            if not nxt: break
            prev, cur = cur, nxt[0]; loop.append(cur); seen.add(cur)
        loops.append(loop)
    return loops


def angles(P, mid, half):
    q = (P[:, :2] - mid) / half
    return np.arctan2(q[:, 1], q[:, 0])


if __name__ == "__main__":
    S, C, out = sys.argv[1], sys.argv[2], sys.argv[3]
    os.makedirs(out, exist_ok=True)
    J = json.load(open(f"{S}/lm.json"))
    for h in sys.argv[4:]:
        f, uf = frame(h, f"{S}/k0"), unframe(h, f"{S}/k0")
        v, t = obj(f"{C}/{h}_start.obj")
        vl = f(v)
        hid = np.array(json.load(open(f"{C}/flags.json"))["hidden"])
        loops = [np.array(L) for L in boundary_loops(t[~hid[t].any(1)]) if len(L) > 8]
        pins = []
        for side in ("left", "right"):
            if f"rim_{side}" not in J[h]: continue
            rim = np.array(J[h][f"rim_{side}"]); c = np.array(J[h][f"eye_centre_{side}"])
            L = min(loops, key=lambda L: np.linalg.norm(vl[L].mean(0)[:2] - c[:2]))
            P = vl[L]
            om, oh = (P[:, :2].max(0) + P[:, :2].min(0)) / 2, (P[:, :2].max(0) - P[:, :2].min(0)) / 2
            km, kh = (rim[:, :2].max(0) + rim[:, :2].min(0)) / 2, (rim[:, :2].max(0) - rim[:, :2].min(0)) / 2
            ao, ak = angles(P, om, oh), angles(rim, km, kh)
            o = np.argsort(ak); ak, R = ak[o], rim[o]
            ak = np.r_[ak - 2 * np.pi, ak, ak + 2 * np.pi]; R = np.r_[R, R, R]
            for i, a in zip(L, ao):
                q = np.array([np.interp(a, ak, R[:, k]) for k in range(3)])
                pins.append([int(i), *uf(q[None])[0].tolist()])
        json.dump(pins, open(f"{out}/{h}.json", "w"))
        print(h, len(pins), "pins")

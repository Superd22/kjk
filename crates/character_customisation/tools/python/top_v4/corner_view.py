"""How far back the eye opening's edge stays in sight from the side, ours against KOTOR's (item 6 of the top of the face).
`corner_view.py <scratch> <read.json> <skin mesh with {h}> <out.json> [heads...]`.

David's marks (2026-11-25): seen in profile, KOTOR's opening shows its outer tip, while on ours a fold of skin in front of the corner hides
it. Each opening's edge is a ring of points: KOTOR's is link 1's rim (`lm.json`), ours is the rim `eye_read.py` read on our build (its
`rim`, under "handles"). A point is in sight from a camera turned `deg` degrees from the front toward the eye's own side when the ray from it
toward the camera meets no skin triangle further than 0.3 mm along it (the skin the point lies on is nearer than that). Our skin is the mesh
given (the fit's frame, such as a slider build); KOTOR's is `k0`. All in the head frame of `common.frame` (mm, z forward, the eyes' line at
y = 0). The reading per view is the depth (z) of the furthest-back point in sight, ours minus KOTOR's, in mm: below 0, our edge goes out of
sight further forward than KOTOR's, as on Bastila."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
from common import *

S, READ, MESH, OUT = sys.argv[1:5]
R = json.load(open(READ))
LM = json.load(open(f"{S}/lm.json"))
heads = sys.argv[5:] or sorted(h for h in R if h in LM and os.path.exists(MESH.format(h=h)))
VIEWS = (90, 75, 60)
NEAR = 0.3


def in_sight(P, d, tri):
    """Whether each point's ray along d meets no triangle further than NEAR (Moller and Trumbore)."""
    A, E1, E2 = tri[:, 0], tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0]
    h = np.cross(d, E2)
    det = (E1 * h).sum(1)
    ok = np.abs(det) > 1e-12
    inv = np.where(ok, 1 / np.where(ok, det, 1), 0)
    s = P[:, None] - A[None]
    u = (s * h).sum(-1) * inv
    q = np.cross(s, E1[None])
    v = (q @ d) * inv
    t = (q * E2[None]).sum(-1) * inv
    return ~(ok & (u >= 0) & (v >= 0) & (u + v <= 1) & (t > NEAR)).any(1)


def back_most(rim, side, tri):
    out = {}
    for deg in VIEWS:
        a = np.radians(deg)
        d = np.array([side * np.sin(a), 0.0, np.cos(a)])
        vis = in_sight(rim, d, tri)
        out[str(deg)] = float(rim[vis, 2].min()) if vis.any() else None
    return out


res = {}
for h in heads:
    f = frame(h, f"{S}/k0")
    kv, kt = obj(f"{S}/k0/{h}_kotor.obj")
    ov, ot = obj(MESH.format(h=h))
    ktri, otri = kv[kt], f(ov)[ot]
    res[h] = {}
    for side in ("left", "right"):
        if side not in R[h].get("handles", {}) or f"rim_{side}" not in LM[h]: continue
        kr = np.array(LM[h][f"rim_{side}"]); orim = np.array(R[h]["handles"][side]["rim"])
        sgn = 1.0 if kr[:, 0].mean() > 0 else -1.0
        k, o = back_most(kr, sgn, ktri), back_most(orim, sgn, otri)
        res[h][side] = {"kotor": k, "ours": o, "diff": {v: (o[v] - k[v] if o[v] is not None and k[v] is not None else None) for v in k}}
    print(h, {s: {v: (round(x, 2) if x is not None else None) for v, x in r["diff"].items()} for s, r in res[h].items()}, flush=True)
json.dump(res, open(OUT, "w"), indent=0)

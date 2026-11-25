"""How much of each eyeball shows from the side, ours against KOTOR's (item 6 of the top of the face). `protrude.py <scratch> <builds dir>
<out.json> [heads...]` reads our builds (`<builds dir>/<head>_handles.obj` and `<head>_balls.json`, from `eye_ceiling`) and KOTOR's skin
(`k0`) and eyeballs (`lm.KE`), all in the head frame of `common.frame` (mm).

Points are spread evenly over each eyeball's surface. A point shows from a view when it faces the camera and the ray from it toward the
camera meets no triangle of the skin. The lid pieces are left out, as viewer 2's `eyes=shape` leaves them out. The reading is the area that
shows as the camera sees it (each point's share of the surface times how squarely it faces the camera), in mm², of the end of the
eyeball only, outward of KOTOR's outer corner tip (`lm.json`), seen from the eye's own side at 90 degrees from the front (the profile) and at 60 degrees. A camera at the side sees the
eyeball through the opening and past the skin round the outer corner, so a smaller area on ours means our skin hides more of it."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
from common import *
from lm import KE
from eye_target import our_balls

S, B, OUT = sys.argv[1:4]
# PROTRUDE_MESH=<path with {h}> reads that mesh (the fit's frame) for our skin in place of the build, such as a slider build; the
# eyeballs still come from the builds
MESH = os.environ.get("PROTRUDE_MESH", f"{B}/{{h}}_handles.obj")
heads = sys.argv[4:] or sorted(f[:-len("_handles.obj")] for f in os.listdir(B) if f.endswith("_handles.obj"))
VIEWS = (90, 60)
LM = json.load(open(f"{S}/lm.json"))
rng = np.random.default_rng(0)


def sample(V, T, n):
    """n points spread over the triangles by area, with each point's triangle."""
    a = 0.5 * np.linalg.norm(np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]]), axis=1)
    k = rng.choice(len(T), n, p=a / a.sum())
    u, v = rng.random(n), rng.random(n)
    flip = u + v > 1
    u[flip], v[flip] = 1 - u[flip], 1 - v[flip]
    P = V[T[k, 0]] + u[:, None] * (V[T[k, 1]] - V[T[k, 0]]) + v[:, None] * (V[T[k, 2]] - V[T[k, 0]])
    return P, a.sum() / n


def blocked(P, d, tri):
    """Whether each ray from P along d meets a triangle (Moller and Trumbore)."""
    A, E1, E2 = tri[:, 0], tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0]
    h = np.cross(d, E2)
    det = (E1 * h).sum(1)
    ok = np.abs(det) > 1e-12
    inv = np.where(ok, 1 / np.where(ok, det, 1), 0)
    out = np.zeros(len(P), bool)
    for i0 in range(0, len(P), 256):
        s = P[i0:i0 + 256, None] - A[None]
        u = (s * h).sum(-1) * inv
        q = np.cross(s, E1[None])
        v = (q @ d) * inv
        t = (q * E2[None]).sum(-1) * inv
        out[i0:i0 + 256] = (ok & (u >= 0) & (v >= 0) & (u + v <= 1) & (t > 1e-4)).any(1)
    return out


def view_dir(side, deg):
    """The direction toward a camera turned `deg` degrees from the front toward the eye's side (x of `side`), z being forward."""
    a = np.radians(deg)
    return np.array([side * np.sin(a), 0.0, np.cos(a)])


def shown(points, normals, area, skin, centre, side, corner):
    near = skin
    out = {}
    # only the end of the eyeball counts: the part outward of KOTOR's outer corner tip, toward the temple
    end = side * (points[:, 0] - corner[0]) > 0
    for deg in VIEWS:
        d = view_dir(side, deg)
        face = normals @ d > 0
        face &= end
        vis = face.copy()
        vis[face] = ~blocked(points[face], d, near)
        out[str(deg)] = float((normals[vis] @ d).sum() * area)
    return out


res = {}
for h in heads:
    if h not in KE: continue
    f = frame(h, f"{S}/k0")
    kv, kt = obj(f"{S}/k0/{h}_kotor.obj")
    kskin = kv[kt]
    ov, ot = obj(MESH.format(h=h))
    oskin = f(ov)[ot]
    res[h] = {}
    for e in KE[h]:
        bt = f(np.array(e["ball"]).reshape(-1, 3)).reshape(-1, 3, 3)
        V = bt.reshape(-1, 3); T = np.arange(len(V)).reshape(-1, 3)
        kc = V.mean(0)
        P, ar = sample(V, T, 3000)
        nk = P - kc; nk /= np.linalg.norm(nk, axis=1, keepdims=True)
        side = 1.0 if kc[0] > 0 else -1.0
        name = "left" if side > 0 else "right"
        ours = min(our_balls(h, f"{S}/k0", B), key=lambda b: np.linalg.norm(b[0] - kc))
        c, r = ours
        n = rng.normal(size=(3000, 3)); n /= np.linalg.norm(n, axis=1, keepdims=True)
        corner = np.array(LM[h][f"outer_corner_{name}"])
        res[h][name] = {"kotor": shown(P, nk, ar, kskin, kc, side, corner), "ours": shown(c + r * n, n, 4 * np.pi * r * r / 3000, oskin, c, side, corner)}
    print(h, {s: {k: round(v["ours"][k] - v["kotor"][k], 1) for k in v["ours"]} for s, v in res[h].items()}, flush=True)
json.dump(res, open(OUT, "w"), indent=0)

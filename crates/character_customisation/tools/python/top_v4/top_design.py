"""The top of the face's sliders, as the jaw's `jaw_design.py` makes them (link 9). `top_design.py <fits> <targets> [out.npz]`.

A head's movement is its target (`targets.py`) minus the build it started from, which has the new opening and every brow slider at rest.
The movements are already mirror-symmetric. Their mean over the heads is the shared shift: every KOTOR brow sits further forward than
ours, so it goes into the base and no slider carries it. Each slider is one point of the skin on the head's left moved along one axis by
1 mm per unit, named in HANDLES, and the rest of the skin moves the way it moves with that point across the heads, by least squares, with
the other handles held still. Everything is in the shared head frame of `Frame::head` (mm), with x across the face and y = 0 on the eyes'
line.

Link 2 found hair built into the skin over the brow and the forehead of five KOTOR heads (`lm.LEFT_OUT`). Their targets copy the hair, so
the sliders are learned without them, and their values are solved on the rest of their skin."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
import numpy as np
from common import obj
from jaw_design_frame import HIDDEN, TRIS, LOCAL, N, EXT, EXT1

FITS, TARGETS = sys.argv[1:3]
OUT = sys.argv[3] if len(sys.argv) > 3 else None
# (name, x, y, axis): the handle is the front-most free vertex within 4 mm of (x, y) on the mean target, seen from the front
HANDLES = [
    ("Forehead slope", 0, 54, 2),
    ("Forehead roundness", 0, 35, 2),
    ("Forehead width", 45, 41, 0),
    ("Brow depth", 30, 13, 2),
    ("Brow ridge", 30, 27, 2),
    ("Brow height", 30, 13, 1),
    ("Brow tilt", 48, 13, 1),
    ("Brow ridge sharpness", 30, 8, 2),
    ("Glabella depth", 0, 12, 2),
    ("Glabella width", 14, 14, 0),
    ("Temple width", 58, 30, 0),
    ("Temple hollow", 54, 5, 0),
    ("Upper lid fullness", 30, 5, 2),
    ("Under-eye fullness", 30, -9, 2),
]
# EXTRA_HANDLES="<name>:<x>:<y>:<axis>;..." adds sliders to try before they join the list
HANDLES += [(n, float(x), float(y), int(a)) for n, x, y, a in (e.split(":") for e in os.environ.get("EXTRA_HANDLES", "").split(";") if e)]
HAIR = {"mod_hp_pfha01", "mod_kenobi", "pfha06", "pmha06", "mod_kyle_katarn"}

heads = sorted(f[:-len("_target.obj")] for f in os.listdir(TARGETS) if f.endswith("_target.obj"))
H = len(heads)
flags = json.load(open(f"{FITS}/flags.json"))
label, weight = EXT1(flags["label"]), EXT1(flags["zone"])
start = np.array([EXT(LOCAL(obj(f"{FITS}/{h}_start.obj")[0])) for h in heads])
target = np.array([LOCAL(obj(f"{TARGETS}/{h}_target.obj")[0]) for h in heads])
T = target - start
learn = np.array([h not in HAIR for h in heads])
base = T[learn].mean(0)
D = T - base
ref = target[learn].mean(0)
x, y = ref[:, 0], ref[:, 1]
free = (weight >= 0.9) & ~HIDDEN
moved = np.abs(T).max((0, 2)) > 1e-3
# the skin a head's values are solved on: every moved vertex, except the brow and the forehead of a head with hair there
hair_zone = np.isin(label, [1, 2])
skin = lambda h: ~hair_zone if heads[h] in HAIR else np.ones(len(label), bool)

cand = []
for name, hx, hy, a in HANDLES:
    near = np.flatnonzero(free & (np.hypot(x - hx, y - hy) < 4) & (x >= -0.5))
    i = int(near[np.argmax(ref[near, 2])])
    cand.append((i, a))
    print(f"{name:22s} vertex {i:4d} at x {x[i]:5.1f} y {y[i]:5.1f} z {ref[i, 2]:5.1f}, axis {'xyz'[a]}, spread over the heads {D[learn, i, a].std():.2f} mm")
K = len(cand)
L = np.array([D[:, i, a] for i, a in cand]).T


# FIELD_SMOOTH=<rounds> smooths each slider's movement over the visible skin by Taubin's method: on the split mesh the least squares
# leave the new vertices noisy, and the builds turned small triangles there that no target turns
if os.environ.get("FIELD_SMOOTH"):
    from scipy.sparse import coo_matrix, diags
    _e = np.r_[TRIS[:, [0, 1]], TRIS[:, [1, 2]], TRIS[:, [2, 0]]]; _e = np.r_[_e, _e[:, ::-1]]
    _A = coo_matrix((np.ones(len(_e)), (_e[:, 0], _e[:, 1])), shape=(N, N)).tocsr(); _A.data[:] = 1
    _W = diags(1 / np.maximum(_A.sum(1).A1, 1)) @ _A


def movements(rows):
    coef, *_ = np.linalg.lstsq(L[rows], D[rows].reshape(rows.sum(), -1), rcond=None)
    M = coef.reshape(K, N, 3)
    if os.environ.get("FIELD_SMOOTH"):
        for k in range(K):
            m = M[k]
            for _ in range(int(os.environ["FIELD_SMOOTH"])):
                m = m + 0.5 * (_W @ m - m); m = m - 0.53 * (_W @ m - m)
                m[HIDDEN] = M[k, HIDDEN]
            M[k] = m
    return M


M = movements(learn)
evalv = moved & free


def solve(h, Mx):
    m = evalv & skin(h)
    A = Mx[:, m].reshape(K, -1).T
    v, *_ = np.linalg.lstsq(A, D[h, m].ravel(), rcond=None)
    return v, m


zones = {}
top = np.isin(label, [1, 2, 3])
zones["glabella"] = evalv & top & (np.abs(x) < 12) & (y < 30)
zones["temples"] = evalv & top & (np.abs(x) > 48)
rest = ~(zones["glabella"] | zones["temples"])
zones["brows"] = evalv & (label == 2) & rest
zones["forehead"] = evalv & (label == 1) & rest
zones["around the eyes"] = evalv & (label == 3) & rest
zones["top of the nose"] = evalv & (label == 4)
zones["whole feature"] = evalv & np.isin(label, [1, 2, 3, 4])
left_in, left_out = {z: [] for z in zones}, {z: [] for z in zones}
for h in range(H):
    rows = learn & (np.arange(H) != h)
    for Mx, store in ((M, left_in), (movements(rows), left_out)):
        v, m = solve(h, Mx)
        R = np.linalg.norm(D[h] - np.tensordot(v, Mx, 1), axis=1)
        for z, zm in zones.items():
            zz = zm & m
            if zz.sum() >= 5: store[z].append(R[zz].mean())
print("| Zone | Today's base, no slider | Sliders | Sliders, head left out of the learning |")
print("|---|---|---|---|")
for z, zm in zones.items():
    nos = np.nanmedian([np.linalg.norm(T[h, zm & skin(h)], axis=1).mean() for h in range(H)])
    print(f"| {z} | {nos:.2f} | {np.median(left_in[z]):.2f} | {np.median(left_out[z]):.2f} |")

if OUT:
    # each head's values, with the smallest pull toward 0 that leaves no visible triangle turned over against its start that its own
    # target does not turn. Slivers, under 0.05 mm² on the start, do not count: the new opening pinches them at the eye corners, and
    # turning one cannot be seen (`turned.py`).
    vis = ~HIDDEN[TRIS].any(1)

    def flipped(v, r):
        n0 = np.cross(r[TRIS[:, 1]] - r[TRIS[:, 0]], r[TRIS[:, 2]] - r[TRIS[:, 0]])
        n1 = np.cross(v[TRIS[:, 1]] - v[TRIS[:, 0]], v[TRIS[:, 2]] - v[TRIS[:, 0]])
        return ((n0 * n1).sum(1) <= 0) & vis & (np.linalg.norm(n0, axis=1) / 2 >= 0.05)

    # with TURN_GUARD=1, the jaw's guard: first the vertices of each turned triangle are weighted toward the target, 200 more a round,
    # and only then are the values pulled toward 0. It is off by default: on the split mesh the triangles it reacts to are under a
    # millimetre across on the lid's edge and cannot be seen even 8 mm across, while the pull cost those heads 0.05 to 0.12 mm (David,
    # 2026-11-25). The turned triangles are still counted.
    Aall = M.reshape(K, -1).T
    values, pulls = [], []
    for h in range(H):
        m = evalv & skin(h)
        A, E = M[:, m].reshape(K, -1).T, D[h, m].ravel()
        done = False
        for pull in (0, 0.3, 1, 3, 10, 30, 50) if os.environ.get("TURN_GUARD") else (0,):
            wts = {}
            for attempt in range(8 if os.environ.get("TURN_GUARD") else 1):
                rows, tgt = [A], [E]
                for i, w in wts.items():
                    rows.append(np.sqrt(w) * Aall[3 * i:3 * i + 3]); tgt.append(np.sqrt(w) * D[h, i])
                Aw, Ew = np.vstack(rows), np.concatenate(tgt)
                v = np.linalg.solve(Aw.T @ Aw + (pull + 1e-9) * np.eye(K), Aw.T @ Ew)
                built = start[h] + base + np.tensordot(v, M, 1)
                bad = np.flatnonzero(flipped(built, start[h]) & ~flipped(target[h], start[h]))
                if len(bad) == 0: done = True; break
                for t in bad:
                    for i in TRIS[t]: wts[i] = wts.get(i, 0) + 200
            if done: break
        values.append(v); pulls.append(pull)
    values = np.array(values)
    print("heads that needed a pull:", {heads[h]: p for h, p in enumerate(pulls) if p})
    left = {heads[h]: int((flipped(start[h] + base + np.tensordot(values[h], M, 1), start[h]) & ~flipped(target[h], start[h])).sum()) for h in range(H)}
    print("turned triangles left:", {h: n for h, n in left.items() if n} or "none")
    print("slider values over the heads (5th and 95th percentiles):")
    for k, (name, *_r) in enumerate(HANDLES):
        print(f"  {name:22s} {np.percentile(values[:, k], 5):6.2f} {np.percentile(values[:, k], 95):6.2f}")
    np.savez(OUT, M=M, base=base, values=values, handles=np.array(cand), names=np.array([n for n, *_r in HANDLES]), heads=np.array(heads),
             start=start, target=target, evalv=evalv)

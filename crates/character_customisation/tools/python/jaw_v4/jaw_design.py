"""Handle sliders for the jaw from the free fits, as the nose's `nose_rebuild/design.py` makes them (link 9).

Each head's target movement is its free fit (`jaw_ceiling`, at one bend penalty) minus viewer 2's build of the head with the jaw's sliders
at rest (`v2build.mjs` with REST=jaw). The movements are made mirror-symmetric. Each slider is one point of the jaw moved along one axis
by 1 mm per unit (a handle), and the rest of the skin moves the way it moves with that point across the heads, by least squares, with the
other handles held still. Handles are picked greedily by how much of the movements they explain, or by name from a JSON list of
[name, vertex, axis]. Everything is in the shared head frame of `Frame::head` (mm), with x across the face.

Usage: jaw_design.py <scratch> <fits dir> <lambda> <handles> [out.npz]; CURATED=<json> picks the handles by name."""
import json, os, sys
import numpy as np
from common import obj

S, FITS, STAGE, K = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
OUT = sys.argv[5] if len(sys.argv) > 5 else None
from jaw_design_frame import GROUP, FIRST, HIDDEN, TRIS, N, N0, PARENTS, EXT, LOCAL, WORLD
merged = lambda flat: EXT(LOCAL(np.fromfile(flat, "<f4").reshape(-1, 3).astype(float)[FIRST]))
heads = sorted(f[:-len(f"_split{1 if PARENTS is not None else 0}_l{STAGE}.obj")] for f in os.listdir(FITS) if f.endswith(f"_split{1 if PARENTS is not None else 0}_l{STAGE}.obj"))
H = len(heads)
rest = np.array([merged(f"{S}/ceil/rest/{h}.bin") for h in heads])
live = np.array([merged(f"{S}/ceil/live/{h}.bin") for h in heads])
start = np.array([EXT(LOCAL(obj(f"{FITS}/{h}_start.obj")[0])) for h in heads])
LEVEL = 1 if PARENTS is not None else 0
fit = np.array([LOCAL(obj(f"{FITS}/{h}_split{LEVEL}_l{STAGE}.obj")[0]) for h in heads])
# HYBRID=<unsplit fits dir> "x,y,z" (the box of `jaw_ceiling`'s CEILING_SPLIT_BOX): the split fit is stiffer than the unsplit one, which a
# partial split carries into the vertices outside its box, so there the old vertices take the unsplit fit, blended in over 8 mm
if os.environ.get("HYBRID"):
    _dir, _box = os.environ["HYBRID"].split(":"); _b = [float(a) for a in _box.split(",")]
    _g = np.array([LOCAL(obj(f"{_dir}/{h}_split0_l{STAGE}.obj")[0]) for h in heads])
    _r = np.array([LOCAL(obj(f"{FITS}/{h}_start.obj")[0]) for h in heads]).mean(0)
    # how far inside the box each vertex lies (mm)
    _m = np.minimum(np.minimum(_b[0] - np.abs(_r[:, 0]), _b[1] - _r[:, 1]), _r[:, 2] - _b[2])
    _w = np.clip(_m / 8, 0, 1)[None, :, None]
    fit[:, :N0] = _w * fit[:, :N0] + (1 - _w) * _g
# the fit started from the live build and only moved the jaw, so the target over the rest build is the fit itself, and outside the fit's
# zone it is live, where today's jaw sliders reach further
T = (fit - start) + (live - rest)
# SEAM_SMOOTH=<rounds> smooths each target along the seam between the jaw and the neck (the band within 10 mm of the shared row of
# `pins.py`, fading out by 16 mm) with Taubin's method, so the crease does not zigzag across our triangles, which are 9 mm wide there
if os.environ.get("SEAM_SMOOTH"):
    from scipy.spatial import cKDTree
    from scipy.sparse import coo_matrix, diags
    _e = np.r_[TRIS[:, [0, 1]], TRIS[:, [1, 2]], TRIS[:, [2, 0]]]; _e = np.r_[_e, _e[:, ::-1]]
    _A = coo_matrix((np.ones(len(_e)), (_e[:, 0], _e[:, 1])), shape=(N, N)).tocsr(); _A.data[:] = 1
    _W = diags(1 / np.maximum(_A.sum(1).A1, 1)) @ _A
    _row = json.load(open(f"{S}/pins/row.json"))
    _d, _ = cKDTree(rest.mean(0)[_row["left"] + _row["right"]]).query(rest.mean(0))
    _w = np.clip(1 - (_d - 10) / 6, 0, 1)[:, None]
    # a split halves the edges, so the same reach takes twice the rounds
    _rounds = int(os.environ["SEAM_SMOOTH"]) * (2 if PARENTS is not None else 1)
    for _h in range(H):
        _p = rest[_h] + T[_h]
        for _ in range(_rounds):
            _s = _p + 0.5 * (_W @ _p - _p); _s = _s - 0.53 * (_W @ _s - _s)
            _p = _w * _s + (1 - _w) * _p
        T[_h] = _p - rest[_h]
moved = np.abs(fit - start).max((0, 2)) > 1e-3
ref = rest.mean(0)
x, y = ref[:, 0], ref[:, 1]
free = moved | (np.abs(live - rest).max((0, 2)) > 1e-3)


def smoothstep(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


# the jaw's skin: at the front of the face it stops 55 mm below the eyes, fading over 10 mm, so the nose's base, the upper lip and the cheeks
# beside them stay with their own features; from 10 to 30 mm behind the eyes it reaches up to 35 mm below them, for the back of the jaw,
_back = smoothstep((-10 - ref[:, 2]) / 20)
W = smoothstep(((-55 + 20 * _back) - y) / 10)
# and the skin behind the ears is the neck's and the back of the head's: the sliders fade out from 85 to 95 mm behind the eyes, where
# pmhc04's least squares turned a triangle below its high ear
W *= smoothstep((ref[:, 2] + 95) / 10)
evalv = moved & ~HIDDEN & (W > 0.9)


def closest(p, a, b, c):
    """The nearest point of a triangle to p and its weights."""
    ab, ac, ap = b - a, c - a, p - a
    m = np.array([[ab @ ab, ab @ ac], [ab @ ac, ac @ ac]])
    u, v = np.linalg.solve(m, [ab @ ap, ac @ ap])
    if u >= 0 and v >= 0 and u + v <= 1: return np.array([1 - u - v, u, v])
    best = None
    for i, j in ((0, 1), (1, 2), (2, 0)):
        P = (a, b, c); e = P[j] - P[i]; t = np.clip((p - P[i]) @ e / (e @ e), 0, 1); q = P[i] + t * e
        w = np.zeros(3); w[i] = 1 - t; w[j] = t
        if best is None or ((q - p) ** 2).sum() < best[0]: best = (((q - p) ** 2).sum(), w)
    return best[1]


skin = TRIS[~HIDDEN[TRIS].any(1)]
cent = ref[skin].mean(1)
mirror = {}
for i in np.where(free & ~HIDDEN)[0]:
    q = ref[i] * [-1, 1, 1]
    best = None
    for t in np.argsort(((cent - q) ** 2).sum(1))[:24]:
        w = closest(q, *ref[skin[t]])
        d = ((w @ ref[skin[t]] - q) ** 2).sum()
        if best is None or d < best[0]: best = (d, skin[t], w)
    mirror[i] = best[1:]
FLIP = np.array([-1.0, 1.0, 1.0])


def symmetric(Dm):
    out = Dm.copy()
    for i, (t, w) in mirror.items():
        out[..., i, :] = 0.5 * (Dm[..., i, :] + (Dm[..., t, :] * w[:, None]).sum(-2) * FLIP)
    return out


Ts = symmetric(T) * W[None, :, None]
Ts[:, ~free] = 0
# BLEND_G18=<design.npz of the unsplit design>:<x>,<y>,<z>: outside the box of `jaw_ceiling`'s CEILING_SPLIT_BOX the old vertices keep the unsplit
# design's own targets (its seam smoothing and symmetry included), so that the seam and the rest of the jaw are exactly today's, and inside
# the box they take this design's targets from the split fit, blended over 8 mm
if os.environ.get("BLEND_G18"):
    _f, _box = os.environ["BLEND_G18"].split(":"); _b = [float(a) for a in _box.split(",")]
    _z = np.load(_f); assert list(_z["heads"]) == heads, "the two designs need the same heads"
    _m = np.minimum(np.minimum(_b[0] - np.abs(ref[:N0, 0]), _b[1] - ref[:N0, 1]), ref[:N0, 2] - _b[2])
    _bw = np.clip(_m / 8, 0, 1)[None, :, None]
    Ts[:, :N0] = _bw * Ts[:, :N0] + (1 - _bw) * _z["Ts"]
E = Ts[:, evalv].reshape(H, -1)
total = (E ** 2).sum()
print(f"{H} heads, {evalv.sum()} jaw vertices scored, {free.sum()} free; mean missing move {np.linalg.norm(Ts[:, evalv], axis=2).mean():.2f} mm")
NAMED = json.load(open(os.environ["CURATED"])) if os.environ.get("CURATED") else None
if NAMED: cand = [(i, a) for _, i, a in NAMED]
else: cand = [(i, a) for i in np.where(evalv & (x >= -0.5))[0] if i < N0 for a in ((1, 2) if abs(x[i]) < 1.0 else (0, 1, 2))]
C = np.array([Ts[:, i, a] for i, a in cand]).T
chosen, Q, R = [], np.zeros((H, 0)), E.copy()
for k in range(min(K, len(cand))):
    Cr = C - Q @ (Q.T @ C); norms = np.linalg.norm(Cr, axis=0); ok = norms > 1e-6 * norms.max()
    score = (((Cr / np.where(ok, norms, 1)).T @ R) ** 2).sum(1); score[~ok] = 0
    if NAMED: score[chosen] = -1; j = len(chosen)
    else: j = int(np.argmax(score))
    chosen.append(j); qn = Cr[:, j] / norms[j]; Q = np.hstack([Q, qn[:, None]]); R = R - np.outer(qn, qn @ R)
    i, a = cand[j]
    print(f"handle {k + 1:2d}: {NAMED[j][0] if NAMED else '':22s} vertex {i:4d} at x {x[i]:6.1f} y {y[i]:6.1f} z {ref[i, 2]:6.1f}, axis {'xyz'[a]}, explains {100 * (1 - (R ** 2).sum() / total):5.1f}%")
L = C[:, chosen]; K = len(chosen)
s = np.linalg.svd(E, compute_uv=False)
print("PCA bound at the same count:", f"{100 * (s[:K] ** 2).sum() / total:5.1f}%")


def movements(Lm, Dm):
    coef, *_ = np.linalg.lstsq(Lm, Dm.reshape(len(Lm), -1), rcond=None)
    return coef.reshape(Lm.shape[1], N, 3)


M = movements(L, Ts)
# M_SMOOTH=<rounds> smooths each slider's movement along the seam too, within 10 mm of the shared row of `pins.py` (fading out by 16 mm), so
# that the fine vertices cannot learn from 57 heads a crease that wavers where each head's seam lies a little differently
if os.environ.get("M_SMOOTH"):
    for _k in range(K):
        _p = M[_k].copy()
        for _ in range(int(os.environ["M_SMOOTH"])):
            _s = _p + 0.5 * (_W @ _p - _p); _s = _s - 0.53 * (_W @ _s - _s)
            _p = _w * _s + (1 - _w) * _p
        M[_k] = _p
err_in, err_out = [], []
for h in range(H):
    Mo = movements(L[np.arange(H) != h], Ts[np.arange(H) != h])
    for Mx, errs in ((M, err_in), (Mo, err_out)):
        A = Mx[:, evalv].reshape(K, -1).T
        v, *_ = np.linalg.lstsq(A, E[h], rcond=None)
        errs.append(np.linalg.norm((E[h] - A @ v).reshape(-1, 3), axis=1).mean())
miss = np.linalg.norm(Ts[:, evalv], axis=2).mean(1)
print(f"mean missing move per head {np.median(miss):.2f} mm; left after the sliders {np.median(err_in):.2f} mm, held out {np.median(err_out):.2f} mm (medians)")
if OUT:
    # each head's values by least squares on its jaw, with the smallest pull toward 0 that leaves no visible skin triangle turned over
    # against the rest build (a guard: the least squares turns up to 5 triangles under the chin on pmha02). A triangle the head's own
    # target already turns does not count: Terena Adare's target turns 4 beside her ear, and counting them pulled her whole jaw back.
    A = M[:, evalv].reshape(K, -1).T
    vis = ~HIDDEN[TRIS].any(1)

    def flipped(v, r):
        n0 = np.cross(r[TRIS[:, 1]] - r[TRIS[:, 0]], r[TRIS[:, 2]] - r[TRIS[:, 0]])
        n1 = np.cross(v[TRIS[:, 1]] - v[TRIS[:, 0]], v[TRIS[:, 2]] - v[TRIS[:, 0]])
        return ((n0 * n1).sum(1) <= 0) & vis

    turned = lambda v, r, h: int((flipped(v, r) & ~flipped(r + Ts[h], r)).sum())

    # WEIGHT_FIX=1: before pulling toward 0, a head whose values turn a triangle gets the vertices of that triangle weighted 20 times more in
    # its least squares, so the sliders match the fit exactly there; the pull is the fallback
    Aall = M.reshape(K, -1).T
    flip_list = lambda v, r, h: np.where(flipped(v, r) & ~flipped(r + Ts[h], r))[0]

    values, pulls = [], []
    for h in range(H):
        v = None
        if os.environ.get("WEIGHT_FIX"):
            done = False
            for pull in (0, 0.3, 1, 3, 10):
                wts = {}
                for attempt in range(8):
                    rows, tgt = [A], [E[h]]
                    for i, w in wts.items():
                        rows.append(np.sqrt(w) * Aall[3 * i:3 * i + 3]); tgt.append(np.sqrt(w) * Ts[h][i])
                    Aw, Ew = np.vstack(rows), np.concatenate(tgt)
                    v = np.linalg.solve(Aw.T @ Aw + (pull + 1e-9) * np.eye(K), Aw.T @ Ew)
                    bad = flip_list(rest[h] + np.tensordot(v, M, 1), rest[h], h)
                    if len(bad) == 0: done = True; break
                    for t in bad:
                        for i in TRIS[t]: wts[i] = wts.get(i, 0) + 200
                if done: break
            if done: values.append(v); pulls.append(pull); continue
        for pull in (0, 0.3, 1, 2, 3, 5, 10, 20, 50):
            v = np.linalg.solve(A.T @ A + pull * np.eye(K), A.T @ E[h])
            if turned(rest[h] + np.tensordot(v, M, 1), rest[h], h) == 0: break
        values.append(v); pulls.append(pull)
    values = np.array(values)
    print("heads that needed a pull:", {heads[h]: p for h, p in enumerate(pulls) if p})
    np.savez(OUT, M=M, values=values, handles=np.array([cand[j] for j in chosen]), evalv=evalv, free=free, ref=ref, rest=rest, live=live,
             fit=fit, Ts=Ts, heads=np.array(heads), err_out=np.array(err_out))

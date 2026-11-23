"""Handle sliders for the nose from the 57 free fits.

Each slider is one point of the nose moved one way (a handle). The rest of the skin moves the way it moves with that point across the
KOTOR heads, with the other handles held still. Handles are picked greedily by how much of the fits' shape they explain.

Usage: design.py <rebuild dir> <stage lambda> <handles> [out.npz]
"""
import json, os
import sys
import numpy as np

S, STAGE, K = sys.argv[1], float(sys.argv[2]), int(sys.argv[3])
OUT = sys.argv[4] if len(sys.argv) > 4 else None
meta = json.load(open(f"{S}/targets/meta.json"))
tris = np.array(json.load(open(f"{S}/targets/triangles.json")))
n, heads, lams = meta["merged"], meta["heads"], meta["lambdas"]
assert not meta["frames_differ"]
X = np.array([np.fromfile(f"{S}/targets/{h}.f32", dtype="<f4").reshape(-1, n, 3).astype(float) for h in heads])
H = len(heads)
live, root = X[:, 0], X[:, 1]
fit = X[:, 2 + lams.index(STAGE)]
if os.environ.get("CLEAN"):
    fit = np.array([np.fromfile(f"{S}/targets/{h}.clean.f32", dtype="<f4").reshape(n, 3).astype(float) for h in heads])
ref = root.mean(0)
if os.environ.get("ROOT_FROM_LIVE"):
    # live's root already matches KOTOR's (a median of 0.42 mm on the cuts through it), closer than the free fit's, so the target is
    # live's shape at the root, blending into the fit between 2 and 8 mm below the eye line
    _w = np.clip((ref[:, 1] + 8) / 6, 0, 1)
    _w = (_w * _w * (3 - 2 * _w))[None, :, None]
    fit = _w * live + (1 - _w) * fit
T = fit - root
zone = np.array(meta["zone"])
hidden = np.array(meta["hidden"])
held = np.array(meta["held"])


def smoothstep(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


# the root sliders own the top of the nose: the new sliders fade in from 3 mm to 9 mm below the eye line
# the nose itself, tapered over 4 mm: within 10 mm of the middle down to 20 mm below the eye line, widening to 22 mm by 26 mm below
# it, and up to 6 mm above the eye line. Beyond it the fits are not pulled onto KOTOR's skin, so their movement there is not KOTOR's.
_limit = float(os.environ.get("EYE_LIMIT", "10")) + (22 - float(os.environ.get("EYE_LIMIT", "10"))) * smoothstep((-20 - ref[:, 1]) / 6)
if os.environ.get("BRIDGE_WIDE"):
    # 7 mm from the middle beside the eyes' inner corners, widening to 16 mm along the bridge below them and to 22 mm at the wings
    _near = float(os.environ.get("EYE_NEAR", "7"))
    _limit = _near + (16 - _near) * smoothstep((-4 - ref[:, 1]) / 8) + 6 * smoothstep((-20 - ref[:, 1]) / 6)
_fade = float(os.environ.get("EYE_FADE", "4"))
nose_mask = smoothstep((_limit + _fade - np.abs(ref[:, 0])) / _fade) * smoothstep((float(os.environ.get("TOP", "10")) - ref[:, 1]) / float(os.environ.get("TOP_FADE", "4")))
W = zone * nose_mask * (~held) if os.environ.get("FULL_ZONE") else zone * smoothstep((-ref[:, 1] - 3.0) / 6.0) * (~held)
nb = [set() for _ in range(n)]
for a, b, c in tris:
    nb[a] |= {b, c}
    nb[b] |= {a, c}
    nb[c] |= {a, b}
_nr = np.zeros_like(ref)
_fn = np.cross(ref[tris[:, 1]] - ref[tris[:, 0]], ref[tris[:, 2]] - ref[tris[:, 0]])
for _c in range(3):
    np.add.at(_nr, tris[:, _c], _fn)
_nr /= np.linalg.norm(_nr, axis=1, keepdims=True) + 1e-12
# rim skin that faces down into the nostril; the rest of the rim, such as the outer end of each wing, is scored like any skin
rim = np.array([not hidden[i] and any(hidden[j] for j in nb[i]) and (_nr[i, 1] < -0.3 or not os.environ.get("RIM_DOWN")) for i in range(n)])
x, y = ref[:, 0], ref[:, 1]
on_nose = (y <= -9) & (np.abs(x) <= np.where(y > -20, 16 if os.environ.get("BRIDGE_WIDE") else 10, 22)) & (zone >= 0.9)
evalv = on_nose & ~hidden & ~rim


def closest(p, a, b, c):
    ab, ac, ap = b - a, c - a, p - a
    d1, d2 = ab @ ap, ac @ ap
    if d1 <= 0 and d2 <= 0:
        return a, (1, 0, 0)
    bp = p - b
    d3, d4 = ab @ bp, ac @ bp
    if d3 >= 0 and d4 <= d3:
        return b, (0, 1, 0)
    vc = d1 * d4 - d3 * d2
    if vc <= 0 and d1 >= 0 and d3 <= 0:
        v = d1 / (d1 - d3)
        return a + v * ab, (1 - v, v, 0)
    cp = p - c
    d5, d6 = ab @ cp, ac @ cp
    if d6 >= 0 and d5 <= d6:
        return c, (0, 0, 1)
    vb = d5 * d2 - d1 * d6
    if vb <= 0 and d2 >= 0 and d6 <= 0:
        w = d2 / (d2 - d6)
        return a + w * ac, (1 - w, 0, w)
    va = d3 * d6 - d5 * d4
    if va <= 0 and d4 - d3 >= 0 and d5 - d6 >= 0:
        w = (d4 - d3) / ((d4 - d3) + (d5 - d6))
        return b + w * (c - b), (0, 1 - w, w)
    den = 1 / (va + vb + vc)
    v, w = vb * den, vc * den
    return a + v * ab + w * ac, (1 - v - w, v, w)


# mirror each moved vertex onto the other side of the reference surface, so the movements can be made mirror-symmetric as fields
skin_tris = tris[~hidden[tris].any(1)]
cent = ref[skin_tris].mean(1)
moved = np.where(W > 0)[0]
mirror = {}
for i in moved:
    q = ref[i] * [-1, 1, 1]
    near = np.argsort(((cent - q) ** 2).sum(1))[:24]
    best = None
    for t in near:
        a, b, c = ref[skin_tris[t]]
        p, w = closest(q, a, b, c)
        d = ((p - q) ** 2).sum()
        if best is None or d < best[0]:
            best = (d, skin_tris[t], np.array(w))
    mirror[i] = best[1:] if not hidden[i] else None
flip = np.array([-1.0, 1.0, 1.0])


def symmetric(D):
    """D: (..., n, 3) movements; each moved vertex averaged with the mirror image of the movement at its mirror point."""
    out = D.copy()
    for i in moved:
        if mirror[i] is None:
            continue
        t, w = mirror[i]
        m = (D[..., t, :] * w[:, None]).sum(-2) * flip
        out[..., i, :] = 0.5 * (D[..., i, :] + m)
    return out


Ts = symmetric(T) * W[None, :, None]
E = Ts[:, evalv, :].reshape(H, -1)
total = (E ** 2).sum()
print(f"{H} heads, {evalv.sum()} nose vertices scored, {len(moved)} moved; mean missing move {np.linalg.norm(Ts[:, evalv], axis=2).mean():.2f} mm")

# candidates: a skin vertex of the nose on the +x side or the midline; the midline moves only up and down and in and out
import os
NAMED = json.load(open(os.environ["CURATED"])) if os.environ.get("CURATED") else None
cand = []
if NAMED:
    cand = [(i, a) for _, i, a in NAMED]
else:
    for i in np.where(evalv & (x >= -0.5))[0]:
        for a in ((1, 2) if abs(x[i]) < 1.0 else (0, 1, 2)):
            cand.append((i, a))
C = np.array([Ts[:, i, a] for i, a in cand]).T  # H x candidates
chosen, Q = [], np.zeros((H, 0))
R = E.copy()
for k in range(K):
    Cr = C - Q @ (Q.T @ C)
    norms = np.linalg.norm(Cr, axis=0)
    ok = norms > 1e-6 * norms.max()
    score = (((Cr / np.where(ok, norms, 1)).T @ R) ** 2).sum(1)
    score[~ok] = 0
    j = int(np.argmax(score))
    chosen.append(j)
    qn = Cr[:, j] / norms[j]
    Q = np.hstack([Q, qn[:, None]])
    R = R - np.outer(qn, qn @ R)
    i, a = cand[j]
    name = NAMED[j][0] if NAMED else ""
    print(f"handle {k + 1:2d}: {name:20s} vertex {i:4d} at x {x[i]:6.1f} y {y[i]:6.1f} z {ref[i, 2]:6.1f}, axis {'xyz'[a]}, explains {100 * (1 - (R ** 2).sum() / total):5.1f}%")

L = C[:, chosen]  # H x K, each head's handle movements
s = np.linalg.svd(E - 0, compute_uv=False)
print("PCA bound at the same count:", f"{100 * (s[:K] ** 2).sum() / total:5.1f}%")


def movements(Lm, D):
    """Each handle's movement field: the least-squares fit of the heads' movements D (H x n x 3) on their handle values Lm (H x K)."""
    coef, *_ = np.linalg.lstsq(Lm, D.reshape(len(Lm), -1), rcond=None)
    return coef.reshape(Lm.shape[1], n, 3)


# held out: each head rebuilt from sliders made without it, its values solved by least squares on its own nose
err_in, err_out = [], []
M = movements(L, Ts)
for h in range(H):
    keep = np.arange(H) != h
    Mo = movements(L[keep], Ts[keep])
    for Mx, errs in ((M, err_in), (Mo, err_out)):
        A = Mx[:, evalv, :].reshape(K, -1).T
        v, *_ = np.linalg.lstsq(A, E[h], rcond=None)
        r = (E[h] - A @ v).reshape(-1, 3)
        errs.append(np.linalg.norm(r, axis=1).mean())
miss = np.linalg.norm(Ts[:, evalv], axis=2).mean(1)
print(f"mean missing move per head {np.median(miss):.2f} mm; left after the sliders {np.median(err_in):.2f} mm, held out {np.median(err_out):.2f} mm (medians)")
if OUT:
    # each head's values are solved on the scored nose and, when ROOT_WEIGHT is set, on the root as well (within 7 mm of the middle,
    # from 9 mm below the eye line up), weighed by ROOT_WEIGHT
    rw = float(os.environ.get("ROOT_WEIGHT", "0"))
    rootv = (ref[:, 1] > -9) & (np.abs(ref[:, 0]) < 7) & (zone >= 0.9) & ~hidden & (W > 0.5)
    sel = np.concatenate([np.where(evalv)[0], np.where(rootv)[0]]) if rw > 0 else np.where(evalv)[0]
    wts = np.concatenate([np.ones(evalv.sum()), np.full(rootv.sum(), rw)]) if rw > 0 else np.ones(evalv.sum())
    wr = np.repeat(np.sqrt(wts), 3)
    A = M[:, sel, :].reshape(K, -1).T * wr[:, None]
    values = np.array([np.linalg.lstsq(A, Ts[h, sel].reshape(-1) * wr, rcond=None)[0] for h in range(H)])
    np.savez(OUT, M=M, values=values, handles=np.array([cand[j] for j in chosen]), W=W, evalv=evalv, ref=ref, root=root, live=live, fit=fit, Ts=Ts)

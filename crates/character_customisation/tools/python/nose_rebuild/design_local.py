"""Local handle sliders for the nose, from the 57 free fits.

Each slider is one point of the nose moved one way, as in design.py, but its field is local: it is zero beyond RADIUS + FADE mm of the
point (and of its mirror point), and fades smoothly over the last FADE mm. A head's value is the movement of the handle's point on that
head's target, in mm, so the values are KOTOR's own spread and no pair can cancel to reach a head. At each vertex the fields are fitted
by ridge regression of the heads' movements on the values of the handles whose support covers it, with a penalty that grows towards the
edge of each support.

The root's target is ROOT_SRC: "live" (live's root, as design.py's ROOT_FROM_LIVE), "fit" (the free fit), or "blend" (the free fit,
blended back to the base above BLEND_TOP mm over the eye line, over BLEND_FADE mm).

Usage: design_local.py <rebuild dir> <out.npz>   (env: CURATED, RADIUS, FADE, RIDGE, ROOT_SRC, BLEND_TOP, BLEND_FADE, and design.py's)
"""
import json, os, sys
import numpy as np

S, OUT_ = sys.argv[1], sys.argv[2]
HERE = os.path.dirname(os.path.abspath(__file__))
sys.argv = [sys.argv[0], S, "1.0", "0"]
src = open(f"{HERE}/design.py").read().split("Ts = symmetric(T)")[0]
os.environ.pop("ROOT_FROM_LIVE", None)
exec(src)

RAD = {"root": 5.0, "bridge": 7.0, "tip": 5.0, "wings": 5.0, "base": 4.0}
RAD = {k: float(os.environ.get("RADIUS_" + k.upper(), v)) * float(os.environ.get("RADIUS", "1")) for k, v in RAD.items()}
FADE = float(os.environ.get("FADE", "6"))
RIDGE = float(os.environ.get("RIDGE", "0.05"))
GROUP = {"Root height": "root", "Root dip": "root", "Bridge height": "bridge", "Bridge width": "bridge", "Side width": "bridge",
         "Tip projection": "tip", "Tip height": "tip", "Tip width": "tip", "Tip roundness": "tip", "Columella height": "base",
         "Nose base depth": "base", "Wing width": "wings", "Wing height": "wings", "Wing depth": "wings", "Wing base height": "wings",
         "Wing crease depth": "wings", "Upper wing width": "wings", "Nostril end height": "wings"}

if os.environ.get("ROOT_MASK"):
    # the free fit moves the root's skin by 2 to 3.5 mm up to about 12 mm above the eye line and out to 12 mm from the middle, past the
    # nose mask. A mask that cuts that movement leaves a crease, so the root's mask follows the fit's own falloff: full within RM_X mm
    # of the middle and below RM_Y mm over the eye line, fading to zero over RM_FADE mm, eyes and lid pieces excluded
    rx, ry, rf = (float(os.environ.get(k, v)) for k, v in (("RM_X", "10"), ("RM_Y", "8"), ("RM_FADE", "6")))
    rmask = smoothstep((rx + rf - np.abs(ref[:, 0])) / rf) * smoothstep((ry + rf - ref[:, 1]) / rf) * smoothstep((ref[:, 1] + 12) / 4) * ~hidden
    W = np.maximum(W, rmask)
rs = os.environ.get("ROOT_SRC", "blend")
if rs == "live":
    _w = smoothstep((ref[:, 1] + 8) / 6)[None, :, None]
    fit = _w * live + (1 - _w) * fit
elif rs == "blend":
    top, fd = float(os.environ.get("BLEND_TOP", "4")), float(os.environ.get("BLEND_FADE", "4"))
    _w = smoothstep((ref[:, 1] - top) / fd)[None, :, None]
    fit = _w * root + (1 - _w) * fit
T = fit - root
Ts = symmetric(T) * W[None, :, None]

# whole-nose sliders, applied first: the nose moved forward (z) or up (y), or widened (x scaled), over the whole mask W. Each head's
# values are solved by least squares on the scored nose; the local handles then take what is left.
def face_under_nose():
    """The face as it would be without the nose: the depth of the skin inside the mask, filled in by a biharmonic membrane from the skin
    around it. Returns the filled depths and their slope in y, both per vertex."""
    import scipy.sparse as sp, scipy.sparse.linalg as spl
    D = W > 0.02
    I = [i for i in range(n) for _ in NBL[i]]
    J = [j for i in range(n) for j in NBL[i]]
    A = sp.csr_matrix((np.ones(len(I)), (I, J)), shape=(n, n))
    deg = np.asarray(A.sum(1)).ravel()
    Lap = sp.diags(deg) - A
    L2 = (Lap @ Lap).tocsr()
    fr, fx = np.where(D)[0], np.where(~D)[0]
    z = ref[:, 2].copy()
    z[fr] = spl.spsolve(L2[fr][:, fr].tocsc(), -L2[fr][:, fx] @ z[fx])
    dz = np.zeros(n)
    skin = np.where(~hidden)[0]
    for i in np.where(W > 0)[0]:
        q = skin[np.linalg.norm(np.c_[ref[skin, :2], z[skin]] - [*ref[i, :2], z[i]], axis=1) < 4.0]
        if len(q) < 4: continue
        P = np.c_[ref[q, :2] - ref[i, :2], np.ones(len(q))]
        dz[i] = np.linalg.lstsq(P, z[q], rcond=None)[0][1]
    return z, dz


NBL = [np.array(sorted(a)) for a in nb]
GN, G = [], []
Ts0 = Ts.copy()
for g in os.environ.get("GLOBALS", "z,y,xs").split(","):
    if not g: continue
    f = np.zeros((n, 3))
    if g == "z": f[:, 2] = 1; GN.append("Nose depth")
    elif g == "y": f[:, 1] = 1; GN.append("Nose height")
    elif g == "xs": f[:, 0] = ref[:, 0] / 10; GN.append("Nose width")
    elif g in ("zr", "ys"):
        if "BZ" not in dir(): BZ, BDY = face_under_nose()
        if g == "zr":
            # the nose grows out of the face: each point moves forward in proportion to its height over the face under the nose,
            # 1 mm per unit at the highest point of the scored nose
            # the root keeps its own sliders, so the growth fades out between DEPTH_LO and DEPTH_HI mm about the eye line
            lo, hi = float(os.environ.get("DEPTH_LO", "-20")), float(os.environ.get("DEPTH_HI", "0"))
            h = np.clip(ref[:, 2] - BZ, 0, None) * smoothstep((hi - ref[:, 1]) / (hi - lo))
            f[:, 2] = h / h[evalv].max(); GN.append("Nose depth")
            TIPDEPTH = np.where(evalv & (f[:, 2] >= 0.7))[0]
            G.append(f); continue
        # the nose slides up the face: every point moves 1 mm up along the face under the nose, so the nose keeps its height over the
        # face and the skin around it only slides
        hl, hh = float(os.environ.get("HEIGHT_LO", "-99")), float(os.environ.get("HEIGHT_HI", "99"))
        f[:, 1] = 1; f[:, 2] = BDY; f *= smoothstep((hh - ref[:, 1]) / (hh - hl))[:, None]; GN.append("Nose height")
    G.append(f * W[:, None])
G = np.array(G).reshape(len(GN), n, 3)
if len(GN):
    gv = np.zeros((H, len(GN)))
    free = list(range(len(GN)))
    if "TIPDEPTH" in dir():
        # the grown nose's value is the forward movement of its tip (the points at 70% or more of the nose's height over the face),
        # so that the tip sliders do not have to cancel it
        g = GN.index("Nose depth"); free.remove(g)
        gv[:, g] = Ts[:, TIPDEPTH, 2].mean(1)
    A = G[free][:, evalv].reshape(len(free), -1).T
    R_ = Ts - np.einsum("hg,gnc->hnc", gv, G)
    gv[:, free] = np.array([np.linalg.lstsq(A, R_[h, evalv].reshape(-1), rcond=None)[0] for h in range(H)])
    Ts = Ts - np.einsum("hg,gnc->hnc", gv, G)
else:
    gv = np.zeros((H, 0))
for g, nm in enumerate(GN): print(f"  {nm:20s} range {gv[:, g].min():6.2f} .. {gv[:, g].max():6.2f}")
NAMED = json.load(open(os.environ["CURATED"]))
for e in filter(None, os.environ.get("EXTRA", "").split(",")):
    nm, vi, ax = e.split(":"); NAMED.append([nm, int(vi), int(ax)]); GROUP[nm] = "bridge"
names = [a for a, _, _ in NAMED]
hv = np.array([[i, a] for _, i, a in NAMED])
K = len(NAMED)
L = np.array([Ts[:, i, a] for i, a in hv]).T  # H x K: each head's movement of each handle point, mm

d = np.full((K, n), np.inf)
for k, (i, a) in enumerate(hv):
    p = ref[i]
    d[k] = np.minimum(np.linalg.norm(ref - p, axis=1), np.linalg.norm(ref - p * [-1, 1, 1], axis=1))
R = np.array([RAD[GROUP[nm]] for nm in names])[:, None]
# each fade is at least FADE_GAIN times the slider's largest movement in KOTOR's spread (plus the range margin), so that the slider alone at
# either end cannot fold the skin at the edge of its support
amp = np.abs(L).max(0) * (1 + 2 * float(os.environ.get("MARGIN", "0.15")))
Fk = np.maximum(FADE, float(os.environ.get("FADE_GAIN", "0")) * amp)[:, None]
sup = smoothstep((R + Fk - d) / Fk)  # K x n, 1 within R, 0 beyond R + its fade
HF = float(os.environ.get("HOLE_FADE", "0"))
if HF:
    # the wing sliders leave the nostrils' openings as they are: their support fades to zero over HOLE_FADE mm towards the inside of
    # the nostrils and the rim facing into it
    _ins = np.where(hidden | rim)[0]
    _ins = _ins[(ref[_ins, 1] < -30) & (W[_ins] > 0)]
    dh = np.array([np.linalg.norm(ref[_ins] - p, axis=1).min() for p in ref])
    wing = np.array([GROUP[nm] == "wings" for nm in names])
    sup[wing] *= smoothstep(dh / HF)[None, :]


def fields(V):
    """The local fields for the values V (H x K), by ridge regression at each vertex on the handles that cover it."""
    M = np.zeros((K, n, 3))
    for v in np.where(W > 0)[0]:
        act = np.where(sup[:, v] > 0)[0]
        if not len(act): continue
        A = V[:, act]
        G_ = A.T @ A + np.diag(RIDGE * H / np.maximum(sup[act, v], 1e-3) ** 2)
        M[act, v] = np.linalg.solve(G_, A.T @ Ts[:, v]) * sup[act, v][:, None]
    return relax(symmetric(M) * W[None, :, None])


INSIDE = np.where(hidden | rim)[0]


def relax(M):
    """The skin inside each nostril and the rim facing into it follow the skin around them: each of their vertices takes the mean of its
    neighbours' movement, NOSTRIL times over, so the nostril moves as one piece with the wing. Then SMOOTH rounds of light smoothing of
    every field, to keep the fields' slopes low."""
    for _ in range(int(os.environ.get("NOSTRIL", "0"))):
        for v in INSIDE:
            if len(NBL[v]): M[:, v] = M[:, NBL[v]].mean(1)
    for _ in range(int(os.environ.get("SMOOTH", "0"))):
        A = np.stack([M[:, NBL[v]].mean(1) if len(NBL[v]) else M[:, v] for v in range(n)], 1)
        M = (0.5 * M + 0.5 * A) * (W > 0)[None, :, None]
    return holes(M)


def holes(M):
    """Each nostril, its inside and the rim facing into it, moves as one affine piece fitted to the skin around its opening (RING rings
    of neighbours), so the opening stretches with the wing and the rim cannot fold over. Affine pieces add up to an affine piece, so this
    holds for any mix of sliders."""
    rings = int(os.environ.get("RING", "0"))
    if not rings: return M
    for side in (1, -1):
        P = set(i for i in INSIDE if side * ref[i, 0] > 0.3 and ref[i, 1] < -30 and W[i] > 0)
        Q, edge = set(), set(P)
        for _ in range(rings):
            edge = set(j for i in edge for j in NBL[i]) - P - Q
            Q |= edge
        P, Q = np.array(sorted(P)), np.array(sorted(Q))
        X = np.c_[ref[Q], np.ones(len(Q))]
        A = np.linalg.solve(X.T @ X + 1e-3 * np.eye(4), X.T @ M[:, Q].transpose(1, 0, 2).reshape(len(Q), -1))
        M[:, P] = (np.c_[ref[P], np.ones(len(P))] @ A).reshape(len(P), M.shape[0], 3).transpose(1, 0, 2)
    return M


MU = float(os.environ.get("MU", "0.3"))
values = L.copy()
M = fields(values)
for it in range(int(os.environ.get("ALS", "0"))):
    # each head's values: least squares on the scored nose, pulled towards the handle movements by MU per unit
    A = M[:, evalv].reshape(K, -1).T
    G_ = A.T @ A + MU * evalv.sum() * np.eye(K)
    values = np.array([np.linalg.solve(G_, A.T @ Ts[h, evalv].reshape(-1) + MU * evalv.sum() * L[h]) for h in range(H)])
    M = fields(values)
rec = np.einsum("hk,knc->hnc", values, M)
err = np.linalg.norm((rec - Ts)[:, evalv], axis=2).mean(1)
miss = np.linalg.norm(Ts0[:, evalv], axis=2).mean(1)
far = [float((np.linalg.norm(M[k], axis=1)[d[k] > R[k, 0] + Fk[k, 0]] ** 2).sum()) for k in range(K)]
Mf = M.reshape(K, -1); nm_ = np.linalg.norm(Mf, axis=1); cos = (Mf @ Mf.T) / np.outer(nm_, nm_)
np.fill_diagonal(cos, 0)
contrib = np.linalg.norm(np.einsum("hk,knc->hknc", values, M), axis=3).sum(1)
canc = np.linalg.norm(rec, axis=2) / np.maximum(contrib, 1e-9)
print(f"root {rs}, radius x{os.environ.get('RADIUS', '1')}, fade {FADE}, ridge {RIDGE}")
print(f"missing move {np.median(miss):.2f} mm, left after the sliders {np.median(err):.2f} mm (medians); worst head {err.max():.2f}")
print(f"worst pair cosine {np.abs(cos).max():.2f}; pairs over 0.5: {int((np.abs(cos) > 0.5).sum() // 2)}; movement beyond support: {max(far):.2e}")
print(f"cancelling (built movement over the sum of slider movements), median over moved vertices: {np.median(canc[:, evalv]):.2f}")
for k in range(K):
    own = M[k, hv[k, 0], hv[k, 1]]
    print(f"  {names[k]:20s} fade {Fk[k, 0]:5.1f} range {values[:, k].min():6.2f} .. {values[:, k].max():6.2f}  own point per unit {own:5.2f}")
r_ = np.linalg.norm(rec - Ts, axis=2)
np.savez(OUT_, resid=r_, G=G, gvalues=gv, gnames=np.array(GN), M=M, values=values, handles=hv, names=np.array(names), W=W, evalv=evalv, ref=ref, root=root, live=live, fit=fit, Ts=Ts, bz=BZ if "BZ" in dir() else ref[:, 2], hidden=hidden, rim=rim)

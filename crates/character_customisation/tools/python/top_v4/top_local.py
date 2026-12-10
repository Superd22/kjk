"""The top of the face's sliders as local sliders with shaped supports (link 9 redone, roadmap decision 81, version 4 section 9.3).
`JAW_SPLIT=<fits> top_local.py <fits> <targets> <hairline dir> [out.npz]`, run from `top_face_v4_inputs`.

The movements, the shared shift (the fixed "Top base") and the handles' names and places are those of `top_design.py`. What changes is
each slider's field. `top_design.py` fitted it over the whole mesh by least squares across the heads, so every slider moved skin up to
134 mm from its handle. Here each slider has a support, and its field is zero outside it by construction:

1. Distance is measured along the skin, over the visible triangles only, so the eye's opening is a hole and a brow slider cannot reach
   the lower lid across it.
2. The support's core is shaped to the anatomy. A brow slider's core is a band that runs along the brow line (the front-most skin of each
   column 0 to 35 mm above the eyes' line on the mean target), at the handle's height over that line. The skin between the brows and the
   inner corner sliders get a small patch round the handle. A forehead slider gets a broad area. The support is the core plus R mm along
   the skin, then a fade.
3. Parts are hard limits. A slider only reaches the parts listed for it (`mesh::ZONES`), faded over PART_FADE mm inside that region's
   edge. No brow, forehead or temple slider reaches the lids: their support fades to zero by LID mm from the eye's opening. Lid sliders
   fade to zero at the opening's ring and stay below the brow line. Temple sliders stay outside the eye's outer corner. Forehead sliders
   stop above the highest hairline of the heads (`top_v4/hairline.py`), so that every head's forehead below its hairline is covered.
4. Each fade is at least FADE_GAIN (2.5) times the slider's largest movement over KOTOR's spread with the range margin.

A head's handle value is the mean movement of the core's left half along the handle's axis. At each vertex, the fields are fitted by
ridge regression of the heads' movements on the values of the handles whose support covers it, with a penalty that grows toward the edge
of each support (the jaw's `jaw_local.py`). The penalty is RIDGE times each handle's own sum of squared values, so a handle that moves
less than a millimetre is not swamped. Each head's values are then solved by least squares on the whole feature, as in
`top_design.py`. The fields are mirrored. The output has `top_design.py`'s keys, so `top_package.py`, `reach.py` and `sbuild.py` read it."""
import sys, os, json
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
import numpy as np
from scipy.sparse import coo_matrix, diags
from scipy.sparse.csgraph import dijkstra
from scipy.spatial import cKDTree
from common import obj
from jaw_design_frame import HIDDEN, TRIS, LOCAL, N, EXT, EXT1

FITS, TARGETS, HAIRLINES = sys.argv[1:4]
OUT = sys.argv[4] if len(sys.argv) > 4 else None
FADE_GAIN = float(os.environ.get("FADE_GAIN", 2.5))
FADE_MIN = float(os.environ.get("FADE_MIN", 6))
MARGIN = float(os.environ.get("MARGIN", 0.15))
PART_FADE = float(os.environ.get("PART_FADE", 4))
LID = float(os.environ.get("LID", 1))
LID_FADE = float(os.environ.get("LID_FADE", 3))
MU = float(os.environ.get("MU", 0.005))
RIDGE = float(os.environ.get("RIDGE", 0.02))
FOREHEAD, BROWS, EYES, NOSE, CHEEKS = 1, 2, 3, 4, 5
# (name, handle x, y, axis, core, R mm, parts, kind). The handle is `top_design.py`'s. Core: ("point",) the handle and its mirror;
# ("band", x0, x1) the brow line between x0 and x1 mm out, moved up or down to the handle's height; ("area", x0, x1, y0, y1) the skin in
# that box on each side; ("line", x0, y0, x1, y1) the skin within 1.5 mm of that segment seen from the front, on each side. Kind "brow" (brows, forehead and temples) stays off the lids; "lid" fades to zero at the opening's ring and stays
# under the brow line; "nose" (the skin by the inner corner) fades to zero at the ring.
SLIDERS = [
    ("Forehead slope", 0, 54, 2, ("area", 0, 22, 44, 58), 6, {FOREHEAD, BROWS}, "brow"),
    ("Forehead roundness", 0, 35, 2, ("area", 0, 22, 28, 40), 6, {FOREHEAD, BROWS}, "brow"),
    ("Forehead width", 45, 41, 0, ("area", 40, 60, 30, 76), 6, {FOREHEAD, BROWS}, "brow"),
    ("Brow depth", 30, 13, 2, ("band", 10, 46), 4, {BROWS, FOREHEAD, EYES}, "brow"),
    ("Brow ridge", 30, 27, 2, ("band", 12, 46), 4, {BROWS, FOREHEAD}, "brow"),
    ("Brow height", 30, 13, 1, ("band", 10, 46), 4, {BROWS, FOREHEAD, EYES}, "brow"),
    ("Brow tilt", 48, 13, 1, ("band", 38, 56), 4, {BROWS, FOREHEAD, EYES}, "brow"),
    ("Brow ridge sharpness", 30, 8, 2, ("band", 12, 46), 3, {BROWS, EYES}, "brow"),
    ("Glabella depth", 0, 12, 2, ("area", 0, 9, 6, 16), 4, {BROWS, FOREHEAD, EYES, NOSE}, "brow"),
    ("Glabella width", 14, 14, 0, ("point",), 5, {BROWS, FOREHEAD, EYES, NOSE}, "brow"),
    ("Temple width", 58, 30, 0, ("area", 50, 62, 18, 42), 5, {FOREHEAD, BROWS, EYES}, "temple"),
    ("Temple hollow", 54, 5, 0, ("area", 44, 58, -12, 10), 4, {EYES, BROWS, CHEEKS}, "temple"),
    ("Upper lid fullness", 30, 5, 2, ("band", 14, 44), 2, {BROWS, EYES}, "lid"),
    ("Under-eye fullness", 30, -9, 2, ("area", 14, 46, -15, -7), 4, {EYES, CHEEKS}, "lid"),
    ("Inner corner skin height", 9, -1, 1, ("area", 6, 14, -4, 2), 4, {EYES, NOSE, CHEEKS}, "nose"),
    ("Inner corner hollow", 12, -4, 2, ("area", 10, 20, -8, -1), 4, {EYES, NOSE, CHEEKS}, "nose"),
    ("Side of the nose depth", 9, -10, 2, ("area", 4, 14, -14, -6), 4, {EYES, NOSE, CHEEKS}, "nose"),
    ("Inner corner height", 12, -4, 1, ("area", 10, 20, -8, -1), 4, {EYES, NOSE, CHEEKS}, "nose"),
    ("Skin above the inner corner height", 12, 2, 1, ("area", 10, 20, 0, 8), 4, {EYES, NOSE, BROWS}, "nose"),
    ("Forehead sides", 30, 45, 2, ("area", 22, 42, 32, 58), 6, {FOREHEAD, BROWS}, "brow"),
    ("Forehead side depth", 52, 55, 2, ("area", 44, 60, 40, 78), 6, {FOREHEAD, BROWS}, "brow"),
    ("Temple depth", 56, 20, 2, ("area", 48, 62, 0, 40), 5, {FOREHEAD, BROWS, EYES}, "temple"),
    ("Nose to inner corner line", 7, -1, 2, ("line", 0, 2, 13, -4), 2, {NOSE, EYES, BROWS}, "nose"),
    ("Under the inner corner depth", 18, -10, 2, ("area", 12, 24, -14, -6), 4, {EYES, NOSE, CHEEKS}, "lid"),
    ("Nose bridge depth", 0, -6, 2, ("area", 0, 4, -10, 2), 4, {NOSE, EYES, BROWS}, "nose"),
    ("Bridge side depth", 6, -6, 2, ("area", 4, 10, -10, 2), 4, {NOSE, EYES, BROWS}, "nose"),
    ("Upper forehead", 0, 72, 2, ("area", 0, 20, 63, 78), 6, {FOREHEAD}, "brow"),
    ("Upper forehead sides", 30, 72, 2, ("area", 22, 40, 62, 78), 6, {FOREHEAD}, "brow"),
    ("Hairline", 0, 90, 2, ("area", 0, 20, 82, 96), 6, {FOREHEAD}, "brow"),
    ("Hairline sides", 30, 88, 2, ("area", 22, 40, 80, 94), 6, {FOREHEAD}, "brow"),
]
HAIR = {"mod_hp_pfha01", "mod_kenobi", "pfha06", "pmha06", "mod_kyle_katarn"}

heads = sorted(f[:-len("_target.obj")] for f in os.listdir(TARGETS) if f.endswith("_target.obj"))
H, K = len(heads), len(SLIDERS)
flags = json.load(open(f"{FITS}/flags.json"))
label, weight = EXT1(flags["label"]), EXT1(flags["zone"])
start = np.array([EXT(LOCAL(obj(f"{FITS}/{h}_start.obj")[0])) for h in heads])
target = np.array([LOCAL(obj(f"{TARGETS}/{h}_target.obj")[0]) for h in heads])
T = target - start
learn = np.array([h not in HAIR for h in heads])
base = T[learn].mean(0)
D = T - base
ref = target[learn].mean(0)
x, y, z = ref.T
free = (weight >= 0.9) & ~HIDDEN
moved = np.abs(T).max((0, 2)) > 1e-3
evalv = moved & free
hair_zone = np.isin(label, [FOREHEAD, BROWS])
skin = lambda h: ~hair_zone if heads[h] in HAIR else np.ones(N, bool)
FLIP = np.array([-1.0, 1, 1])
mir = cKDTree(ref).query(ref * FLIP)[1]

# the skin as a graph of its visible triangles' edges, so the openings are holes
vis = ~HIDDEN[TRIS].any(1)
e = np.r_[TRIS[vis][:, [0, 1]], TRIS[vis][:, [1, 2]], TRIS[vis][:, [2, 0]]]
e = np.unique(np.sort(e, 1), axis=0)
G = coo_matrix((np.linalg.norm(ref[e[:, 0]] - ref[e[:, 1]], axis=1), (e[:, 0], e[:, 1])), shape=(N, N)).tocsr()
G = G + G.T


def geo(src):
    """Distance along the skin from the nearest of the vertices `src`, in mm; inf off the visible skin."""
    src = np.flatnonzero(src) if np.asarray(src).dtype == bool else np.asarray(src)
    return dijkstra(G, directed=False, indices=src, min_only=True)


def smoothstep(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


# the edge of the eye's opening, the lid margin: the skin the fit holds (`top_ceiling`'s ring) round each eye, in front of the eyeball.
# The visible skin's own border with the hidden triangles lies behind the eyeball, where the lid's inside goes out of sight.
# The outer corner's tip lies 1 to 5 mm deep, so the cut in depth only leaves out the socket's lining behind the eyeball.
margin = EXT1(flags["held"]).astype(bool) & ~HIDDEN & (np.abs(y) < 8) & (np.abs(x) > 15) & (np.abs(x) < 50) & (z > -3)
d_ring = geo(margin)
outer_x = np.abs(x[margin]).max()

# the brow line on the mean target: the front-most free skin of each 2 mm column, 0 to 35 mm above the eyes' line, smoothed
cols = np.arange(0, 58, 2.0)
by = []
for c in cols:
    m = free & np.isin(label, [FOREHEAD, BROWS, EYES]) & (np.abs(np.abs(x) - c) < 1.5) & (y > 0) & (y < 35)
    by.append(np.median(y[m][np.argsort(-z[m])[:4]]))
by = np.convolve(np.pad(by, 1, mode="edge"), np.ones(3) / 3, mode="valid")
brow_y = lambda xx: np.interp(np.abs(xx), cols, by)
print("brow line (mm out: mm up):", ", ".join(f"{c:.0f}: {b:.1f}" for c, b in zip(cols[::3], by[::3])))

# the hairline that every head's forehead must reach: the highest over the heads, column by column
hl = []
for h in heads:
    f = f"{HAIRLINES}/{h}.json"
    if os.path.exists(f):
        j = json.load(open(f))
        if j["x"]:
            o = np.argsort(j["x"])
            hl.append(np.interp(x, np.array(j["x"])[o], np.array(j["y"])[o], left=np.nan, right=np.nan))
hair_top = np.nanmax(np.array(hl), axis=0)
hair_top = np.where(np.isnan(hair_top), np.nanmax(hair_top), hair_top)

hv, cores, V = [], [], np.zeros((H, K))
for k, (name, hx, hy, a, core, R, parts, kind) in enumerate(SLIDERS):
    near = np.flatnonzero(free & (np.hypot(x - hx, y - hy) < 4) & (x >= -0.5))
    i = int(near[np.argmax(ref[near, 2])])
    hv.append((i, a))
    if core[0] == "point":
        c = np.zeros(N, bool); c[[i, mir[i]]] = True
    elif core[0] == "band":
        dy = y[i] - brow_y(x[i])
        c = free & (np.abs(x) >= core[1]) & (np.abs(x) <= core[2]) & (np.abs(y - brow_y(x) - dy) < 1.5) & (d_ring > 1)
    elif core[0] == "line":
        p0, p1 = np.array(core[1:3], float), np.array(core[3:5], float)
        q = np.c_[np.abs(x), y]
        u = np.clip((q - p0) @ (p1 - p0) / ((p1 - p0) @ (p1 - p0)), 0, 1)
        c = free & (np.linalg.norm(q - (p0 + u[:, None] * (p1 - p0)), axis=1) < 1.5)
    else:
        c = free & (np.abs(x) >= core[1]) & (np.abs(x) <= core[2]) & (y >= core[3]) & (y <= core[4])
    cores.append(c)
    left = np.flatnonzero(c & (x >= -0.5))
    V[:, k] = D[:, left, a].mean(1)
    # a haired head's movement on the forehead and the brows copies KOTOR's hair, so its handle value there is 0, and with no skin of its
    # own left to solve on, the pull keeps its value at 0
    if hair_zone[left].mean() > 0.5: V[~learn, k] = 0

amp = np.abs(V).max(0) * (1 + 2 * MARGIN)
fade = np.maximum(FADE_MIN, FADE_GAIN * amp)
W = np.zeros((K, N))
for k, (name, hx, hy, a, core, R, parts, kind) in enumerate(SLIDERS):
    d = geo(cores[k])
    w = smoothstep((R + fade[k] - d) / fade[k])
    region = np.isin(label, list(parts)) & ~HIDDEN
    w *= smoothstep(geo(~region & ~HIDDEN) / PART_FADE) * region
    # the skin's lip that turns into the opening is folded already, so a fade of 2 mm at the margin flipped it at the slightest move
    if kind in ("brow", "temple"):
        w *= smoothstep((d_ring - LID) / LID_FADE)
    else:
        w *= smoothstep((d_ring - 1) / 5)
    if kind == "lid" and y[hv[k][0]] > 0:
        w *= smoothstep((brow_y(x) - 2 - y) / 3)
    if kind == "temple":
        w *= smoothstep((np.abs(x) - outer_x + 4) / 4)
    if name.startswith(("Forehead", "Upper forehead", "Hairline")):
        w *= smoothstep((hair_top + 10 - y) / 10)
    W[k] = np.where(np.isfinite(w), w, 0)
W = 0.5 * (W + W[:, mir]) * np.array([np.isin(label, list(s[6])) for s in SLIDERS])


# V_WEIGHT=<w> weights the skin of the inverted V (within 16 mm of the middle, 12 mm below to 8 mm above the eyes' line, the front of the
# face) w times in the fields' fit and in each head's values: the fit missed it by 0.5 to 0.8 mm on pmha02 and its V came back (David,
# 2026-11-25)
vzone = (np.abs(x) < 16) & (y > -12) & (y < 8) & (z > 12)
wv = np.where(vzone, float(os.environ.get("V_WEIGHT", 5)), 1.0)
_Am = (G > 0).astype(float)
_Lap = (diags(np.ones(N)) - diags(1 / np.maximum(_Am.sum(1).A1, 1)) @ _Am).tocsr()
LTL = (_Lap.T @ _Lap).tocsr()
BEND = float(os.environ.get("BEND", 100))
# BEND_NOSE=<b> sets the penalty of the small sliders by the inner corners and the bridge (kind "nose"): the targets remove the V that the
# nose's root sliders put into the start with a fairly sharp correction along the V's line, which BEND forbids
bend_k = np.array([float(os.environ.get("BEND_NOSE", BEND)) if s_[7] == "nose" else BEND for s_ in SLIDERS])


def fields(rows, vals):
    """Each slider's field, fitted on the heads `rows` with their values `vals`, zero outside its support, mirrored.

    By default all the fields are solved together, with a penalty of BEND on each field's bend from vertex to vertex (the square of its
    Laplacian over the visible skin). Fitted vertex by vertex instead (BEND=0), neighbouring vertices took unrelated values, and every
    slider crumpled the skin at the ends of its range: its sharpest edges bent by 24 degrees at the median against a degree or two for a
    smooth swell (`crumple.py`). A field is held at 0 outside its support, so the penalty also makes it fade out smoothly."""
    X0 = vals[rows]
    if BEND > 0:
        from scipy.sparse.linalg import LinearOperator, cg
        Gm = X0.T @ X0
        act = W > 1e-4
        ridge = RIDGE * np.diag(Gm)[:, None] * (1 + 4 * (1 - W) ** 2)
        lam = (bend_k * np.diag(Gm).mean())[:, None]
        pre = np.where(act, 1 / (np.diag(Gm)[:, None] * wv + ridge + lam * LTL.diagonal()[None]), 1.0).ravel()

        def op(z):
            Z = z.reshape(K, N) * act
            Y = (Gm @ Z) * wv + ridge * Z + lam * (LTL @ Z.T).T
            return np.where(act, Y, z.reshape(K, N)).ravel()

        A = LinearOperator((K * N, K * N), matvec=op)
        P = LinearOperator((K * N, K * N), matvec=lambda z: pre * z)
        M = np.zeros((K, N, 3))
        for c in range(3):
            b = (X0.T @ D[rows, :, c]) * wv * act
            z, _ = cg(A, b.ravel(), M=P, rtol=1e-8, maxiter=3000)
            M[:, :, c] = z.reshape(K, N) * act
        return 0.5 * (M + M[:, mir] * FLIP) * (W > 1e-4)[:, :, None]
    M = np.zeros((K, N, 3))
    for v in np.flatnonzero(W.max(0) > 1e-4):
        act = np.flatnonzero(W[:, v] > 1e-4)
        A = X0[:, act]
        Gm = A.T @ A + np.diag(RIDGE * (A * A).sum(0) * (1 + 4 * (1 - W[act, v]) ** 2))
        M[act, v] = np.linalg.solve(Gm, A.T @ D[rows, v]) * W[act, v][:, None]
    M = 0.5 * (M + M[:, mir] * FLIP) * (W > 1e-4)[:, :, None]
    if os.environ.get("FIELD_SMOOTH"):
        Am = (G > 0).astype(float); Wm = diags(1 / np.maximum(Am.sum(1).A1, 1)) @ Am
        for k in range(K):
            sup = (W[k] > 1e-4)[:, None]
            for _ in range(int(os.environ["FIELD_SMOOTH"])):
                s = M[k] + 0.5 * (Wm @ M[k] - M[k]); s = s - 0.53 * (Wm @ s - s)
                M[k] = np.where(sup, s, 0)
    return M


def solve(h, Mx, mu=0.0):
    """A head's values by least squares on the whole feature, pulled toward its handle values by `mu` per scored vertex."""
    m = evalv & skin(h)
    sw = np.repeat(np.sqrt(wv[m]), 3)
    A = Mx[:, m].reshape(K, -1).T * sw[:, None]
    lam = mu * m.sum()
    v = np.linalg.solve(A.T @ A + (lam + 1e-9) * np.eye(K), A.T @ (D[h, m].ravel() * sw) + lam * V[h])
    return v, m


# ALS rounds of the nose's `design_local.py`: each head's values are solved on the whole feature, pulled toward its handle values by MU, and
# the fields are fitted again on those values. The handle values stay the names' meaning; the rounds let a slider take up what its
# neighbours' handles share.
vals = V.copy()
M = fields(learn, vals)
for _ in range(int(os.environ.get("ALS", 6))):
    vals = np.array([solve(h, M, MU)[0] for h in range(H)])
    M = fields(learn, vals)
# V_MODES=<n> adds n sliders taken from the leftover in the inverted V's zone (version 4, section 9.4 step 5: when named handles stall, a
# part's sliders may come from the leftover's main patterns over the heads). How deep KOTOR's V is varies from head to head (-4.4 to 5.6
# on `vfront.py`), the start heads share theirs, and no named local slider reproduced the difference. Each pattern is taken on the zone
# (within 20 mm of the middle, 14 mm below to 12 mm above the eyes' line, the front of the face), made mirror-symmetric, smoothed, and
# faded to 0 within VMODE_FADE mm of the zone.
MODE_NAMES = []
V_MODES = int(os.environ.get("V_MODES", 2))
if V_MODES:
    from scipy.sparse.linalg import splu
    patch = (np.abs(x) < 20) & (y > -14) & (y < 12) & (z > 5) & ~HIDDEN
    res = D[learn] - np.einsum("hk,knc->hnc", vals[learn], M)
    Xr = res[:, patch].reshape(learn.sum(), -1)
    _u, _s, vt = np.linalg.svd(Xr - Xr.mean(0), full_matrices=False)
    d_patch = dijkstra(G, directed=False, indices=np.flatnonzero(patch), min_only=True)
    vf = float(os.environ.get("VMODE_FADE", 8))
    free_ = ~patch & (d_patch < vf) & ~HIDDEN & ~margin
    Uf, Ff = np.flatnonzero(free_), np.flatnonzero(~free_)
    lu = splu(LTL[Uf][:, Uf].tocsc())
    extra, ex_h = [], []
    for j in range(V_MODES):
        m = np.zeros((N, 3)); m[patch] = vt[j].reshape(-1, 3)
        m = 0.5 * (m + m[mir] * FLIP)
        m[~patch] = 0
        # smoothed: as close to the pattern as it can be on the zone, with a penalty of VMODE_BEND on its bend, and 0 beyond the fade
        reg = np.flatnonzero(patch | free_)
        Aq = (diags(patch[reg].astype(float)) + float(os.environ.get("VMODE_BEND", 30)) * LTL[reg][:, reg]).tocsc()
        m[reg] = splu(Aq).solve(m[reg] * patch[reg, None])
        mag = np.linalg.norm(m, axis=1)
        m /= mag.max()
        i = int(np.argmax(mag))
        near = np.linalg.norm(ref - ref[i], axis=1) < 25
        print(f"V pattern {j + 1}: {100 * _s[j] ** 2 / (_s ** 2).sum():.0f}% of the zone's leftover, "
              f"{100 * (mag[near] ** 2).sum() / (mag ** 2).sum():.0f}% of its movement within 25 mm of its peak")
        extra.append(m); ex_h.append((i, 2)); MODE_NAMES.append(f"V pattern {j + 1}")
    M = np.concatenate([M, np.array(extra)])
    K = len(M)
    V = np.c_[V, np.zeros((H, len(extra)))]
    hv += ex_h
    vals = np.array([solve(h, M, MU)[0] for h in range(H)])
top = np.isin(label, [FOREHEAD, BROWS, EYES])
zones = {"glabella": evalv & top & (np.abs(x) < 12) & (y < 30), "temples": evalv & top & (np.abs(x) > 48)}
rest = ~(zones["glabella"] | zones["temples"])
zones["brows"] = evalv & (label == BROWS) & rest
zones["forehead"] = evalv & (label == FOREHEAD) & rest
zones["around the eyes"] = evalv & (label == EYES) & rest
zones["top of the nose"] = evalv & (label == NOSE)
zones["whole feature"] = evalv & np.isin(label, [FOREHEAD, BROWS, EYES, NOSE])
left_in, left_out = {q: [] for q in zones}, {q: [] for q in zones}
for h in range(H):
    # LEFT_OUT=0 skips the fits with each head left out of the learning, which take a minute with BEND
    for Mx, store in ((M, left_in),) + (((fields(learn & (np.arange(H) != h), vals), left_out),) if os.environ.get("LEFT_OUT", "1") != "0" else ()):
        v, m = solve(h, Mx, MU)
        Rr = np.linalg.norm(D[h] - np.tensordot(v, Mx, 1), axis=1)
        for q, zm in zones.items():
            if (zm & m).sum() >= 5: store[q].append(Rr[zm & m].mean())
print("| Zone | Today's base, no slider | Sliders | Sliders, head left out of the learning |")
print("|---|---|---|---|")
for q, zm in zones.items():
    nos = np.nanmedian([np.linalg.norm(T[h, zm & skin(h)], axis=1).mean() for h in range(H)])
    print(f"| {q} | {nos:.2f} | {np.median(left_in[q]):.2f} | {np.median(left_out[q]) if left_out[q] else float('nan'):.2f} |")
print("\n| Slider | Fade (mm) | Handle values over the heads (mm) |")
print("|---|---|---|")
for k, (name, *_r) in enumerate(SLIDERS):
    print(f"| {name} | {fade[k]:.1f} | {V[:, k].min():+.1f} to {V[:, k].max():+.1f} |")

if OUT:
    values = np.array([solve(h, M, MU)[0] for h in range(H)])
    np.savez(OUT, M=M, base=base, values=values, handles=np.array(hv), names=np.array([s[0] for s in SLIDERS] + MODE_NAMES), heads=np.array(heads),
             start=start, target=target, evalv=evalv, support=W, handle_values=V)

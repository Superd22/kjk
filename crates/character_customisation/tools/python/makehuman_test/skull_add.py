"""The skull's fixed base and local sliders, made from what MakeHuman's head shape and cheek sliders leave over (head-notes/kjk-makehuman-
slider-test-2026-11-25.md, "The skull, the cheeks and the back of the head"), as jaw_add.py made the jaw's.

The leftover of each head is read on the skin skull_solve.py solves: from each vertex of the solved build (<build dir>) to KOTOR's surface
along KOTOR's normal at the closest point, where that point is within MATCH_MM (12 mm) and its normal within 60 degrees of ours. Skin a bald reference filled counts FILL_W. Each head's
leftover is smoothed over SMOOTH_MM mm first, because KOTOR's facets put a corner's noise into it. Then:
- its weighted mean over the heads becomes a fixed base movement, applied to every head at full strength ("Skull shared base", not a
  slider). It is not made symmetric, because part of it corrects the shared base's own lopsidedness;
- inside each of the five parts (PARTS below), the first pattern of what is left over the heads becomes a slider.
A part's support is its own skin, faded to zero over PART_FADE mm along the skin. The movement is carried onto the skin around by smooth
filling, made mirror-symmetric through MakeHuman's vertex pairs, kept to skin facing outward, faded off the held skin
(skull_solve.py's: the face's features, the jaw's parts and the neck) over at least 2.5 times its largest movement on any head, and
never less than HOLD_FADE mm, and then faired over FAIR_MM mm (14 by default; see fair()) with the held skin at zero. Each ear's flap (ears/ears_v4.json) follows the affine map that best carries its root ring. A slider's unit moves its largest point by 1 mm. Each head's value is its leftover's weighted least-squares
score. The range is the heads' values plus a quarter on each side, or with RANGES=<skull_solve.py json> (a FREE=1 solve) its values plus
15% on each side. Then the ends are repaired as fix_ends.py does, on the shared base and, with REPAIR_ON, on chosen solved heads.

Writes <out dir>/sliders_<name>.json (feature skull_add: the base and the local sliders), page_<name>.json (no presets) and
<name>_values.json.

Usage: python -I skull_add.py <build dir> <out dir> <name>"""
import json, os, sys
import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import dijkstra
from scipy.spatial import cKDTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skull_measure import *

bdir, out_dir, name = sys.argv[1:4]
FILL_W = float(os.environ.get("FILL_W", "0.2"))
PART_FADE = float(os.environ.get("PART_FADE", "12"))
HOLD_FADE = float(os.environ.get("HOLD_FADE", "12"))
EXT = float(os.environ.get("EXT", "30"))
SMOOTH_MM = float(os.environ.get("SMOOTH_MM", "8"))
FAIR = int(os.environ.get("FAIR", "20"))
LIMIT = float(os.environ.get("LIMIT", "40"))
RANGES = json.load(open(need(os.environ["RANGES"])))["values"] if os.environ.get("RANGES") else None
EAR_RIDGE = float(os.environ.get("EAR_RIDGE", "10"))
NPER = {k: int(v) for k, v in (x.rsplit("=", 1) for x in os.environ.get("NPER", "").split(",") if x)}
names = heads()

from skull_solve_masks import SOLVED, HELD, FLAPS
ref = LOCAL(base()[first])
T = merged_tris()
hid = u8("hidden").astype(bool)
T = T[~hid[T].any(1)]
e = np.unique(np.sort(np.r_[T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]], 1), axis=0)
G = coo_matrix((np.linalg.norm(ref[e[:, 0]] - ref[e[:, 1]], axis=1), (e[:, 0], e[:, 1])), shape=(N0, N0)).tocsr()
G = G + G.T
nb = [[] for _ in range(N0)]
for a, b in e:
    nb[a].append(b); nb[b].append(a)
nb = [np.array(x, int) for x in nb]
along = lambda sel: dijkstra(G, indices=np.nonzero(sel)[0], min_only=True)
_raw = np.array(json.load(open(need(os.path.join(DATA, "likeness/head.json"))))["pos"]).reshape(-1, 3)
mir = group[cKDTree(_raw).query(_raw * [-1, 1, 1])[1][first]]

# the parts, named on the shared base in the head frame (mm), on both sides
X, Y, Zc = np.abs(ref[:, 0]), ref[:, 1], ref[:, 2]
PARTS = {
    "cheekbone": SOLVED & (Y > -32) & (Y < 2) & (X > 38) & (Zc > -55),
    "lower cheek": SOLVED & (Y >= -66) & (Y <= -32) & (X > 32) & (Zc > -55),
    "temple": SOLVED & (Y >= 2) & (Y < 48) & (X > 36) & (Zc > -58) & (Zc < -5),
    "side in front of the ear": SOLVED & (Y > -45) & (Y < 25) & (Zc <= -55) & (Zc > -78) & (X > 45),
    "below the ear": SOLVED & (Y >= -75) & (Y <= -45) & (Zc <= -55) & (Zc > -118) & (X > 28),
}
TITLE = {"cheekbone": "Cheekbone", "lower cheek": "Lower cheek", "temple": "Temple", "side in front of the ear": "Side of the face",
         "below the ear": "Below the ear"}

MATCH_MM = float(os.environ.get("MATCH_MM", "12"))


def agree(P, n, d):
    """A match counts where it is within MATCH_MM and KOTOR's normal is within 60 degrees of ours."""
    vn = np.zeros_like(P)
    fn = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    for k in range(3):
        np.add.at(vn, T[:, k], fn)
    vn /= np.linalg.norm(vn, axis=1, keepdims=True) + 1e-12
    return (d < MATCH_MM) & (np.einsum("ij,ij->i", vn[sv], n) > 0.5)


# the leftover of each head, and its weight
bm = json.load(open(need(os.path.join(bdir, "meta.json"))))
sv = np.nonzero(SOLVED)[0]
Ls, Ws = [], []
for h in names:
    v, t, fl = kotor_surface(h)
    S = Surface(v, t, 0.7)
    sfill = fl[cKDTree(v).query(S.p)[1]] if fl is not None else np.zeros(len(S.p), bool)
    P = build(bdir, h)
    d, i = S.tree.query(P[sv])
    n = S.n[i]
    r = np.einsum("ij,ij->i", S.p[i] - P[sv], n)[:, None] * n
    w = np.where(sfill[i], FILL_W, 1.0) * agree(P, n, d)
    L = np.zeros((N0, 3)); W = np.zeros(N0)
    L[sv], W[sv] = r, w
    # smoothing over SMOOTH_MM: a weighted average over the vertices within that distance on the solved skin
    if SMOOTH_MM > 0:
        tree = cKDTree(P[sv])
        Lw = L[sv] * W[sv, None]
        sm = np.array([Lw[k].sum(0) for k in tree.query_ball_point(P[sv], SMOOTH_MM)])
        ws = np.array([W[sv][k].sum() for k in tree.query_ball_point(P[sv], SMOOTH_MM)])
        L[sv] = np.where(ws[:, None] > 0, sm / np.maximum(ws, 1e-9)[:, None], 0)
    Ls.append(L); Ws.append(W)
L, W = np.array(Ls), np.array(Ws)
d_held = along(HELD)
d_solved = along(SOLVED)
skin = u8("skin").astype(bool)
PAIRS_E = {}
for k, tri in enumerate(T):
    for a, b in ((0, 1), (1, 2), (2, 0)):
        PAIRS_E.setdefault(tuple(sorted((tri[a], tri[b]))), []).append(k)
PAIRS = np.array([v for v in PAIRS_E.values() if len(v) == 2])


# skin that faces away from the head's long axis on the shared base: the movements never reach the throat's lining and the other insides
# that join the outer skin, which the fairing would otherwise carry them into
_vn = np.zeros_like(ref)
_fn = np.cross(ref[T[:, 1]] - ref[T[:, 0]], ref[T[:, 2]] - ref[T[:, 0]])
for _k in range(3):
    np.add.at(_vn, T[:, _k], _fn)
_ax = ref - np.c_[np.zeros(N0), ref[:, 1], np.full(N0, -60.0)]
OUTWARD = np.einsum("ij,ij->i", _vn, _ax) > 0
OUTWARD[np.unique(np.concatenate([f[1] for f in FLAPS]))] = True


def smoothstep(x):
    x = np.clip(x, 0, 1)
    return x * x * (3 - 2 * x)


FAIR_MM = float(os.environ.get("FAIR_MM", "14"))
_el = np.linalg.norm(ref[e[:, 0]] - ref[e[:, 1]], axis=1)
_w = 1.0 / np.maximum(_el, 0.3) ** 2
_A = coo_matrix((np.r_[_w, _w], (np.r_[e[:, 0], e[:, 1]], np.r_[e[:, 1], e[:, 0]])), shape=(N0, N0)).tocsr()
LAP = (coo_matrix((np.asarray(_A.sum(1)).ravel(), (np.arange(N0), np.arange(N0))), shape=(N0, N0)) - _A).tocsr()


def fair(m, free):
    """The bend penalty of version 4: solves (I + t L) m' = m over the free skin, with the rest held at m (zero there), t = FAIR_MM^2.
    The Laplacian's weights are 1 / edge length^2, so t sets a smoothing length in mm on any mesh density."""
    from scipy.sparse.linalg import spsolve
    from scipy.sparse import identity
    fi = np.nonzero(free)[0]
    A = (identity(N0, format="csr") + FAIR_MM ** 2 * LAP)
    Aff = A[fi][:, fi].tocsc()
    out = m.copy()
    for c in range(3):
        out[fi, c] = spsolve(Aff, m[fi, c])
    return out


def field(f, sup, biggest=0.0, symmetric=True):
    """A movement known on the solved skin (times its support) to every vertex: filled smoothly onto the skin around (the ear's flap
    among it), mirror-symmetric, faired, and faded off the held skin over max(HOLD_FADE, 2.5 * biggest)."""
    fade = max(HOLD_FADE, 2.5 * biggest)
    reach = (d_solved <= EXT) & ~HELD & OUTWARD
    m = np.zeros((N0, 3)); m[SOLVED] = (f * sup[:, None])[SOLVED]
    fill = reach & ~SOLVED
    for _ in range(300):
        avg = np.array([m[k].mean(0) if len(k) else np.zeros(3) for k in nb])
        m[fill] = avg[fill]
    if symmetric:
        m = 0.5 * (m + m[mir] * [-1, 1, 1])
    m[~reach] = 0
    # the fade follows the distance from the held skin, whose edge is jagged vertex by vertex: fairing after the fade, with everything off
    # the reach held at zero, keeps that edge out of the movement
    m = m * smoothstep(d_held / fade)[:, None]
    if FAIR_MM > 0:
        m = fair(m, reach)
    else:
        for _ in range(FAIR):
            for c in (0.5, -0.53):
                avg = np.array([m[k].mean(0) if len(k) else np.zeros(3) for k in nb])
                m = m + c * (avg - m) * reach[:, None]
        m[~reach] = 0
    # each ear's flap follows its root ring as a whole: the affine map that best carries the ring's points (with a pull toward a plain
    # shift, because the ring is nearly flat) carries the flap. Filled vertex by vertex, its front and back would follow different skin
    # and the lobe would fold; moved as one piece, its root would shear where the ring stretches. The skin round it is faired again with
    # the flap held where its map puts it, twice, so that the skin and the flap meet smoothly
    flap = np.zeros(N0, bool)
    for ring, inner in FLAPS:
        flap[inner] = True
    for it in range(3):
        for ring, inner in FLAPS:
            p = ref[ring] - ref[ring].mean(0)
            X = np.c_[p, np.ones(len(ring))]
            lam = EAR_RIDGE * len(ring)
            A = np.linalg.solve(X.T @ X + np.diag([lam, lam, lam, 0.0]), X.T @ m[ring])
            m[inner] = np.c_[ref[inner] - ref[ring].mean(0), np.ones(len(inner))] @ A
        if it < 2 and FAIR_MM > 0:
            m = fair(m, reach & ~flap)
    return m


def tri_normals(V):
    n = np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]])
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-15)


n_ref = tri_normals(ref)
a_ref = np.degrees(np.arccos(np.clip((n_ref[PAIRS[:, 0]] * n_ref[PAIRS[:, 1]]).sum(1), -1, 1)))


# REPAIR_ON=<build dir> and REPAIR_HEADS=<head,head>: the ends are also checked on those solved heads, each built with the slider moved from
# its own value to the end and every other value kept. A slider can pass its ends on the shared base and still crease on a solved head.
ON = []
if os.environ.get("REPAIR_ON"):
    _bm = json.load(open(need(os.path.join(os.environ["REPAIR_ON"], "meta.json"))))
    _km = [f"{x['feature']}:{x['name']}" for x in _bm["meta"]]
    for _h in os.environ["REPAIR_HEADS"].split(","):
        _B = build(os.environ["REPAIR_ON"], _h)
        _n = tri_normals(_B)
        ON.append((_B, _n, np.degrees(np.arccos(np.clip((_n[PAIRS[:, 0]] * _n[PAIRS[:, 1]]).sum(1), -1, 1))), dict(zip(_km, _bm["values"][_h]))))
CUR = {"name": None}


def faults(m, v):
    n = tri_normals(ref + v * m)
    rise = np.degrees(np.arccos(np.clip((n[PAIRS[:, 0]] * n[PAIRS[:, 1]]).sum(1), -1, 1))) - a_ref
    turned = (n * n_ref).sum(1) < 0
    bad = set(T[PAIRS[rise > LIMIT]].ravel().tolist()) | set(T[turned].ravel().tolist())
    worst, nturn = float(rise.max()), int(turned.sum())
    for B, nB, aB, vals in ON:
        x = vals.get(f"skull_add:{CUR['name']}", 0.0)
        n = tri_normals(B + (v - x) * m)
        r = np.degrees(np.arccos(np.clip((n[PAIRS[:, 0]] * n[PAIRS[:, 1]]).sum(1), -1, 1))) - aB
        t = (n * nB).sum(1) < 0
        bad |= set(T[PAIRS[r > LIMIT]].ravel().tolist()) | set(T[t].ravel().tolist())
        worst, nturn = max(worst, float(r.max())), nturn + int(t.sum())
    return bad, worst, nturn


def repair(m, lo, hi, rounds=80):
    moving = np.abs(m).max(1) > 0
    before = [faults(m, v)[1:] for v in (lo, hi)]
    for _ in range(rounds):
        bad = faults(m, lo)[0] | faults(m, hi)[0]
        if not bad:
            break
        ring = set(bad)
        for _ in range(2):
            ring |= set(np.concatenate([nb[u] for u in ring]).tolist())
        ring = np.array(sorted(u for u in ring if moving[u]))
        if not len(ring):
            break
        avg = np.array([m[nb[u]].mean(0) for u in ring])
        m = m.copy(); m[ring] = 0.5 * m[ring] + 0.5 * avg
    return m, before, [faults(m, v)[1:] for v in (lo, hi)]


def entry(m, **kw):
    w = m @ FR / FSC  # head-frame mm to world metres
    mv = w[group]
    v = np.nonzero(np.abs(mv).max(1) > 1e-9)[0]
    return {"kind": "after", "zone": "skull", "vertices": v.tolist(), "moves": [round(float(x), 9) for x in mv[v].ravel()], "keys": [], **kw}


def score(m):
    """Each head's weighted least-squares value of movement m against its leftover."""
    num = np.einsum("hn,hnc,nc->h", W, L, m)
    den = np.einsum("hn,nc,nc->h", W, m, m)
    return num / np.maximum(den, 1e-9)


new, values = [], {h: {} for h in names}
wsum = W.sum(0)
mean = np.where(wsum[:, None] > 0, (W[:, :, None] * L).sum(0) / np.maximum(wsum, 1e-9)[:, None], 0)
mb = field(mean, np.ones(N0), symmetric=False)
mb = field(mean, np.ones(N0), float(np.linalg.norm(mb, axis=1).max()), symmetric=False)
new.append(entry(mb, name="Skull shared base", unit="", low=0.0, high=1.0, fixed=True, group="base",
                 hint="The part of KOTOR's skulls, cheeks and sides that MakeHuman's head shape and cheek sliders miss on every head, once every head starts from the shared base. It is always applied."))
var = L - mean[None]
for part, sel in PARTS.items():
    sup = smoothstep(1 - along(sel) / PART_FADE)
    Wp = W * sup[None]
    U, s_, Vt = np.linalg.svd((var * np.sqrt(Wp)[:, :, None]).reshape(len(names), -1), full_matrices=False)
    for q in range(NPER.get(part, 1)):
        nm = TITLE[part] + (f", shape {q + 1}" if NPER.get(part, 1) > 1 else "")
        f = Vt[q].reshape(-1, 3) / np.maximum(np.sqrt(np.maximum(Wp.mean(0), 1e-9)), 1e-3)[:, None]
        f[Wp.mean(0) < 1e-6] = 0
        m = field(f, sup)
        biggest = 0.0
        for _ in range(4):
            m = m / np.linalg.norm(m, axis=1).max()
            sc = score(m)
            if RANGES:
                sc = np.array([RANGES[h][f"skull_add:{nm}"] for h in names])
            if np.abs(sc).max() <= biggest * 1.05:
                break
            biggest = float(np.abs(sc).max())
            m = field(f, sup, biggest)
        m = m / np.linalg.norm(m, axis=1).max()
        if not RANGES:
            sc = score(m)
        else:
            # the fade follows the largest movement the final range asks for, with its 15% on each side
            reach_mm = 1.3 * float(np.abs(sc).max())
            if reach_mm > biggest:
                biggest = reach_mm
                m = field(f, sup, reach_mm)
                m = m / np.linalg.norm(m, axis=1).max()
        # a slider's sign: its high end moves its part outward
        out = np.einsum("nc,nc->n", m, ref - np.array([0.0, -20.0, -70.0]))
        if out[sel].sum() < 0:
            # RANGES holds the values of the slider as it was written, already turned this way
            m = -m
            if not RANGES:
                sc = -sc
        lo, hi = float(sc.min()), float(sc.max())
        pad = (0.15 if RANGES else 0.25) * (hi - lo)
        lo, hi = lo - pad, hi + pad
        CUR["name"] = nm
        m, before, after = repair(m, lo, hi)
        m = m / np.linalg.norm(m, axis=1).max()
        new.append(entry(m, name=nm, unit="mm", low=round(lo, 3), high=round(hi, 3), group="local",
                         hint=f"Moves the {part} out (higher) or in (lower), at 1 mm per unit at its largest point."))
        for i, h in enumerate(names):
            values[h][f"skull_add:{nm}"] = float(sc[i])
        mag = np.linalg.norm(m, axis=1)
        print(f"{nm:24s} holds {s_[q] ** 2 / (s_ ** 2).sum():.0%} of what varies there; range {lo:.1f} to {hi:.1f}; fades over "
              f"{max(HOLD_FADE, 2.5 * biggest):.0f} mm; {mag[~sel & (along(sel) > PART_FADE)].sum() / mag.sum():.0%} of its movement off its part; "
              f"ends (crease, turned) {before} -> {after}")
print(f"shared base: peak {np.linalg.norm(mb, axis=1).max():.2f} mm, median over the solved skin {np.median(np.linalg.norm(mb[SOLVED], axis=1)):.2f} mm")
os.makedirs(out_dir, exist_ok=True)
json.dump({"fields": [], "sliders": new, "vertex_count": VC}, open(os.path.join(out_dir, f"sliders_{name}.json"), "w"))
json.dump({"heads": []}, open(os.path.join(out_dir, f"page_{name}.json"), "w"))
json.dump(values, open(os.path.join(out_dir, f"{name}_values.json"), "w"))
print(f"wrote the skull set {name}: 1 fixed base and {len(new) - 1} local sliders")

"""Local sliders for the top of the face made from what a solved set leaves over, one per part of the feature, as jaw_add.py made the
jaw's (head-notes/kjk-makehuman-slider-test-2026-11-25.md, "The top of the face").

The leftover of each head is its target minus its finished build with the set's solved values (<build dir>, made by mhbuild.mjs), on the
feature's vertices below the head's hairline (top_lib.py). Then:
- its mean over the heads becomes a fixed base movement, applied to every head at full strength ("Top shared base", not a slider). It is
  not made symmetric, because part of it corrects the shared base's own lopsidedness;
- inside each part, the first pattern of what is left over the heads becomes a slider (NPER="part=2,..." asks for more patterns).
The parts are named on the mean target (parts() below, drawn by top_parts.py). A part's support is its own skin, faded to zero over
PART_FADE mm measured along the skin. Distances along the skin never cross the eye's opening: the hidden triangles that close it are left
out of the skin. Where a head's leftover is not known (above its hairline), it counts as the mean, so it adds nothing to a pattern.
The movement is carried onto the skin around the feature (the skull above the hairline, the side of the head) by smooth filling, up to
EXT mm along the skin, made mirror-symmetric through MakeHuman's vertex pairs, smoothed off the feature's skin by SMOOTH rounds of
Taubin's method, and kept at zero on the still skin: the validated nose, the cheeks below the feature, the mouth and the ears, and the
edge of the eye's opening, which the eye's curve builds.
Version 4's rule sets how far it fades: over at least 2.5 times the movement it has to take down to zero, on the head that moves most,
read within NEAR (8) mm of the still skin and of the opening's edge, and never less than HOLD_FADE mm from the still skin or LID_FADE mm from
the opening's edge (the lids are narrow, so their fade is shorter). A slider's unit moves its
largest point by 1 mm, and each head's value is its leftover's least-squares score on the slider. The range is the heads' values plus a
quarter on each side, or with RANGES=<top_solve.py json> the values that solve gives (run with FREE=1) plus 15% on each side. Then the
ends are repaired as fix_ends.py does: where the slider at either end of its range, on the shared base, folds two neighbouring triangles by
more than LIMIT degrees more than at rest or turns a triangle, its movement is averaged with its neighbours over two rings, only where it
already moves.

The set is written as the brow set <name> in <out dir> (the test stack's toptest folder): sliders_<name>.json holds the base and the new
sliders in group "local", split_<name>.json their movements of the brow's finer triangles, and page_<name>.json no presets.
<name>_values.json holds each head's new values.

Usage: python -I top_add.py <build dir> <out dir> <name>"""
import json, os, sys
import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import dijkstra
from scipy.spatial import cKDTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from top_lib import *

PART_FADE = float(os.environ.get("PART_FADE", "10"))
EXT = float(os.environ.get("EXT", "25"))
HOLD_FADE = float(os.environ.get("HOLD_FADE", "10"))
LID_FADE = float(os.environ.get("LID_FADE", "4"))
NEAR = float(os.environ.get("NEAR", "8"))
LIMIT = float(os.environ.get("LIMIT", "40"))
SMOOTH = int(os.environ.get("SMOOTH", "8"))
NPER = {k: int(v) for k, v in (x.rsplit("=", 1) for x in os.environ.get("NPER", "").split(",") if x)}
TAG = f", round {os.environ['ROUND']}" if os.environ.get("ROUND") else ""

# ---------- the mesh, its skin, its mirror and its parts ----------
T = triangles()
SKINT = T[~HIDDEN[T].any(1)]  # the visible skin: the eye's opening is a hole
e = np.unique(np.sort(np.r_[SKINT[:, [0, 1]], SKINT[:, [1, 2]], SKINT[:, [2, 0]]], 1), axis=0)
ref = ext_all(base(), np.zeros((NS, 3)))
G = coo_matrix((np.linalg.norm(ref[e[:, 0]] - ref[e[:, 1]], axis=1), (e[:, 0], e[:, 1])), shape=(N, N)).tocsr()
G = G + G.T
nb = [[] for _ in range(N)]
for a, b in e:
    nb[a].append(b); nb[b].append(a)
nb = [np.array(x, int) for x in nb]
# the mean of each vertex's neighbours, as one sparse matrix (a vertex with none gets 0)
_deg = np.array([len(k) for k in nb], float)
AVG = coo_matrix((np.ones(2 * len(e)) / np.maximum(_deg[np.r_[e[:, 0], e[:, 1]]], 1), (np.r_[e[:, 0], e[:, 1]], np.r_[e[:, 1], e[:, 0]])),
                 shape=(N, N)).tocsr()
along = lambda sel: dijkstra(G, indices=np.nonzero(sel)[0], min_only=True)
_raw = np.array(json.load(open(need(os.path.join(DATA, "likeness/head.json"))))["pos"]).reshape(-1, 3)
_mirm = group[cKDTree(_raw).query(_raw * [-1, 1, 1])[1][first]]
_key = {tuple(sorted(p)): N0 + j for j, p in enumerate(PARM.tolist())}
mir = np.r_[_mirm, [_key.get(tuple(sorted((_mirm[a], _mirm[b]))), N0 + j) for j, (a, b) in enumerate(PARM)]]
margin = MARGIN


def parts():
    """Each vertex's part (1 to 8, as PARTS; 0 for none), named on the mean target in the head frame (mm, the eyes' line at y = 0, each
    eye's centre about 31.5 mm from the middle, the top of the opening about 4.5 mm over the line and the crease over the lid about 12).
    Only the feature's vertices get a part. In order of precedence:
    glabella: within 13 mm of the middle, from 4 to 32 mm over the eyes' line;
    temple: more than 49 mm from the middle, above 10 mm under the eyes' line;
    inner corner and the cheek beside the bridge: less than 24 mm from the middle, from 18 mm under the eyes' line to 6 mm over it;
    outer corner: more than 40 mm from the middle, from 12 mm under the eyes' line to 9 mm over it;
    upper lid: from the eyes' line to 11 mm over it;
    brow ridge: from 11 to 30 mm over the eyes' line;
    forehead: higher;
    cheek under the eye (with CHEEK=1, top_lib.py): more than 12 mm under the eyes' line;
    lower lid: the rest, under the eyes' line."""
    x, y = np.abs(MEAN[:, 0]), MEAN[:, 1]
    p = np.zeros(N, int)
    f = np.zeros(N, bool); f[vid] = True
    rules = [
        (6, (x < 13) & (y > 4) & (y < 32)),
        (7, (x > 49) & (y > -10)),
        (3, (x < 24) & (y > -18) & (y < 6)),
        (4, (x > 40) & (y > -12) & (y < 9)),
        (1, (y >= 0) & (y < 11)),
        (9, y < -12),
        (5, (y >= 11) & (y < 30)),
        (8, y >= 30),
        (2, y < 0),
    ]
    for k, r in rules:
        p[f & (p == 0) & r] = k
    return p


lab = parts()
plab = lab[vid]

if __name__ == "__main__":
    bdir, out_dir, name = sys.argv[1:4]
    RANGES = json.load(open(need(os.environ["RANGES"])))["values"] if os.environ.get("RANGES") else None
    names = THEADS

    # the leftover, with what lies above a head's hairline unknown
    bm = json.load(open(need(os.path.join(bdir, "meta.json"))))
    km = [f"{m['feature']}:{m['name']}" for m in bm["meta"]]
    L, K = [], []
    for h in names:
        vals = dict(zip(km, bm["values"][h]))
        L.append(target(h)[vid] - ext_all(f32(os.path.join(bdir, f"{h}.bin")), extra_for(vals))[vid])
        K.append(below_hairline(h))
    L, K = np.array(L), np.array(K)
    # BAR_CLEAN=1 (with BAR=1): the brow bar of the targets (top_bar.py, already smoothed along the brow) is taken out of the leftover
    # before SMOOTH_MM smooths it, and put back after, so the smoothing removes the targets' noise but not the bar
    # BAR_PART=1 (with BAR=1) takes it out too, but does not put it back: the brow bar gets its own part and sliders (below)
    bar_part = os.environ.get("BAR_PART") == "1" and os.environ.get("BAR") == "1"
    bar_clean = (os.environ.get("BAR_CLEAN") == "1" or bar_part) and os.environ.get("BAR") == "1"
    if bar_clean:
        Dv = np.array([BAR_D[THEADS.index(h)][vid] for h in names])
        L = L - Dv
    cnt = np.maximum(K.sum(0), 1)
    mean = (L * K[..., None]).sum(0) / cnt[:, None]
    var = np.where(K[..., None], L - mean, 0.0)
    # SMOOTH_MM (0: none) smooths the shared base and every head's leftover over the feature's skin before any shape is taken from them,
    # by heat diffusion with a reach of about SMOOTH_MM mm (solving (I + t L) x = y, t = SMOOTH_MM^2 / 2, L weighted by 1 / length^2).
    # The targets carry the noise of a free fit to KOTOR's low-poly facets, and shapes fitted to it crease the skin (round 1's wrinkles).
    SMOOTH_MM = float(os.environ.get("SMOOTH_MM", "0"))
    if SMOOTH_MM > 0:
        from scipy.sparse import diags
        from scipy.sparse.linalg import splu
        pos = -np.ones(N, int); pos[vid] = np.arange(len(vid))
        ev = e[(pos[e[:, 0]] >= 0) & (pos[e[:, 1]] >= 0)]
        wv = 1 / np.maximum(np.linalg.norm(ref[ev[:, 0]] - ref[ev[:, 1]], axis=1), 0.2) ** 2
        # inside the brow band, the smoothing reaches BAR_ACROSS mm across the brow (top_lib.bar_reach)
        wv = wv * bar_reach(ref, ev, SMOOTH_MM)
        a, b = pos[ev[:, 0]], pos[ev[:, 1]]
        W = coo_matrix((np.r_[wv, wv], (np.r_[a, b], np.r_[b, a])), shape=(len(vid), len(vid))).tocsr()
        Lap = diags(np.asarray(W.sum(1)).ravel()) - W
        lu = splu((diags(np.ones(len(vid))) + 0.5 * Lap).tocsc())
        mean = lu.solve(mean)
        var = np.stack([lu.solve(v) for v in var])
    if bar_clean and not bar_part:
        dmean = (Dv * K[..., None]).sum(0) / cnt[:, None]
        mean = mean + dmean
        var = var + np.where(K[..., None], Dv - dmean, 0.0)

    zone_n = zones()[np.r_[first, first[PARM[:, 0]]]]
    on = np.zeros(N, bool); on[vid] = True
    still = (np.isin(zone_n, ["nose", "mouth", "ears and sides", "chin", "jaw"]) | (LABEL == 4)) & ~on
    # the cheek below the feature is held, from CHEEK_STILL (-20 mm, or -38 mm with the cheek under the eye in the feature) down
    still |= np.isin(zone_n, ["cheeks"]) & ~on & (MEAN[:, 1] < float(os.environ.get("CHEEK_STILL", "-38" if CHEEK else "-20")))
    d_still = along(still)
    d_margin = along(margin)
    d_feat = along(on)
    skin = ~HIDDEN
    FT = SKINT
    _edges = {}
    for t, tri in enumerate(FT):
        for a, b in ((0, 1), (1, 2), (2, 0)):
            _edges.setdefault(tuple(sorted((tri[a], tri[b]))), []).append(t)
    PAIRS = np.array([v for v in _edges.values() if len(v) == 2])

    def smoothstep(x):
        x = np.clip(x, 0, 1)
        return x * x * (3 - 2 * x)

    def field(f_vid, sup, biggest=0.0, symmetric=True, smooth_all=0, lid_fade=None, bar=False, hold_fade=None):
        """A movement given on the feature's skin (times its support) to every vertex: filled smoothly onto the skin around,
        mirror-symmetric, smoothed, and faded off the still skin and the opening's edge. biggest is its largest movement on any head
        (mm), which sets how far it fades."""
        # the socket's lining behind the eyeball stays at zero: nobody sees it, and a movement there would set the slider's unit
        reach = (d_feat <= max(EXT, 2.5 * biggest)) & ~still & skin & ~LINING
        m = np.zeros((N, 3)); m[vid] = f_vid * sup[vid, None]
        fill = reach & ~on
        for _ in range(400):
            avg = AVG @ m
            m[fill] = avg[fill]
        if symmetric:
            m = 0.5 * (m + m[mir] * [-1, 1, 1])
        soft = reach & (~on if os.environ.get("SMOOTH_PARTS") != "1" else True)
        for _ in range(0 if bar else SMOOTH):
            for f in (0.5, -0.53):
                avg = AVG @ m
                m = m + f * (avg - m) * soft[:, None]
        # smooth_all rounds of Taubin's method over all of the movement, the feature's skin too: the movement then carries KOTOR's mass
        # and not the folds of its low-poly facets (David, 2026-11-25: our brows match KOTOR's mass and do not copy its facet folds)
        for _ in range(smooth_all):
            for f in (0.5, -0.53):
                m = m + f * (AVG @ m - m) * reach[:, None]
        m[~reach] = 0
        # version 4's fade, at least 2.5 times the movement it has to take down to zero: measured next to the held skin (within NEAR mm
        # of it) rather than at the slider's largest point anywhere, which on the lids made the fade wider than the lid itself, so the
        # slider vanished on its own part and the heads asked for ever larger values
        mag = np.linalg.norm(m, axis=1)
        top = max(mag.max(), 1e-12)
        near_s = mag[(d_still < NEAR) & reach].max(initial=0) / top
        near_m = mag[(d_margin < NEAR) & reach].max(initial=0) / top
        fade = max(HOLD_FADE if hold_fade is None else hold_fade, 2.5 * biggest * near_s)
        lfade = max(LID_FADE if lid_fade is None else lid_fade, 2.5 * biggest * near_m)
        hold = smoothstep(d_still / fade) * smoothstep(d_margin / lfade)
        m = m * hold[:, None]
        # FAIR_MM (0: none) fairs the finished movement, the bend penalty of version 4: it solves (I + t L) m' = m over the moving skin
        # (t = FAIR_MM^2 / 2, L weighted by 1 / length^2), with the still skin, the opening's edge and the lining held at zero. Each
        # slider's shape then bends no more sharply than about FAIR_MM mm allows, also where the fades meet the held skin.
        if FAIR_MM > 0:
            m = fair(m, reach & (hold > 0), bar)
        return m

    FAIR_MM = float(os.environ.get("FAIR_MM", "0"))
    _fw = 1 / np.maximum(np.linalg.norm(ref[e[:, 0]] - ref[e[:, 1]], axis=1), 0.2) ** 2
    # inside the brow band, the fairing reaches BAR_ACROSS mm across the brow (top_lib.bar_reach), so it keeps the brow bar
    _fw0 = _fw
    _fw_all = _fw * bar_reach(ref, e, FAIR_MM) / max(FAIR_MM, 1e-9) ** 2
    # the brow bar's own sliders (BAR_PART) are faired FAIR_MM along the brow and only BAR_PART_ACROSS (1.5) mm across it
    _fw_bar = _fw0 * bar_reach(ref, e, FAIR_MM, float(os.environ.get("BAR_PART_ACROSS", "1.5"))) / max(FAIR_MM, 1e-9) ** 2

    def fair(m, free, bar=False):
        _fw = _fw_bar if bar else _fw_all
        from scipy.sparse import diags
        from scipy.sparse.linalg import spsolve
        pos = -np.ones(N, int); pos[free] = np.arange(free.sum())
        both = (pos[e[:, 0]] >= 0) & (pos[e[:, 1]] >= 0)
        a, b, w = pos[e[both, 0]], pos[e[both, 1]], _fw[both]
        n = int(free.sum())
        W = coo_matrix((np.r_[w, w], (np.r_[a, b], np.r_[b, a])), shape=(n, n)).tocsr()
        # the degree counts every edge, also those to held vertices, which hold their neighbours toward zero
        deg = np.bincount(np.r_[pos[e[:, 0]][pos[e[:, 0]] >= 0], pos[e[:, 1]][pos[e[:, 1]] >= 0]],
                          weights=np.r_[_fw[pos[e[:, 0]] >= 0], _fw[pos[e[:, 1]] >= 0]], minlength=n)
        A = (diags(np.ones(n)) + 0.5 * FAIR_MM ** 2 * (diags(deg) - W)).tocsc()
        out = np.zeros_like(m)
        out[free] = spsolve(A, m[free])
        return out

    def normals(V):
        n = np.cross(V[FT[:, 1]] - V[FT[:, 0]], V[FT[:, 2]] - V[FT[:, 0]])
        return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-15)

    n_ref = normals(ref)
    a_ref = np.degrees(np.arccos(np.clip((n_ref[PAIRS[:, 0]] * n_ref[PAIRS[:, 1]]).sum(1), -1, 1)))
    # slivers under 0.05 mm^2 on the shared base are left out of the faults: their turning cannot be seen
    _ar = 0.5 * np.linalg.norm(np.cross(ref[FT[:, 1]] - ref[FT[:, 0]], ref[FT[:, 2]] - ref[FT[:, 0]]), axis=1)
    big_t = _ar >= 0.05
    big_p = big_t[PAIRS].all(1)

    def faults(m, v):
        n = normals(ref + v * m)
        rise = np.degrees(np.arccos(np.clip((n[PAIRS[:, 0]] * n[PAIRS[:, 1]]).sum(1), -1, 1))) - a_ref
        rise[~big_p] = 0
        turned = ((n * n_ref).sum(1) < 0) & big_t
        return set(FT[PAIRS[rise > LIMIT]].ravel().tolist()) | set(FT[turned].ravel().tolist()), float(rise.max()), int(turned.sum())

    def repair(m, lo, hi, rounds=int(os.environ.get("REPAIR_ROUNDS", "300"))):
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
            avg = (AVG @ m)[ring]
            m = m.copy(); m[ring] = 0.5 * m[ring] + 0.5 * avg
        # REPAIR_DAMP=1 (round 4): where the averaging stalls with triangles still turned at an end (it reaches a fixed point when a
        # coarse triangle spans held and moving skin, as beside the nose at the inner corner), the movement on the turned triangles and
        # two rings round them is softened by 10% a round until no triangle turns at either end. The range stays as it is.
        if os.environ.get("REPAIR_DAMP") == "1":
            for _ in range(60):
                bad = set()
                for v in (lo, hi):
                    n = normals(ref + v * m)
                    bad |= set(FT[((n * n_ref).sum(1) < 0) & big_t].ravel().tolist())
                if not bad:
                    break
                ring = set(bad)
                for _ in range(2):
                    ring |= set(np.concatenate([nb[u] for u in ring]).tolist())
                m = m.copy(); m[np.array(sorted(ring))] *= 0.9
        return m, before, [faults(m, v)[1:] for v in (lo, hi)]

    def world(m):
        """Head-frame mm per vertex to world metres: (the 4,750's moves, the new vertices' extra)."""
        w = m @ FR / FSC
        return w[group], w[N0:] - 0.5 * (w[PARM[:, 0]] + w[PARM[:, 1]])

    def entry(m, **kw):
        mv, ex = world(m)
        v = np.nonzero(np.abs(mv).max(1) > 1e-9)[0]
        j = np.nonzero(np.abs(ex).max(1) > 1e-9)[0]
        s = {"kind": "after", "zone": "brow", "vertices": v.tolist(), "moves": [round(float(x), 9) for x in mv[v].ravel()], **kw}
        return s, {"j": j.tolist(), "d": [round(float(x), 9) for x in ex[j].ravel()]}

    new, extras, values = [], [], {h: {} for h in names}
    BASE_SMOOTH, PART_SMOOTH = int(os.environ.get("BASE_SMOOTH", "0")), int(os.environ.get("PART_SMOOTH", "0"))
    # BASE_LID_FADE: the shared base's own fade from the opening's edge (LID_FADE by default). Held close to the opening while KOTOR's
    # lids are thick ledges, the base sinks the skin just outside the held ring into a trough under the eye
    BLF = float(os.environ.get("BASE_LID_FADE", LID_FADE))
    mb = field(mean, np.ones(N), symmetric=False, smooth_all=BASE_SMOOTH, lid_fade=BLF)
    mb = field(mean, np.ones(N), float(np.linalg.norm(mb, axis=1).max()), symmetric=False, smooth_all=BASE_SMOOTH, lid_fade=BLF)
    s, x = entry(mb, name="Top shared base" + TAG, unit="", low=0.0, high=1.0, fixed=True, group="base",
                 hint="The part of KOTOR's tops of the face that the sliders miss on every head, once every head starts from the shared base. It is always applied.")
    new.append(s); extras.append(x)
    DIRS = ["across", "up", "forward"]
    for k, part in enumerate(PARTS):
        sup = np.clip(1 - along(lab == k + 1) / PART_FADE, 0, 1)
        sup = sup * sup * (3 - 2 * sup)
        U, sv, Vt = np.linalg.svd((var * sup[vid][None, :, None]).reshape(len(L), -1), full_matrices=False)
        # PART_LID_FADE="part=mm,...": that part's own fade from the opening's edge (round 4: the inner corner's slider turned triangles at
        # the lower inner corner of the opening at its end, where its 8 mm fade met the held edge)
        plf = {k: float(v) for k, v in (x.rsplit("=", 1) for x in os.environ.get("PART_LID_FADE", "").split(",") if x)}.get(part)
        # PART_HOLD_FADE="part=mm,...": that part's own fade from the still skin. The inner corner's slider turned 3 triangles on the border
        # with the held nose, at the inner corner of the head's right eye, where its 10 mm fade left 1 mm of movement next to a held vertex
        phf = {k: float(v) for k, v in (x.rsplit("=", 1) for x in os.environ.get("PART_HOLD_FADE", "").split(",") if x)}.get(part)
        for q in range(NPER.get(part, 1)):
            nm = f"{part[0].upper()}{part[1:]}{'' if q == 0 else f', shape {q + 1}'}{TAG}"
            m = field(Vt[q].reshape(-1, 3), sup, smooth_all=PART_SMOOTH, lid_fade=plf, hold_fade=phf)
            biggest = 0.0
            for _ in range(3):
                m = m / np.linalg.norm(m, axis=1).max()
                mv = m[vid].ravel()
                sc = var.reshape(len(L), -1) @ mv / (mv @ mv)
                if RANGES:
                    sc = np.array([RANGES[h][f"brow:{nm}"] for h in names])
                if np.abs(sc).max() <= biggest * 1.05:
                    break
                biggest = float(np.abs(sc).max())
                m = field(Vt[q].reshape(-1, 3), sup, biggest, smooth_all=PART_SMOOTH, lid_fade=plf, hold_fade=phf)
            m = m / np.linalg.norm(m, axis=1).max()
            lo, hi = float(sc.min()), float(sc.max())
            pad = (0.15 if RANGES else 0.25) * (hi - lo)
            lo, hi = lo - pad, hi + pad
            m, before, after = repair(m, lo, hi)
            if os.environ.get("WHERE_FAULTS") == "1":
                for v in (lo, hi):
                    n = normals(ref + v * m)
                    tt = np.nonzero(((n * n_ref).sum(1) < 0) & big_t)[0]
                    if len(tt):
                        vv = np.unique(FT[tt])
                        print(f"  turned at {v:.1f}: {len(tt)} at {MEAN[vv].mean(0).round(1)}; from the still skin {d_still[vv].min():.1f} mm, "
                              f"from the opening's edge {d_margin[vv].min():.1f} mm; movement there {np.linalg.norm(m[vv], axis=1).max() * abs(v):.2f} mm")
            # the repair averages the movement where the ends crease, which lowers its largest point: one unit moves it by 1 mm again,
            # and the range and the heads' values are scaled to match
            pk = float(np.linalg.norm(m, axis=1).max())
            m, lo, hi, sc = m / pk, lo * pk, hi * pk, sc * pk
            mag = np.linalg.norm(m, axis=1)
            big = mag > 0.5 * mag.max()
            dom = np.abs(m[big]).mean(0)
            outside = float(mag[lab != k + 1].sum() / mag.sum())
            s, x = entry(m, name=nm, unit="mm", low=round(lo, 3), high=round(hi, 3), group="local",
                         hint=f"What the sliders leave over on the {part}, as one shape, at 1 mm per unit at its largest point.")
            new.append(s); extras.append(x)
            for i, h in enumerate(names):
                values[h][f"brow:{nm}"] = float(sc[i])
            print(f"{nm:46s} holds {sv[q] ** 2 / (sv ** 2).sum():.0%} of what varies there; {outside:.0%} of its movement off its own part; "
                  f"moves mostly {DIRS[int(np.argmax(dom))]}; range {lo:.1f} to {hi:.1f}; "
                  f"ends (crease, turned) {before} -> {after}")
    # BAR_PART=1: the brow bar's own sliders, BAR_N (2) of them, from the bar that the targets carry (top_bar.py: KOTOR's raw skin less the
    # target, smoothed along the brow), on the brow band (top_lib.bar_band). Their shapes are the bar's first patterns over the heads, not
    # centred, so the first one carries the mean bar. They are faired along the brow as the others are and only BAR_PART_ACROSS mm across.
    if bar_part:
        bsup = bar_band()
        Dk = np.where(K[..., None], Dv, 0.0) * bsup[vid][None, :, None]
        U, sv, Vt = np.linalg.svd(Dk.reshape(len(L), -1), full_matrices=False)
        for q in range(int(os.environ.get("BAR_N", "2"))):
            nm = f"Brow bar{'' if q == 0 else f', shape {q + 1}'}{TAG}"
            m = field(Vt[q].reshape(-1, 3), bsup, bar=True)
            biggest = 0.0
            for _ in range(3):
                m = m / np.linalg.norm(m, axis=1).max()
                mv = m[vid].ravel()
                sc = Dk.reshape(len(L), -1) @ mv / (mv @ mv)
                if RANGES:
                    sc = np.array([RANGES[h][f"brow:{nm}"] for h in names])
                if np.abs(sc).max() <= biggest * 1.05:
                    break
                biggest = float(np.abs(sc).max())
                m = field(Vt[q].reshape(-1, 3), bsup, biggest, bar=True)
            m = m / np.linalg.norm(m, axis=1).max()
            lo, hi = float(min(sc.min(), 0)), float(max(sc.max(), 0))
            pad = (0.15 if RANGES else 0.25) * (hi - lo)
            lo, hi = lo - pad, hi + pad
            m, before, after = repair(m, lo, hi)
            pk = float(np.linalg.norm(m, axis=1).max())
            m, lo, hi, sc = m / pk, lo * pk, hi * pk, sc * pk
            s, x = entry(m, name=nm, unit="mm", low=round(lo, 3), high=round(hi, 3), group="local",
                         hint="The brow bar that KOTOR's heads have and the targets lack, measured on KOTOR's skin, at 1 mm per unit at its largest point.")
            new.append(s); extras.append(x)
            for i, h in enumerate(names):
                values[h][f"brow:{nm}"] = float(sc[i])
            print(f"{nm:46s} holds {sv[q] ** 2 / (sv ** 2).sum():.0%} of the bar; range {lo:.1f} to {hi:.1f}; ends (crease, turned) {before} -> {after}")
    print(f"shared base: peak {np.linalg.norm(mb, axis=1).max():.2f} mm, mean on the feature {np.linalg.norm(mb[vid], axis=1).mean():.2f} mm")

    # LIFT=1 adds the eye construction's lift of the lids' edges (head_eye_curve::curve::Sizes::lift, read by head_sliders'
    # SliderSet::curve_lift in the test stack's module): 1 plus the value, upper and lower lid, from 0 to 5
    if os.environ.get("LIFT") == "1":
        for nm, lid in (("Upper lid lift", "upper"), ("Lower lid lift", "lower")):
            new.append({"kind": "curve", "zone": "brow", "name": nm, "measure": nm, "unit": "", "low": 0.0, "high": 5.0, "mid": 0.0,
                        "vertices": [], "moves": [], "group": "lids",
                        "hint": f"How far the skin at the {lid} lid's edge stands off the eyeball. At 0 it is today's lift, and each unit adds today's lift once more."})
            extras.append({"j": [], "d": []})
    os.makedirs(out_dir, exist_ok=True)
    json.dump({"vertex_count": VC, "sliders": new, "fields": []}, open(os.path.join(out_dir, f"sliders_{name}.json"), "w"))
    sp = {k: split[k] for k in ("n0", "parents", "faces", "old")}
    sp["extra"] = extras
    json.dump(sp, open(os.path.join(out_dir, f"split_{name}.json"), "w"))
    json.dump({"heads": []}, open(os.path.join(out_dir, f"page_{name}.json"), "w"))
    json.dump(values, open(os.path.join(out_dir, f"{name}_values.json"), "w"))
    print(f"wrote the brow set {name}: 1 fixed base and {len(new) - 1} local sliders")

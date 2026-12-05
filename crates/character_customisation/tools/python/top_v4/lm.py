"""The top of the face's landmarks on one KOTOR head, each by a written rule. `lm.py <scratch> [heads...]` writes `<scratch>/lm.json`
from the meshes in `<scratch>/k0` and `<scratch>/k1all`. KOTOR's lid pieces and eyeballs are separate meshes, so the skin read here is
already the bare opening.

Head frame: millimetres, the eye line at y = 0, x running to the head's left, z pointing forward."""
import sys, json, os
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__))]
sys.path.append(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4"))
from common import *

X, Y = np.array([1.0, 0, 0]), np.array([0, 1.0, 0])
# the vertical slices above each eye, as shares of the way from the inner corner to the outer corner
SLICES = {"inner": 0.2, "mid": 0.5, "outer": 0.8, "root": None}


def column_x(key, inner, outer, xm):
    """The x of a column. The columns over the eye sit at shares of the way from the inner corner to the outer corner. The "root" column
    sits halfway between the inner corner and the head's middle, on the brow line toward the nose, as David asked on 2026-11-24."""
    f = SLICES[key]
    return (inner + xm) / 2 if f is None else inner + f * (outer - inner)


# David's calls of 2026-11-24 on link 2's doubtful heads: the parts of each head left out of the readings. Hair or a hair piece lies in
# the skin mesh over mod_hp_pfha01's and mod_kenobi's brows and foreheads, and over the top of pfha06's, pmha06's and mod_kyle_katarn's
# foreheads. mod_tcs_bastila's eyes carry lash cards built into the skin.
LEFT_OUT = {"mod_hp_pfha01": {"brow", "forehead"}, "mod_kenobi": {"brow", "forehead"}, "mod_tcs_bastila": {"eyes"},
            "pfha06": {"forehead"}, "pmha06": {"forehead"}, "mod_kyle_katarn": {"forehead"}}

KE = json.load(open(os.path.expanduser("~/.claude/tools/likeness-fit-data/sliders/eyes/kotor_eyes.json")))


def eyes(name, k0):
    """Each eyeball's centre and radius in the head frame, from the spheres fitted to KOTOR's eyeball meshes."""
    f = frame(name, k0)
    o = f(np.zeros((1, 3)))[0]
    out = []
    for e in KE[name]:
        c = f(np.array([e["centre"]]))[0]
        r = np.mean([np.linalg.norm(f(np.array([e["centre"]]) + e["radius"] * a)[0] - c) for a in np.eye(3)])
        out.append((c, r))
    return out


HALF, PX = 22.0, 880   # the front view of one eye: 44 mm across at 0.05 mm per pixel, as the paint masks


def zbuffer(tris, c):
    """The front-most depth of the triangles at each pixel of the window around c (-inf where there is none)."""
    zb = np.full((PX, PX), -np.inf)
    sc = PX / (2 * HALF)
    q = np.stack([(tris[..., 0] - c[0] + HALF) * sc, (c[1] + HALF - tris[..., 1]) * sc, tris[..., 2]], -1)
    for a, b, d in q:
        x0, x1 = int(max(0, min(a[0], b[0], d[0]))), int(min(PX - 1, max(a[0], b[0], d[0])))
        y0, y1 = int(max(0, min(a[1], b[1], d[1]))), int(min(PX - 1, max(a[1], b[1], d[1])))
        if x1 < x0 or y1 < y0: continue
        X, Y = np.meshgrid(np.arange(x0, x1 + 1) + 0.5, np.arange(y0, y1 + 1) + 0.5)
        den = (b[1] - d[1]) * (a[0] - d[0]) + (d[0] - b[0]) * (a[1] - d[1])
        if abs(den) < 1e-12: continue
        w0 = ((b[1] - d[1]) * (X - d[0]) + (d[0] - b[0]) * (Y - d[1])) / den
        w1 = ((d[1] - a[1]) * (X - d[0]) + (a[0] - d[0]) * (Y - d[1])) / den
        m = (w0 >= 0) & (w1 >= 0) & (1 - w0 - w1 >= 0)
        z = w0 * a[2] + w1 * b[2] + (1 - w0 - w1) * d[2]
        sub = zb[y0:y1 + 1, x0:x1 + 1]
        m &= z > sub
        sub[m] = z[m]
    return zb


def rim(v, t, ball, c, n=72):
    """The opening's rim, as n points on the skin ordered round the eye from the inner corner. KOTOR's skin has no hole at the eye: it
    folds into a pocket behind the eyeball. So the opening is read as the paint masks read it: the place seen from the front where the
    eyeball's own triangles lie ahead of the skin. The rim is that place's outline, lifted onto the skin's depth at each point."""
    from scipy import ndimage
    near = np.abs(v[t][..., :2] - c[:2]).max(-1).min(-1) < HALF + 5
    skin = zbuffer(v[t[near]], c)
    eye = zbuffer(ball, c) > skin
    lab, k = ndimage.label(eye)
    if k == 0: return None
    mid = PX // 2
    best = min(range(1, k + 1), key=lambda i: np.min(np.hypot(*(np.argwhere(lab == i) - mid).T)))
    eye = lab == best
    edge = eye & ~ndimage.binary_erosion(eye)
    ij = np.argwhere(edge)
    sc = 2 * HALF / PX
    xy = np.c_[c[0] - HALF + (ij[:, 1] + 0.5) * sc, c[1] + HALF - (ij[:, 0] + 0.5) * sc]
    # the skin's depth just outside the opening at each edge pixel
    sk = ndimage.grey_dilation(np.where(np.isfinite(skin) & ~eye, skin, -1e9), size=3)
    z = sk[ij[:, 0], ij[:, 1]]
    cen = xy.mean(0)
    ang = np.arctan2(xy[:, 1] - cen[1], xy[:, 0] - cen[0])
    o = np.argsort(ang)
    P = np.c_[xy, z][o]; ang = ang[o]
    out = []
    for a in np.linspace(-np.pi, np.pi, n, endpoint=False):
        d = np.abs(np.angle(np.exp(1j * (ang - a))))
        w = d < np.pi / n
        out.append(P[w].mean(0) if w.any() else P[np.argmin(d)])
    return np.array(out)


def dense(L, step=0.1):
    """A polyline with points added so that none are more than `step` apart."""
    out = [L[:1]]
    for a, b in zip(L[:-1], L[1:]):
        k = max(1, int(np.ceil(np.linalg.norm(b - a) / step)))
        out.append(a + (b - a) * (np.arange(1, k + 1) / k)[:, None])
    return np.concatenate(out)


def column(v, t, x, y0, y1, front=None):
    """The points of the slice at x between heights y0 and y1, front-most piece only, ordered upward."""
    # for the crease's column, each piece of the slice is filled in every 0.1 mm, because where triangles are taller than the 0.4 mm
    # window below, the front skin had no point at some heights and a point inside the eye socket won instead (our heads above the lid).
    # The other columns stay as they were when David approved link 1's landmarks.
    P = [dense(L) if front is not None else L for L in chain(slice_plane(v, t, X, x))]
    P = np.concatenate([L[(L[:, 1] >= y0) & (L[:, 1] <= y1) & (L[:, 2] > -40)] for L in P])
    if len(P) == 0: return P
    # keep the front-most point at each height: the skin, not the back of the skull
    out = []
    for y in np.arange(y0, y1, 0.25):
        m = np.abs(P[:, 1] - y) < 0.4
        if m.any(): out.append(P[m][np.argmax(P[m, 2])])
    out = np.array(out)
    # for the columns over the eyes, `front` is the height and depth of the opening's top. Below it, the column ends at the highest place where the
    # skin jumps more than 2 mm backward between two heights: under that jump is skin inside the eye socket, behind the eyeball, seen
    # through the opening. Our skin has a hole at the eye, and without this cut the crease landed in the socket on most of our heads and
    # on a few of KOTOR's (pmha04, n_jedimalek). Higher up, a jump is a real overhang of the brow or the forehead and is kept.
    if front is not None and len(out) > 1:
        ry, rz = front
        jump = [k for k in np.flatnonzero(np.diff(out[:, 2]) > 2.0) if out[k, 1] < ry + 2]
        if jump: out = out[jump[-1] + 1:]
        # KOTOR's skin folds back into its pocket gradually, without a jump, so near the opening a point more than 1 mm behind the
        # opening's top at this column is dropped as well
        out = out[~((out[:, 1] < ry + 2) & (out[:, 2] < rz - 1))]
    return out


def roll_over(C, lo, hi, half=12):
    """The point between heights lo and hi where a column bends most toward the back: where the skin rolls over from facing down into the
    eye socket to facing forward. KOTOR's brows are painted and most are barely modelled, so this roll-over is the brow on the mesh. The bend
    is the change of the column's direction over `half` samples (3 mm) each side."""
    w = [k for k in np.flatnonzero((C[:, 1] >= lo) & (C[:, 1] <= hi)) if half <= k < len(C) - half]
    if not w: return None
    ang = lambda i, j: np.arctan2(C[j, 2] - C[i, 2], C[j, 1] - C[i, 1])
    bend = [ang(k - half, k) - ang(k, k + half) for k in w]
    return w[int(np.argmax(bend))]


def deepest_behind_chord(C, i, j):
    """The point between C[i] and C[j] that lies furthest behind the straight line joining them, seen from the side."""
    a, b = C[i, 1:], C[j, 1:]
    d = b - a; n = np.array([d[1], -d[0]]) / (np.linalg.norm(d) + 1e-9)
    if n[1] > 0: n = -n
    k = i + np.argmax(((C[i:j + 1, 1:] - a) @ n)) if j > i else i
    return k


GRID = np.arange(-6.0, 60.0, 0.25)   # heights of the columns, mm
BEND_HALF = 5.0                       # the bend is read over 5 mm each side


def bend_profile(C, gaps=False):
    """How much a column bends toward the back at each height of GRID (positive convex, negative concave), and its depth there. With
    `gaps`, heights with no point of the column within 0.5 mm are left empty, so that the profile does not bridge the opening with a
    straight line from the lower lid to the upper lid."""
    if len(C) < 10: return np.full(len(GRID), np.nan), np.full(len(GRID), np.nan)
    z = np.interp(GRID, C[:, 1], C[:, 2], left=np.nan, right=np.nan)
    if gaps: z[np.abs(GRID[:, None] - C[None, :, 1]).min(1) > 0.5] = np.nan
    k = int(BEND_HALF / 0.25)
    b = np.full(len(GRID), np.nan)
    for i in range(k, len(GRID) - k):
        a1 = np.arctan2(z[i] - z[i - k], BEND_HALF); a2 = np.arctan2(z[i + k] - z[i], BEND_HALF)
        b[i] = a1 - a2
    return b, z


def opening(c, rim, xm, s):
    """The landmarks on the opening's rim. s is +1 for the head's left, -1 for its right."""
    away = (rim[:, 0] - xm) * s
    return {"eye_centre": c, "rim": rim, "inner_corner": rim[np.argmin(away)], "outer_corner": rim[np.argmax(away)],
            "upper_top": rim[np.argmax(rim[:, 1])], "lower_bottom": rim[np.argmin(rim[:, 1])]}


def upper(v, t, sides, xm, paint=None):
    """The crease and the brow over both eyes. Each is picked at one height for both sides, from the left and right columns' bends added
    together, because KOTOR's heads are close to mirror images and a pick made on one faceted column alone wanders by up to 28 mm between
    the two sides. Each side's point is then taken on its own column at that height.
    - The brow is where the skin rolls over from the eye socket onto the forehead. Above the rim there are often two roll-overs (the lip
      of the opening and the brow ridge, or the brow ridge and a lean of the forehead), and only KOTOR's paint says which is the brow. So
      the brow is the clear convex peak (bend at least 30% of the strongest, from 1 to 25 mm above the rim's top) nearest the painted
      brow's height (`brow_paint.py`, the median of the two sides, or the side nearer the head's other readings when they differ by more
      than 3 mm), within 6 mm. With no peak that near, it is the height of the painted
      brow itself. A column with no painted brow, such as one under hair, takes the most forward peak, a rule that is right on Bastila and
      wrong on foreheads that lean forward over a low ridge.
    - The crease is the most concave height between 1.5 mm above the rim's top and 2 mm under the brow. It is read after the brow, because
      on heads whose brow ridge sits right over the eye (pmha01, n_dodonnah, pfha05) a crease read first caught the groove above the ridge.
      It is read on the column cut at the eye socket (see `column`). Its search started 1 mm below the rim's top at first, for brows that
      overhang the eye as comm_w_m's does, but it then caught the lid's own edge rolling back into the opening (pmha04's inner end)."""
    out = {}
    for key, f in SLICES.items():
        cols = {}
        for name, o in sides.items():
            x = column_x(key, o["inner_corner"][0], o["outer_corner"][0], xm)
            up = o["rim"][o["rim"][:, 1] > o["eye_centre"][1]]
            ru = up[np.argmin(np.abs(up[:, 0] - x))] if len(up) else o["eye_centre"] + [0, 5, 0]
            ry = ru[1]
            C = column(v, t, x, GRID[0], GRID[-1])
            # the brow is read on the whole column, as David saw it in link 1, and the crease on the column cut at the socket
            Cf = column(v, t, x, GRID[0], GRID[-1], front=(ry, ru[2]))
            cols[name] = (C, ry) + bend_profile(C) + bend_profile(Cf, gaps=True) + (Cf,)
        if len(cols) == 0: continue
        B = np.nansum([c[2] for c in cols.values()], 0) / len(cols)
        ry = max(c[1] for c in cols.values())
        if key == "root":
            # no eye lies under this column, so the brow there is searched within 6 mm of the inner column's brow height, on the same
            # brow line, and it has no crease. Searched from the rim, it found the roll-over of the nose's root instead.
            yi = [out[f"brow_front_inner_{n}"][1] for n in cols if f"brow_front_inner_{n}" in out]
            if not yi: continue
            w = np.flatnonzero((GRID > np.mean(yi) - 6) & (GRID < np.mean(yi) + 6) & np.isfinite(B))
            if not len(w): continue
            br = w[np.argmax(B[w])]
            for name, (C, _, b, z, *_) in cols.items():
                if np.isfinite(z[br]): out[f"brow_front_root_{name}"] = np.array([C[0, 0], GRID[br], z[br]])
                out[f"column_root_{name}"] = C
            continue
        # on our heads the upper lid rolls sharply into the hole at the eye, and that roll-over beat the brow on pmha04, n_daraalah,
        # Bastila and Carth, so our brow is searched from 4 mm above the opening's top
        w = np.flatnonzero((GRID > ry + (4 if OURS else 1)) & (GRID < ry + 25) & np.isfinite(B))
        if not len(w): continue
        Z = np.nanmean([c[3] for c in cols.values()], 0)
        peaks = [k for k in w if B[k] >= B[max(k - 1, 0)] and B[k] >= B[min(k + 1, len(B) - 1)] and B[k] > 0.3 * np.nanmax(B[w])]
        painted = [paint[f"{key}_{n}"]["centre"] for n in cols if paint and f"{key}_{n}" in paint]
        if painted:
            # the roll-over nearest the painted brow's height, taken as the median over the two sides
            yp = float(np.median(painted))
            if len(painted) == 2 and abs(painted[0] - painted[1]) > 3:
                # the two sides disagree, as when one side reads a painted hairline (n_dodonnah) or a wrinkle: take the side nearer the
                # median of every painted reading of the head
                allp = np.median([o["centre"] for o in paint.values()])
                yp = min(painted, key=lambda y: abs(y - allp))
            near = [k for k in peaks if abs(GRID[k] - yp) < 6]
            br = min(near, key=lambda k: abs(GRID[k] - yp)) if near else w[np.argmin(np.abs(GRID[w] - yp))]
            out[f"brow_paint_{key}"] = yp
        else:
            br = w[np.argmax(B[w])] if OURS or not peaks else max(peaks, key=lambda k: Z[k])
        Bc = np.nansum([c[4] for c in cols.values()], 0) / len(cols)
        w = np.flatnonzero((GRID > ry + 1.5) & (GRID < GRID[br] - 2) & np.isfinite(Bc) & (Bc != 0))
        cr = w[np.argmin(Bc[w])] if len(w) else None
        for name, (C, _, b, z, bc, zc, Cf) in cols.items():
            x = C[0, 0] if len(C) else np.nan
            if cr is not None and np.isfinite(zc[cr]): out[f"crease_{key}_{name}"] = np.array([x, GRID[cr], zc[cr]])
            out[f"column_front_{key}_{name}"] = Cf
            if np.isfinite(z[br]): out[f"brow_front_{key}_{name}"] = np.array([x, GRID[br], z[br]])
            out[f"column_{key}_{name}"] = C
    # the slope from the inner corner to the nose, seen from the side: the level slice through the inner corner, from the corner to the
    # head's middle, and the angle of the straight line from the corner to the middle line's point on it (positive when the nose stands
    # in front of the corner). David asked for it on 2026-11-24.
    for name, o in sides.items():
        s = 1 if name == "left" else -1
        ic = o["inner_corner"]
        L = chain(slice_plane(v, t, Y, ic[1]))
        if not L: continue
        P = np.concatenate(L)
        P = P[((P[:, 0] - xm) * s >= -0.5) & ((P[:, 0] - xm) * s <= (ic[0] - xm) * s) & (P[:, 2] > ic[2] - 15)]
        if len(P) < 5: continue
        xs = np.arange(0, (ic[0] - xm) * s, 0.5)
        line = []
        for d in xs:
            m = np.abs((P[:, 0] - xm) * s - d) < 0.4
            if m.any(): line.append(P[m][np.argmax(P[m, 2])])
        if len(line) < 3: continue
        line = np.array(line)
        mid = line[0]
        out[f"inner_to_nose_{name}"] = line
        out[f"inner_slope_{name}"] = float(np.degrees(np.arctan2(mid[2] - ic[2], abs(ic[0] - mid[0]))))
    # the temple's edge: on the level slice through the middle of the brow, going out from the outer corner, the first point where the
    # skin faces more than 50 degrees to the side
    for name, o in sides.items():
        s = 1 if name == "left" else -1
        if f"brow_front_mid_{name}" not in out: continue
        yb, xo = out[f"brow_front_mid_{name}"][1], o["outer_corner"][0]
        L = np.concatenate(chain(slice_plane(v, t, Y, yb)))
        L = L[((L[:, 0] - xm) * s > (xo - xm) * s - 5) & (L[:, 2] > o["eye_centre"][2] - 40)]
        L = L[np.argsort((L[:, 0] - xm) * s)]
        for k in range(1, len(L)):
            dx, dz = (L[k, 0] - L[k - 1, 0]) * s, L[k, 2] - L[k - 1, 2]
            if np.hypot(dx, dz) < 0.2: continue
            if np.degrees(np.arctan2(-dz, dx)) > 50:
                out[f"temple_edge_{name}"] = L[k]; break
    return out


PAINT = None


def our_balls(name, k0):
    """With JAW_OURS: our two eyeballs as (centre, radius) and their triangles, in the head frame, from viewer 2's dump. Viewer 2 builds
    both eyeballs as one mesh of 1,680 vertices, so it is split at the head's middle and a sphere is fitted to each half. The dumps hold
    our lid pieces too, and those are left out, so the opening is the bare one."""
    d = json.load(open(f"{OURS}/{name}.json"))
    m = next(m for m in d["ours"] if m["visible"] and m["count"] == 1680)
    p = frame(name, k0)(np.array(m["pos"]).reshape(-1, 3))
    tri = p[np.array(m["index"], int).reshape(-1, 3)]
    out = []
    for s in (1, -1):
        q = p[p[:, 0] * s > 0]
        a, *_ = np.linalg.lstsq(np.c_[2 * q, np.ones(len(q))], (q ** 2).sum(1), rcond=None)
        out.append((a[:3], float(np.sqrt(a[3] + a[:3] @ a[:3])), tri[tri[:, :, 0].mean(1) * s > 0]))
    return out


def head(name, S):
    v, t = load(name, f"{S}/k0", f"{S}/k2all")
    if OURS:
        B = our_balls(name, f"{S}/k0")
        xm = (B[0][0][0] + B[1][0][0]) / 2
        J = {"mirror_x": xm}
        sides = {}
        for c, r, ball in B:
            s = 1 if c[0] > xm else -1
            side_name = "left" if s > 0 else "right"
            J[f"eye_radius_{side_name}"] = r
            rl = rim(v, t, ball, c)
            if rl is None: J["missing"] = J.get("missing", []) + [f"rim_{side_name}"]; continue
            sides[side_name] = opening(c, rl, xm, s)
            for k, p in sides[side_name].items(): J[f"{k}_{side_name}"] = p
        return finish(name, v, t, xm, sides, J)
    xm = mirror_x(name, f"{S}/k0")
    E = eyes(name, f"{S}/k0")
    v0, t0 = obj(f"{S}/k0/{name}_kotor.obj")
    J = {"mirror_x": xm}
    f = frame(name, f"{S}/k0")
    balls, kept = [], []
    for e in KE[name]:
        raw = np.array(e["ball"])
        # mod_kenobi's eyeballs hold a vertex near the centre, which is not the ball's front, so triangles off the sphere are dropped
        rr = np.linalg.norm(raw - np.array(e["centre"]), axis=2) / e["radius"]
        ok = ((rr > 0.8) & (rr < 1.2)).all(1)
        balls.append(f(raw[ok].reshape(-1, 3)).reshape(-1, 3, 3)); kept.append(ok.mean())
    mirror = lambda p: p * [-1, 1, 1] + [2 * xm, 0, 0]
    sides = {}
    for i, (c, r) in enumerate(E):
        s = 1 if c[0] > xm else -1
        side_name = "left" if s > 0 else "right"
        ball = balls[i]
        # pfhc02's left eyeball is misshapen (its vertices lie 0.65 to 1.67 radii from the fitted centre), so when fewer than three
        # quarters of a ball's triangles lie on its sphere, the other eye's ball is mirrored in its place
        if kept[i] < 0.75 and kept[1 - i] >= 0.75:
            c, r = mirror(E[1 - i][0]), E[1 - i][1]
            ball = mirror(balls[1 - i].reshape(-1, 3)).reshape(-1, 3, 3)
            J[f"eye_mirrored_{side_name}"] = True
        J[f"eye_radius_{side_name}"] = r
        rl = rim(v0, t0, ball, c)
        if rl is None: J["missing"] = J.get("missing", []) + [f"rim_{side_name}"]; continue
        sides[side_name] = opening(c, rl, xm, s)
        for k, p in sides[side_name].items(): J[f"{k}_{side_name}"] = p
    return finish(name, v, t, xm, sides, J)


def finish(name, v, t, xm, sides, J):
    # our heads have no painted brows, and KOTOR's painted brow of the same head would pull our brow toward KOTOR's height (with no ridge
    # within 6 mm, it was copied outright), so our brow is the strongest roll-over of our own smooth skin
    P = PAINT.get(name) if PAINT and not OURS else None
    J.update(upper(v, t, sides, xm, P))
    C = column(v, t, xm + 0.013, -15, 95)
    if len(C):
        y = C[:, 1]
        # the nasion first, as the deepest point of the middle line between 12 mm below and 20 mm above the eye line, then the glabella as
        # the roll-over above it.
        w = np.flatnonzero((y > -12) & (y < 20))
        n = w[np.argmin(C[w, 2])]
        # the glabella sits between the brows, so its search stops 8 mm above the inner brow's height; without that limit it climbed
        # onto the forehead on n_jedimalek, mod_meetra, n_hussef and old_w_m
        top = np.mean([J[k][1] for k in ("brow_front_inner_left", "brow_front_inner_right") if k in J] or [27.0]) + 8
        g = roll_over(C, C[n, 1] + 1, top, half=20)
        J["nasion"] = C[n]
        if g is not None: J["glabella"] = C[g]
        J["forehead_top"] = C[-1]
        J["column_middle"] = C
    return J


def plain(o):
    if isinstance(o, np.ndarray): return np.round(o, 3).tolist()
    if isinstance(o, dict): return {k: plain(v) for k, v in o.items()}
    if isinstance(o, (np.floating,)): return float(o)
    return o


if __name__ == "__main__":
    S = sys.argv[1]
    # the painted brows of `brow_paint.py`, when they exist: the first run of this script writes the rims that brow_paint reads
    if os.path.exists(f"{S}/paint.json"): PAINT = json.load(open(f"{S}/paint.json"))
    heads = sys.argv[2:] or [h for h in names() if os.path.exists(f"{S}/k1all/{h}_kotor.obj")]
    out = {}
    path = f"{S}/lm.json"
    if os.path.exists(path): out = json.load(open(path))
    for h in heads:
        out[h] = plain(head(h, S))
        print(h, "missing:", out[h].get("missing", []), flush=True)
    json.dump(out, open(path, "w"))

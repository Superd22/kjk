"""MakeHuman sliders alone, from scratch: each head is its sex's base plus MakeHuman's own slider movements, and nothing else.

The first version of the test (solve.py) read each slider's movement through viewer 2's kit, so every movement carried the kit's steps:
the smoothing of the movement, the nose's mirroring, the eye curve, the throat construction, the neck pin, the fairing of the line
between the lips and the rounding of the chin. It also kept today's eye values. Here a slider's movement is read straight from its slider
file (the mix of the set's fields at +1 and at -1), so a head is exactly start + sum of value times movement. Nothing runs after it.

The sliders are every MakeHuman slider viewer 2 loads (the features whose name starts with "mh_", the mouth's mhnfi set and the nose's 21
sliders of group "makehuman"), including the 20 eye sliders viewer 2 hides. The ears' sliders and "Jaw drop" are left out. The nose's
file may also hold sliders of group "base", which head_sliders' base_build adds to its copy of the file ("Nose tip roundness"). A slider
that names its own "ridge" is held toward 0 by that ridge instead of RIDGE.

The target is KOTOR's surface (skull_measure.kotor_surface), point to plane, on all the skin but the ears' flaps and the hidden insides,
solved by head_sliders' sex_base_solve. KOTOR paints its eye openings instead of modelling them, so the eyes get point targets too:
the 8 vertices that hold each eyeball, and the 28 vertices of each opening's edge, pulled to KOTOR's painted outline. head_sliders'
base_build makes them (base_build/eyes.rs) and writes them into the start set as eye_targets.json.

Usage: python -I scratch.py <work dir> <sets dir> <start set> <out set>
The start set holds start_m.bin, start_f.bin and eye_targets.json (head_sliders' base_build). Writes <sets dir>/<out set>/: each
head's build (<head>.bin, 4,750 float32 positions in metres, the kit's frame), values.json, log.json and report.json, which the test
page's ?fit= reads. Two passes: the second starts from the first's values with a tighter match distance."""
import json, os, shutil, subprocess, sys
import numpy as np
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from skull_lib import *
from skull_measure import kotor_surface
from skull_solve_masks import FLAPS
from sexbase_prep import sexes

RIDGE = float(os.environ.get("RIDGE", "3"))
HOLD_W = float(os.environ.get("HOLD_W", "0.005"))
FILL_W = float(os.environ.get("FILL_W", "0.2"))
LM_W = float(os.environ.get("LM_W", "3"))
BEND_W = float(os.environ.get("BEND_W", "0"))
EYE_RIDGE = float(os.environ.get("EYE_RIDGE", "0.01"))
CRUMPLE_W = float(os.environ.get("CRUMPLE_W", "300"))
CRUMPLE_MM = float(os.environ.get("CRUMPLE_MM", "28"))
BAG_W = int(os.environ.get("BAG_W", "1"))
BAG_MM = (float(os.environ.get("BAG_FROM", "1.5")), float(os.environ.get("BAG_MM", "14")))
EYE_FACING = float(os.environ.get("EYE_FACING", "0.5"))
# the hold on a bulge a few mm wide under the lower lids (reading 141): each vertex of bag_zone against the skin within BROAD_MM of it
BROAD_W = float(os.environ.get("BROAD_W", "1000"))
BROAD_MM = float(os.environ.get("BROAD_MM", "5"))
# the sliders that hold, by the start of their key ("mh_eyes:,eyeball:"); empty holds every slider
BROAD_COLS = [k for k in os.environ.get("BROAD_COLS", "").split(",") if k]
# a solved set to start from (its values.json), and the sliders the solve may change, by the start of their key; the other sliders keep
# the start set's values. Without START every slider starts at 0 and may change.
# skin kept out of the eyeballs: a vertex that comes within CLEAR_MM of an eyeball is pulled out to twice that outside it, weighted
# CLEAR_W against the mean squared gap (0 turns it off)
CLEAR_W = float(os.environ.get("CLEAR_W", "0"))
CLEAR_MM = float(os.environ.get("CLEAR_MM", "0.3"))
START = os.environ.get("START", "")
FREE = [k for k in os.environ.get("FREE", "").split(",") if k]
ITER = int(os.environ.get("ITER", "6"))
RANGE = float(os.environ.get("RANGE", "1"))
EYE_RANGE = float(os.environ.get("EYE_RANGE", "1.5"))
SLIDERS = os.environ.get("SLIDER_DATA", os.path.join(DATA, "sliders/web"))
FILES = ["mh/sliders_mh_brow.json", "mh/sliders_mh_cheeks.json", "mh/sliders_mh_chin.json", "mh/sliders_mh_neck.json", "mh/sliders_mh_asym.json",
         "mh/sliders_mh_eyes.json", "mh/sliders_mh_head.json", "mouth/sliders_mhnfi.json", "nose/sliders_nb2.json",
         "eyes/sliders_eyeball.json"]
KEYS = {"mh/sliders_mh_brow.json": "mh_brow", "mh/sliders_mh_cheeks.json": "mh_cheeks", "mh/sliders_mh_chin.json": "mh_chin",
        "mh/sliders_mh_neck.json": "mh_neck", "mh/sliders_mh_asym.json": "mh_asym", "mh/sliders_mh_eyes.json": "mh_eyes", "eyes/sliders_eyeball.json": "eyeball",
        "mh/sliders_mh_head.json": "mh_head", "mouth/sliders_mhnfi.json": "mh_mouth", "nose/sliders_nb2.json": "nose"}
# the eye opening's own sliders (head_sliders base_build, opening.rs). When the start set has them, they replace MakeHuman's lid-shaping
# eye sliders, and of MakeHuman's eye sliders only the eye's place and size stay.
OPENING = "eyes/sliders_eye_opening.json"
EYEBALL = "eyes/sliders_eyeball.json"
KEYS[OPENING] = "eye_open"
MH_EYES_KEPT = ("Position (down / up)", "Position (in / out)", "Size (")
LIDS = os.path.join(DATA, "lids/lid_edges.json")
LIPS_KOTOR = os.path.join(DATA, "makehuman_test/mouth/values/lips_kotor.json")
MOUTH_INSIDE = os.environ.get("MOUTH_INSIDE", "drop")
LOW = 14.0
SMOOTH_TARGET = int(os.environ.get("SMOOTH_TARGET", "0"))


def smoothed(v, t, rounds):
    """KOTOR's raw surface without its flat facets and hard edges: each triangle split in four twice, then `rounds` steps of Taubin
    smoothing (a step toward the mean of the neighbours, then a slightly larger step back), which takes the creases out without
    shrinking the surface. The vertices on an open edge stay put."""
    for _ in range(2):
        edges = {}
        nv = [*v]
        def mid(a, b):
            k = (min(a, b), max(a, b))
            if k not in edges:
                edges[k] = len(nv)
                nv.append((v[a] + v[b]) / 2)
            return edges[k]
        nt = []
        for a, b, c in t:
            ab, bc, ca = mid(a, b), mid(b, c), mid(c, a)
            nt += [(a, ab, ca), (ab, b, bc), (ca, bc, c), (ab, bc, ca)]
        v, t = np.array(nv), np.array(nt)
    e = np.sort(np.concatenate([t[:, [0, 1]], t[:, [1, 2]], t[:, [2, 0]]]), 1)
    u, n = np.unique(e, axis=0, return_counts=True)
    fixed = np.zeros(len(v), bool)
    fixed[u[n == 1].ravel()] = True
    deg = np.bincount(u.ravel(), minlength=len(v)).astype(float)
    for _ in range(rounds):
        for lam in (0.5, -0.53):
            m = np.zeros_like(v)
            np.add.at(m, u[:, 0], v[u[:, 1]])
            np.add.at(m, u[:, 1], v[u[:, 0]])
            d = m / np.maximum(deg, 1)[:, None] - v
            d[fixed] = 0
            v = v + lam * d
    return v, t


def mouth_inside(h, v, t):
    """The triangles of KOTOR's raw mesh that lie inside its mouth: in the box round its line between the lips (2 mm past each corner,
    14 mm under and 5 mm over the line), and more than 1 mm behind the front-most surface seen straight from the front. On most heads
    the slit between KOTOR's lips runs 10 to 15 mm deep. Its floor faces up and back, and the underside of the upper lip faces down,
    so a lower lip that starts behind KOTOR's is matched onto them and pulled up behind the upper lip."""
    lk = json.load(open(need(LIPS_KOTOR))).get(h)
    if not lk or "columns" not in lk:
        return np.zeros(len(t), bool)
    ly = lk["anchor"][1]
    half = max(lk["halves"]) + 2.0
    px = 0.25
    xs = np.arange(-half, half, px)
    ys = np.arange(ly - LOW, ly + 5.0, px)
    zb = np.full((len(ys), len(xs)), -np.inf)
    for tri in t:
        p = v[tri]
        x0, x1 = p[:, 0].min(), p[:, 0].max()
        y0, y1 = p[:, 1].min(), p[:, 1].max()
        i = (xs >= x0) & (xs <= x1)
        j = (ys >= y0) & (ys <= y1)
        if not i.any() or not j.any():
            continue
        X, Y = np.meshgrid(xs[i], ys[j])
        a, b, c = p
        den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1])
        if abs(den) < 1e-12:
            continue
        w0 = ((b[1] - c[1]) * (X - c[0]) + (c[0] - b[0]) * (Y - c[1])) / den
        w1 = ((c[1] - a[1]) * (X - c[0]) + (a[0] - c[0]) * (Y - c[1])) / den
        w2 = 1 - w0 - w1
        m = (w0 >= 0) & (w1 >= 0) & (w2 >= 0)
        z = np.where(m, w0 * a[2] + w1 * b[2] + w2 * c[2], -np.inf)
        sub = zb[np.ix_(j, i)]
        zb[np.ix_(j, i)] = np.maximum(sub, z)
    c = v[t].mean(1)
    ix = np.clip(np.round((c[:, 0] + half) / px).astype(int), 0, len(xs) - 1)
    iy = np.clip(np.round((c[:, 1] - ly + LOW) / px).astype(int), 0, len(ys) - 1)
    inbox = (np.abs(c[:, 0]) < half) & (c[:, 1] > ly - LOW) & (c[:, 1] < ly + 5.0)
    return inbox & (c[:, 2] < zb[iy, ix] - 1.0)


def movement(d, s, value):
    """A slider's movement at `value` (+1 or -1) on the 4,750 vertices, in metres, as head_sliders' SliderSet.unsmoothed gives it."""
    out = np.zeros((VC, 3))
    if not s["keys"]:
        v = np.array(s["vertices"], np.int64)
        out[v] = value * np.array(s["moves"], np.float64).reshape(-1, 3)
        return out
    k = s["keys"]
    hit = [key for key in k if key["value"] == value]
    if not hit:
        return None
    for f, w in zip(hit[0]["fields"], hit[0]["weights"]):
        fd = d["fields"][f]
        out[np.array(fd["vertices"], np.int64)] += w * np.array(fd["moves"], np.float64).reshape(-1, 3)
    return out


def sliders(data, own=None):
    """The sliders, each file read from `own` (the start set's sliders/, as base_build writes the files whose movements it changed
    at the mouth corners) when it is there, and from `data` otherwise."""
    out = []
    opening = bool(own) and os.path.exists(os.path.join(own, OPENING))
    # the eyeball is computed from the opening (head_eyes' ellipsoid) on bases that have the opening's sliders but no eyeball file of
    # their own, so the eyeball's sliders are not solved
    ellipsoid = opening and not os.path.exists(os.path.join(own, EYEBALL))
    for f in [f for f in FILES if not (ellipsoid and f == EYEBALL)] + ([OPENING] if opening else []):
        path = os.path.join(own, f) if own and os.path.exists(os.path.join(own, f)) else os.path.join(data, f)
        d = json.load(open(need(path)))
        for s in d["sliders"]:
            if f.startswith("nose/") and s.get("group") not in ("makehuman", "base"):
                continue
            if s.get("fixed") or s["kind"] != "shape" or (KEYS[f] == "mh_chin" and s["name"] == "Jaw drop"):
                continue
            if opening and KEYS[f] == "mh_eyes" and not s["name"].startswith(MH_EYES_KEPT):
                continue
            up, dn = movement(d, s, 1.0), movement(d, s, -1.0)
            r = EYE_RANGE if KEYS[f] == "mh_eyes" else RANGE
            out.append({"key": f"{KEYS[f]}:{s['name']}", "low": r * s["low"], "high": r * s["high"], "up": up, "dn": dn,
                        "ridge": s.get("ridge", EYE_RIDGE if KEYS[f] == "mh_eyes" else RIDGE)})
    return out


def crumple_mask():
    """The merged skin vertices within CRUMPLE_MM of either eyeball's centre on the shared base, less the openings' own edges: the zone
    where the solve counts the crumple of each head's change (sex_base_solve's `crumple.u8`, reading 137's zone)."""
    lids = json.load(open(need(LIDS)))["eyes"]
    b = LOCAL(base())
    mask = np.zeros(N0, bool)
    for ed in lids.values():
        c = b[np.array(ed["eyeball_centre_vertices"])].mean(0)
        mask |= np.linalg.norm(b[first] - c, axis=1) < CRUMPLE_MM
    for ed in lids.values():
        mask[group[np.array(ed["edge"])]] = False
    return mask


def bag_zone():
    """The merged skin vertices below either opening's lower lid, as reading 139 reads them: from BAG_MM[0] to BAG_MM[1] mm from the
    nearest vertex of the lower lid's edge on the shared base, lower than that vertex, in front of the eyeball's centre, and no more
    than 2 mm past the opening's ends. The solve counts their crumple BAG_W times, so it keeps bags from forming under the eyes."""
    lids = json.load(open(need(LIDS)))["eyes"]
    b = LOCAL(base())
    q = b[first]
    zone = np.zeros(N0, bool)
    for ed in lids.values():
        c = b[np.array(ed["eyeball_centre_vertices"])].mean(0)
        low = b[np.array([v for v, l in zip(ed["edge"], ed["lid"]) if l == "lower"])]
        d = np.linalg.norm(q[:, None] - low[None], axis=2)
        k = d.argmin(1)
        zone |= (d.min(1) > BAG_MM[0]) & (d.min(1) < BAG_MM[1]) & (q[:, 1] < low[k, 1]) & (q[:, 2] > c[2])
        zone &= ~((np.abs(q[:, 0] - c[0]) < 40) & ((q[:, 0] < low[:, 0].min() - 2) | (q[:, 0] > low[:, 0].max() + 2)))
    return zone


def eye_targets(sets, start_set, h):
    """The eye's point targets of head h: (vertex of the 4,750, target point in the kit's frame in metres, weight). head_sliders'
    base_build writes them for every head into the start set (eye_targets.json), with the eye step that uses them. The targets of the
    skin round the outer corners carry their weight as a fifth number; the others weigh 1."""
    return [(int(e[0]), np.array(e[1:4]), e[4] if len(e) > 4 else 1.0) for e in json.load(open(need(os.path.join(sets, start_set, "eye_targets.json"))))[h]]


if __name__ == "__main__":
    work, sets, start_set, out_set = sys.argv[1:5]
    os.makedirs(work, exist_ok=True)
    names = [h for h in heads() if not os.environ.get("HEADS") or h in os.environ["HEADS"].split(",")]
    sex = sexes()
    start = {k: f32(os.path.join(sets, start_set, f"start_{k}.bin")).astype(np.float64) for k in "mf"}
    sl = sliders(SLIDERS, os.path.join(sets, start_set, "sliders"))
    # the columns: a slider whose two sides differ is two columns, of which only one may be non-zero
    cols, lo, hi, owner, side, ridge = [], [], [], [], [], []
    for i, s in enumerate(sl):
        up, dn = s["up"], s["dn"]
        # only an exact mirror shares one column: viewer 2 builds a negative value from the real downward movement
        if dn is not None and np.array_equal(up, -dn):
            dn = None
        if dn is None:
            cols.append(up); lo.append(s["low"]); hi.append(s["high"]); owner.append(i); side.append(0); ridge.append(s["ridge"])
        else:
            cols.append(up); lo.append(0.0); hi.append(max(s["high"], 0.0)); owner.append(i); side.append(1)
            cols.append(dn); lo.append(0.0); hi.append(max(-s["low"], 0.0)); owner.append(i); side.append(-1)
            ridge += [s["ridge"], s["ridge"]]
    M = np.stack(cols, -1)  # (4750, 3, c), metres in the kit's frame
    c = M.shape[-1]
    A = np.einsum("nac,ba->nbc", M[first], FR) * FSC  # the movements of the merged vertices in the head frame (mm)
    print(f"{len(sl)} sliders in {c} columns, {len(names)} heads", flush=True)
    hid = u8("hidden").astype(bool)
    skin = u8("skin").astype(bool)[first] & ~hid
    for ring, inner in FLAPS:
        skin[inner] = False
    T = merged_tris()
    kv_all = {h: kotor_surface(h) for h in names}
    if MOUTH_INSIDE == "drop":
        for h in names:
            v, t_, fl = kv_all[h]
            if fl is None:
                kv_all[h] = (v, t_[~mouth_inside(h, v, t_)], fl)
    if SMOOTH_TARGET:
        for h in names:
            v, t_, fl = kv_all[h]
            if fl is None:
                kv_all[h] = (*smoothed(v, t_, SMOOTH_TARGET), None)
    lms = {h: eye_targets(sets, start_set, h) for h in names}
    # the solve shares lm_w among a head's targets by weight, so the corner's targets would take some of the edge's pull: lm_w grows
    # by the corner's share, which is the same on every head
    lm_w = LM_W * max(sum(w for _, _, w in lms[h]) / sum(1 for *_, w in lms[h] if w == 1.0) for h in names) if names else LM_W
    x = {h: np.zeros(c) for h in names}
    if START:
        sv = json.load(open(need(os.path.join(sets, START, "values.json"))))["values"]
        for h in names:
            for k, (i, sd) in enumerate(zip(owner, side)):
                val = sv[h].get(sl[i]["key"], 0.0)
                x[h][k] = val if sd == 0 else (abs(val) if sd * val > 0 else 0.0)
    free = np.array([not FREE or any(sl[i]["key"].startswith(k) for k in FREE) for i in owner])
    log = []
    for pas, match in enumerate((20.0, 12.0)):
        B = os.path.join(work, f"bundle{pas}")
        os.makedirs(B, exist_ok=True)
        put = lambda name, a, t: np.ascontiguousarray(a, dtype=t).tofile(os.path.join(B, name))
        put("A.f64", A.reshape(-1, c), "<f8")
        put("lo.f64", lo, "<f8"); put("hi.f64", hi, "<f8"); put("ridge.f64", ridge, "<f8")
        if FREE:
            # the solver keeps these columns at each head's start value
            put("fixed.u8", ~free, "u1")
        if CRUMPLE_W > 0:
            m = (crumple_mask() & skin).astype(np.uint8)
            m[(m > 0) & bag_zone()] = BAG_W
            put("crumple.u8", m, "u1")
        if BROAD_W > 0:
            q = LOCAL(base())[first]
            zone = np.where(bag_zone() & skin)[0]
            out = []
            for i in zone:
                near = np.where(skin & (np.linalg.norm(q - q[i], axis=1) < BROAD_MM))[0]
                near = near[near != i]
                if len(near) >= 3:
                    out += [i, len(near), *near]
            put("broad.u32", out, "<u4")
            if BROAD_COLS:
                put("broad_cols.u8", [any(sl[i]["key"].startswith(k) for k in BROAD_COLS) for i in owner], "u1")
        if CLEAR_W > 0:
            lids = json.load(open(need(LIDS)))["eyes"]
            q = LOCAL(base())[first]
            rings = [group[np.array(lids[k]["eyeball_centre_vertices"])] for k in ("L", "R")]
            held = {group[v] for h in names for v, _, _ in lms[h]}
            near = [i for i in np.where(skin)[0] if i not in held and min(np.linalg.norm(q[i] - q[r].mean(0)) for r in rings) < 22]
            put("clear.u32", [*rings[0], *rings[1], *near], "<u4")
        put("owner.u32", owner, "<u4"); put("side.i32", side, "<i4")
        put("skin.u8", skin, "u1"); put("tris.u32", T, "<u4"); put("fadepin.f64", np.zeros(N0), "<f8")
        put("nb_ptr.u32", np.zeros(N0 + 1), "<u4"); put("nb.u32", np.zeros(0), "<u4")
        hm, x0s, xs, kvs, kts, kfs, lm, lmn = [], [], [], [], [], [], [], []
        for h in names:
            v, t_, fl = kv_all[h]
            hm.append({"name": h, "kv": len(v), "kt": len(t_)})
            x0s.append(x[h])
            xs.append(LOCAL(start[sex[h]][first]) + A @ x[h])
            kvs.append(v); kts.append(t_); kfs.append(fl if fl is not None else np.zeros(len(v), bool))
            for vtx, p, w in lms[h]:
                lm.append([group[vtx], *LOCAL(p[None])[0], w])
            lmn.append(len(lms[h]))
        put("x0.f64", np.concatenate(x0s), "<f8"); put("today.f64", np.concatenate(xs), "<f8")
        put("sexmove.f64", np.zeros((len(names) * N0, 3)), "<f8"); put("eyes.f64", np.zeros((2 * len(names), 3)), "<f8")
        put("kv.f64", np.concatenate(kvs), "<f8"); put("kt.u32", np.concatenate(kts), "<u4"); put("kfill.u8", np.concatenate(kfs), "u1")
        put("lm.f64", np.array(lm), "<f8"); put("lm_n.u32", lmn, "<u4")
        # eye_mm 0: the skin round the eyes is fitted like the rest, and no part of the head is left to a construction
        json.dump({"n0": N0, "cols": c, "rounds": 1, "iter": ITER, "fill_w": FILL_W, "match_mm": match, "eye_mm": -1.0, "lm_w": lm_w, "bend_w": BEND_W,
                   "crumple_w": CRUMPLE_W, "broad_w": BROAD_W, "clear_w": CLEAR_W, "clear_mm": CLEAR_MM, "eye_facing": EYE_FACING, "smooth": 0, "hold_w": HOLD_W, "step": 0.7, "heads": hm}, open(os.path.join(B, "meta.json"), "w"))
        REPO = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../../.."))
        subprocess.run([need(os.environ.get("SOLVER") or os.path.join(REPO, "target/release/sex_base_solve")), B], check=True)
        dx = np.fromfile(os.path.join(B, "dx.f64"), "<f8").reshape(len(names), c)
        for h, d in zip(names, dx):
            x[h] = x[h] + d
        log.append(json.load(open(os.path.join(B, "log.json"))))
        shutil.rmtree(B)
    out = os.path.join(sets, out_set)
    os.makedirs(out, exist_ok=True)
    vals, bound = {}, 0
    for h in names:
        v = {}
        for k, (i, sd) in enumerate(zip(owner, side)):
            key = sl[i]["key"]
            v[key] = v.get(key, 0.0) + (x[h][k] if sd == 0 else sd * x[h][k])
            bound += abs(x[h][k] - (hi[k] if x[h][k] > 0 else lo[k])) < 1e-6 and abs(x[h][k]) > 1e-6
        # the head is built from the values it is written with, as viewer 2 builds it: a slider with two sides whose two columns both
        # kept a value gives only their sum, on the side of its sign
        xv = np.zeros(c)
        for k, (i, sd) in enumerate(zip(owner, side)):
            val = v[sl[i]["key"]]
            xv[k] = val if sd == 0 else (abs(val) if sd * val > 0 else 0.0)
        p = start[sex[h]] + M @ xv
        p.astype(np.float32).tofile(os.path.join(out, f"{h}.bin"))
        vals[h] = v
    json.dump({"start": start_set, **({"from": START, "free": FREE} if START else {}), "sex": {h: sex[h] for h in names}, "values": vals,
               "solve": {"ridge": RIDGE, "eye_ridge": EYE_RIDGE, "hold_w": HOLD_W, "lm_w": LM_W, "bend_w": BEND_W, "crumple_w": CRUMPLE_W, "crumple_mm": CRUMPLE_MM, "bag_w": BAG_W, "bag_mm": BAG_MM, "broad_w": BROAD_W, "broad_mm": BROAD_MM, **({"broad_cols": BROAD_COLS} if BROAD_COLS else {}), **({"clear_w": CLEAR_W, "clear_mm": CLEAR_MM} if CLEAR_W > 0 else {}), "eye_facing": EYE_FACING, "eye_range": EYE_RANGE, "iter": ITER}}, open(os.path.join(out, "values.json"), "w"))
    json.dump(log, open(os.path.join(out, "log.json"), "w"))
    last = log[-1][-1]
    json.dump({"heads": [{"head": h, "gap_mm": last["gap"][h], "eye_mm": last["lm"][h]} for h in names]}, open(os.path.join(out, "report.json"), "w"), indent=0)
    print(f"wrote {out}; {bound} values at an end of their range over {len(names)} heads")

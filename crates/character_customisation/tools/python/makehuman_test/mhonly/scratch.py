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
BAG_MM = (1.5, float(os.environ.get("BAG_MM", "14")))
EYE_FACING = float(os.environ.get("EYE_FACING", "0.5"))
ITER = int(os.environ.get("ITER", "6"))
RANGE = float(os.environ.get("RANGE", "1"))
EYE_RANGE = float(os.environ.get("EYE_RANGE", str(RANGE)))
# the eyeball size slider's range, as the shares it may shrink and grow each eyeball by ("0.35,0.7"), or empty for no such slider
EYEBALL = [float(v) for v in os.environ["EYEBALL"].split(",")] if os.environ.get("EYEBALL") else None
# skin kept outside the eyeball: (margin mm, weight, extra passes[, how far behind the eyeball's centre the skin counts, as a share of
# its radius]), or empty for none
OUTSIDE = [float(v) for v in os.environ["OUTSIDE"].split(",")] if os.environ.get("OUTSIDE") else None
EYEBALL_FALL = [float(v) for v in os.environ.get("EYEBALL_FALL", "1.1,1.8").split(",")]
SLIDERS = os.environ.get("SLIDER_DATA", os.path.join(DATA, "sliders/web"))
FILES = ["mh/sliders_mh_brow.json", "mh/sliders_mh_cheeks.json", "mh/sliders_mh_chin.json", "mh/sliders_mh_neck.json", "mh/sliders_mh_asym.json",
         "mh/sliders_mh_eyes.json", "mh/sliders_mh_head.json", "mouth/sliders_mhnfi.json", "nose/sliders_nb2.json"]
KEYS = {"mh/sliders_mh_brow.json": "mh_brow", "mh/sliders_mh_cheeks.json": "mh_cheeks", "mh/sliders_mh_chin.json": "mh_chin",
        "mh/sliders_mh_neck.json": "mh_neck", "mh/sliders_mh_asym.json": "mh_asym", "mh/sliders_mh_eyes.json": "mh_eyes",
        "mh/sliders_mh_head.json": "mh_head", "mouth/sliders_mhnfi.json": "mh_mouth", "nose/sliders_nb2.json": "nose"}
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
    for f in FILES:
        path = os.path.join(own, f) if own and os.path.exists(os.path.join(own, f)) else os.path.join(data, f)
        d = json.load(open(need(path)))
        for s in d["sliders"]:
            if f.startswith("nose/") and s.get("group") not in ("makehuman", "base"):
                continue
            if s.get("fixed") or s["kind"] != "shape" or (KEYS[f] == "mh_chin" and s["name"] == "Jaw drop"):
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


def outside_targets(p, outer):
    """Point targets that push the skin found inside an eyeball back out to it, on head p (4,750 positions, the kit's frame): (merged
    vertex, target in the head frame, mm). `outer` marks the vertices that count: every vertex but the openings' edges, their copies and
    the eyeballs' own vertices. The hidden fold of the upper lid counts too: on a large eyeball it lies inside it, and reading 136 then
    reads the eyeball over the lid. Only the skin in front of the eyeball's centre counts, where the eyeball would show, or from
    OUTSIDE[3] times the radius behind it, so the eyeball does not show past the corners from the side."""
    q = LOCAL(p[first])
    lids = json.load(open(need(os.path.join(DATA, "lids/lid_edges.json"))))["eyes"]
    out = []
    for ed in lids.values():
        ring = LOCAL(p[np.array(ed["eyeball_centre_vertices"])])
        c = ring.mean(0)
        r = 12.3 / 6.907 * np.sqrt(((ring - c) ** 2).sum(1).mean()) + OUTSIDE[0]
        d = q - c
        n = np.linalg.norm(d, axis=1)
        for v in np.nonzero(outer & (n < r) & (d[:, 2] > -(OUTSIDE[3] if len(OUTSIDE) > 3 else 0) * r))[0]:
            out.append((v, c + d[v] * r / n[v]))
    return out


def eye_targets(sets, start_set, h):
    """The eye's point targets of head h: (vertex of the 4,750, target point in the kit's frame in metres). head_sliders' base_build
    writes them for every head into the start set (eye_targets.json), with the eye step that uses them."""
    return [(int(v), np.array([x, y, z])) for v, x, y, z in json.load(open(need(os.path.join(sets, start_set, "eye_targets.json"))))[h]]


if __name__ == "__main__":
    work, sets, start_set, out_set = sys.argv[1:5]
    os.makedirs(work, exist_ok=True)
    names = [h for h in heads() if not os.environ.get("HEADS") or h in os.environ["HEADS"].split(",")]
    sex = sexes()
    start = {k: f32(os.path.join(sets, start_set, f"start_{k}.bin")).astype(np.float64) for k in "mf"}
    sl = sliders(SLIDERS, os.path.join(sets, start_set, "sliders"))
    if EYEBALL:
        # no MakeHuman slider sizes the eyeball (its 8 vertices keep their spread), and KOTOR's eyeballs run from 0.78 to 1.64 times ours.
        # The socket grows with it: every vertex is scaled about the eyeball's centre, fully out to EYEBALL_FALL[0] times the eyeball's
        # radius and fading out smoothly by EYEBALL_FALL[1] times it, so the eyeball does not poke through the skin round it.
        mean = (start["m"] + start["f"]) / 2
        for key, name in (("L", "left"), ("R", "right")):
            ring = np.array(json.load(open(need(os.path.join(DATA, "lids/lid_edges.json"))))["eyes"][key]["eyeball_centre_vertices"])
            c = mean[ring].mean(0)
            radius = 12.3 / 6.907 * np.sqrt(((mean[ring] - c) ** 2).sum(1).mean())
            t = np.clip((np.linalg.norm(mean - c, axis=1) / radius - EYEBALL_FALL[0]) / (EYEBALL_FALL[1] - EYEBALL_FALL[0]), 0, 1)
            up = (mean - c) * (1 - t * t * (3 - 2 * t))[:, None]
            sl.append({"key": f"eyeball:Size ({name})", "low": -EYEBALL[0], "high": EYEBALL[1], "up": up, "dn": -up, "ridge": RIDGE})
    # the columns: a slider whose two sides differ is two columns, of which only one may be non-zero
    cols, lo, hi, owner, side, ridge = [], [], [], [], [], []
    for i, s in enumerate(sl):
        up, dn = s["up"], s["dn"]
        if dn is not None and np.abs(up + dn).max() <= 0.02 * max(np.abs(up).max(), 1e-12):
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
    x = {h: np.zeros(c) for h in names}
    log = []
    outer = np.ones(N0, bool)
    for ed in json.load(open(need(os.path.join(DATA, "lids/lid_edges.json"))))["eyes"].values():
        outer[group[np.array(ed["edge"] + sum(ed["edge_copies"], []) + ed["eyeball_centre_vertices"])]] = False
    for pas, match in enumerate((20.0, 12.0) + ((12.0,) * int(OUTSIDE[2]) if OUTSIDE else ())):
        B = os.path.join(work, f"bundle{pas}")
        os.makedirs(B, exist_ok=True)
        put = lambda name, a, t: np.ascontiguousarray(a, dtype=t).tofile(os.path.join(B, name))
        put("A.f64", A.reshape(-1, c), "<f8")
        put("lo.f64", lo, "<f8"); put("hi.f64", hi, "<f8"); put("ridge.f64", ridge, "<f8")
        if CRUMPLE_W > 0:
            m = (crumple_mask() & skin).astype(np.uint8)
            m[(m > 0) & bag_zone()] = BAG_W
            put("crumple.u8", m, "u1")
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
            for vtx, p in lms[h]:
                lm.append([group[vtx], *LOCAL(p[None])[0], 1.0])
            push = outside_targets(start[sex[h]] + M @ x[h], outer) if OUTSIDE and pas > 0 else []
            for v, q in push:
                lm.append([v, *q, OUTSIDE[1]])
            lmn.append(len(lms[h]) + len(push))
        put("x0.f64", np.concatenate(x0s), "<f8"); put("today.f64", np.concatenate(xs), "<f8")
        put("sexmove.f64", np.zeros((len(names) * N0, 3)), "<f8"); put("eyes.f64", np.zeros((2 * len(names), 3)), "<f8")
        put("kv.f64", np.concatenate(kvs), "<f8"); put("kt.u32", np.concatenate(kts), "<u4"); put("kfill.u8", np.concatenate(kfs), "u1")
        put("lm.f64", np.array(lm), "<f8"); put("lm_n.u32", lmn, "<u4")
        # eye_mm 0: the skin round the eyes is fitted like the rest, and no part of the head is left to a construction
        json.dump({"n0": N0, "cols": c, "rounds": 1, "iter": ITER, "fill_w": FILL_W, "match_mm": match, "eye_mm": -1.0, "lm_w": LM_W, "bend_w": BEND_W,
                   "crumple_w": CRUMPLE_W, "eye_facing": EYE_FACING, "smooth": 0, "hold_w": HOLD_W, "step": 0.7, "heads": hm}, open(os.path.join(B, "meta.json"), "w"))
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
        p = start[sex[h]] + M @ x[h]
        p.astype(np.float32).tofile(os.path.join(out, f"{h}.bin"))
        v = {}
        for k, (i, sd) in enumerate(zip(owner, side)):
            key = sl[i]["key"]
            v[key] = v.get(key, 0.0) + (x[h][k] if sd == 0 else sd * x[h][k])
            bound += abs(x[h][k] - (hi[k] if x[h][k] > 0 else lo[k])) < 1e-6 and abs(x[h][k]) > 1e-6
        vals[h] = v
    json.dump({"start": start_set, "sex": {h: sex[h] for h in names}, "values": vals,
               "solve": {"ridge": RIDGE, "eye_ridge": EYE_RIDGE, "hold_w": HOLD_W, "lm_w": LM_W, "bend_w": BEND_W, "crumple_w": CRUMPLE_W, "crumple_mm": CRUMPLE_MM, "bag_w": BAG_W, "bag_mm": BAG_MM, "eye_facing": EYE_FACING, "iter": ITER}}, open(os.path.join(out, "values.json"), "w"))
    json.dump(log, open(os.path.join(out, "log.json"), "w"))
    last = log[-1][-1]
    json.dump({"heads": [{"head": h, "gap_mm": last["gap"][h], "eye_mm": last["lm"][h]} for h in names]}, open(os.path.join(out, "report.json"), "w"), indent=0)
    print(f"wrote {out}; {bound} values at an end of their range over {len(names)} heads")

"""MakeHuman sliders alone, from scratch: each head is its sex's base plus MakeHuman's own slider movements, and nothing else.

The first version of the test (solve.py) read each slider's movement through viewer 2's kit, so every movement carried the kit's steps:
the smoothing of the movement, the nose's mirroring, the eye curve, the throat construction, the neck pin, the fairing of the line
between the lips and the rounding of the chin. It also kept today's eye values. Here a slider's movement is read straight from its slider
file (the mix of the set's fields at +1 and at -1), so a head is exactly start + sum of value times movement. Nothing runs after it.

The sliders are every MakeHuman slider viewer 2 loads (the features whose name starts with "mh_", the mouth's mhnfi set and the nose's 21
sliders of group "makehuman"), including the 20 eye sliders viewer 2 hides. The ears' sliders and "Jaw drop" are left out.

The target is KOTOR's surface (skull_measure.kotor_surface), point to plane, on all the skin but the ears' flaps and the hidden insides,
solved by head_sliders' sex_base_solve. KOTOR paints its eye openings instead of modelling them, so the eyes get point targets too:
- the 8 vertices that hold each eyeball are pulled to KOTOR's eyeball (sliders/eyes/kotor_eyes.json). No MakeHuman slider changes the
  eyeball's size or moves it forward or back (only "Position" moves it, up, down, in and out), so our eyeball keeps the base's 12.3 mm
  radius, and its front is put on the front of KOTOR's eyeball: its centre goes to KOTOR's centre moved forward by KOTOR's radius less
  ours, along the line from KOTOR's centre to the middle of its painted opening;
- each of the 28 vertices of an opening's edge is pulled to the outline of KOTOR's painted opening (top_face_v4_inputs/link8/targets, the
  upper or lower arch), at the same share of the way from the inner corner to the outer corner as on the base.

Usage: python -I scratch.py <work dir> <sets dir> <start set> <out set>
The start set holds start_m.bin and start_f.bin (starts.py, or kbase.py for the KOTOR-average base). Writes <sets dir>/<out set>/: each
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
EYE_FACING = float(os.environ.get("EYE_FACING", "0.5"))
ITER = int(os.environ.get("ITER", "6"))
RANGE = float(os.environ.get("RANGE", "1"))
EYE_RANGE = float(os.environ.get("EYE_RANGE", str(RANGE)))
SLIDERS = os.environ.get("SLIDER_DATA", os.path.join(DATA, "sliders/web"))
FILES = ["mh/sliders_mh_brow.json", "mh/sliders_mh_cheeks.json", "mh/sliders_mh_chin.json", "mh/sliders_mh_neck.json", "mh/sliders_mh_asym.json",
         "mh/sliders_mh_eyes.json", "mh/sliders_mh_head.json", "mouth/sliders_mhnfi.json", "nose/sliders_nb2.json"]
KEYS = {"mh/sliders_mh_brow.json": "mh_brow", "mh/sliders_mh_cheeks.json": "mh_cheeks", "mh/sliders_mh_chin.json": "mh_chin",
        "mh/sliders_mh_neck.json": "mh_neck", "mh/sliders_mh_asym.json": "mh_asym", "mh/sliders_mh_eyes.json": "mh_eyes",
        "mh/sliders_mh_head.json": "mh_head", "mouth/sliders_mhnfi.json": "mh_mouth", "nose/sliders_nb2.json": "nose"}
KOTOR_EYES = os.path.join(DATA, "sliders/eyes/kotor_eyes.json")
OPENINGS = os.path.join(DATA, "top_face_v4_inputs/link8/targets")
LIDS = os.path.join(DATA, "lids/lid_edges.json")
BALL_MM = 12.3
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


def sliders(data):
    out = []
    for f in FILES:
        d = json.load(open(need(os.path.join(data, f))))
        for s in d["sliders"]:
            if f.startswith("nose/") and s.get("group") != "makehuman":
                continue
            if s.get("fixed") or s["kind"] != "shape" or (KEYS[f] == "mh_chin" and s["name"] == "Jaw drop"):
                continue
            up, dn = movement(d, s, 1.0), movement(d, s, -1.0)
            r = EYE_RANGE if KEYS[f] == "mh_eyes" else RANGE
            out.append({"key": f"{KEYS[f]}:{s['name']}", "low": r * s["low"], "high": r * s["high"], "up": up, "dn": dn})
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


def outside_ball(t, centre, least, look):
    """KOTOR's eyeball is larger than ours, so on a small eye or at a far corner, a point of KOTOR's painted outline can lie inside our
    eyeball, and a lid edge pulled there sinks into the eyeball, which then shows through the skin. Such a target moves forward along
    the eye's line of sight until it lies `least` from our eyeball's centre: the edge vertex's own distance on the shared base."""
    d = t - centre
    if np.linalg.norm(d) >= least:
        return t
    a = d @ look
    return t + (-a + np.sqrt(a * a - d @ d + least * least)) * look


def eye_targets(h):
    """The eye's point targets of head h: (vertex of the 4,750, target point in the kit's frame in metres)."""
    lids = json.load(open(need(LIDS)))["eyes"]
    k = json.load(open(need(KOTOR_EYES)))[h]
    o = json.load(open(need(os.path.join(OPENINGS, f"{h}.json"))))
    b = base()
    out = []
    for e, key in enumerate("LR"):
        ed = lids[key]
        ring = np.array(ed["eyeball_centre_vertices"])
        c = b[ring].mean(0)
        # kotor_eyes.json lists the head's left eye (x > 0) first, as the lids' "L"
        ke = k[0] if (c[0] > 0) == (k[0]["centre"][0] > 0) else k[1]
        side = "left" if c[0] > 0 else "right"
        kc = np.array(ke["centre"])
        look = np.concatenate([o[side]["upper"], o[side]["lower"]]).mean(0) - kc
        look /= np.linalg.norm(look)
        front = kc + (ke["radius"] - BALL_MM / 1000) * look
        out += [(int(v), front + (b[v] - c)) for v in ring]
        for v, lid, share in zip(ed["edge"], ed["lid"], ed["share_from_inner_corner"]):
            arch = np.array(o[side][lid])
            s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(arch, axis=0), axis=1))])
            s /= s[-1]
            t = np.array([np.interp(share, s, arch[:, a]) for a in range(3)])
            out.append((int(v), outside_ball(t, front, np.linalg.norm(b[v] - c), look)))
    return out


if __name__ == "__main__":
    work, sets, start_set, out_set = sys.argv[1:5]
    os.makedirs(work, exist_ok=True)
    names = [h for h in heads() if not os.environ.get("HEADS") or h in os.environ["HEADS"].split(",")]
    sex = sexes()
    start = {k: f32(os.path.join(sets, start_set, f"start_{k}.bin")).astype(np.float64) for k in "mf"}
    sl = sliders(SLIDERS)
    # the columns: a slider whose two sides differ is two columns, of which only one may be non-zero
    cols, lo, hi, owner, side = [], [], [], [], []
    for i, s in enumerate(sl):
        up, dn = s["up"], s["dn"]
        if dn is not None and np.abs(up + dn).max() <= 0.02 * max(np.abs(up).max(), 1e-12):
            dn = None
        if dn is None:
            cols.append(up); lo.append(s["low"]); hi.append(s["high"]); owner.append(i); side.append(0)
        else:
            cols.append(up); lo.append(0.0); hi.append(max(s["high"], 0.0)); owner.append(i); side.append(1)
            cols.append(dn); lo.append(0.0); hi.append(max(-s["low"], 0.0)); owner.append(i); side.append(-1)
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
    lms = {h: eye_targets(h) for h in names}
    x = {h: np.zeros(c) for h in names}
    log = []
    for pas, match in enumerate((20.0, 12.0)):
        B = os.path.join(work, f"bundle{pas}")
        os.makedirs(B, exist_ok=True)
        put = lambda name, a, t: np.ascontiguousarray(a, dtype=t).tofile(os.path.join(B, name))
        put("A.f64", A.reshape(-1, c), "<f8")
        put("lo.f64", lo, "<f8"); put("hi.f64", hi, "<f8")
        put("ridge.f64", [EYE_RIDGE if sl[i]["key"].startswith("mh_eyes:") else RIDGE for i in owner], "<f8")
        if CRUMPLE_W > 0:
            put("crumple.u8", crumple_mask() & skin, "u1")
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
            lmn.append(len(lms[h]))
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
               "solve": {"ridge": RIDGE, "eye_ridge": EYE_RIDGE, "hold_w": HOLD_W, "lm_w": LM_W, "bend_w": BEND_W, "crumple_w": CRUMPLE_W, "crumple_mm": CRUMPLE_MM, "eye_facing": EYE_FACING, "iter": ITER}}, open(os.path.join(out, "values.json"), "w"))
    json.dump(log, open(os.path.join(out, "log.json"), "w"))
    last = log[-1][-1]
    json.dump({"heads": [{"head": h, "gap_mm": last["gap"][h], "eye_mm": last["lm"][h]} for h in names]}, open(os.path.join(out, "report.json"), "w"), indent=0)
    print(f"wrote {out}; {bound} values at an end of their range over {len(names)} heads")

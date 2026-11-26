"""Local jaw sliders made from what a solved jaw set leaves over, one per part of the jaw, as nose_add.py's parts mode made the nose's
(head-notes/kjk-makehuman-slider-test-2026-11-25.md, "The jaw").

The leftover of each head is the jaw's target minus its finished build with the set's solved values (<build dir>, made by mhbuild.mjs), both
lined up on the face as in jaw_solve.py, on the jaw's six parts. Then:
- its mean over the heads becomes a fixed base movement, applied to every head at full strength ("Jaw shared base", not a slider). It is
  not made symmetric, because part of it corrects the shared base's own lopsidedness;
- inside each part, the first pattern of what is left over the heads becomes a slider (NPER="part=2,..." asks for more patterns in a part).
A part's support is its own skin, faded to zero over PART_FADE mm measured along the skin. The movement is known only on the parts' skin,
so it is carried onto the skin around (behind the jaw and round the neck) by smooth filling, up to EXT mm along the skin from the parts.
A slider is made mirror-symmetric through MakeHuman's vertex pairs, smoothed off the parts' skin by SMOOTH rounds of Taubin's method, and
kept at zero on the rest of the face, the mouth and the ears.
Version 4's rule sets how far it fades: over at least 2.5 times its largest movement on any head, and never less than HOLD_FADE mm from the
still skin or EXT mm past the parts. A slider's unit moves its largest point by 1 mm, and each head's value is its leftover's least-squares
score on the slider. The range is the heads' values plus a quarter on each side, or with RANGES=<jaw_solve.py json> the values that solve
gives (run with FREE=1) plus 15% on each side. Then the ends are repaired as fix_ends.py does: where the slider at either end of its range,
on the shared base, folds two neighbouring triangles by more than LIMIT degrees more than at rest or turns a triangle, its movement is
averaged with its neighbours over two rings, only where it already moves.

The set is written as the jaw set <name> in <out dir> (the test stack's jawtest folder): sliders_<name>.json holds the jaw set's own sliders
(JAWSET, v4zi by default) and the new ones after them in group "local", split_<name>.json their movements of the jaw's finer triangles,
round_<name>.json the jaw set's steps after the build, and page_<name>.json no presets. <name>_values.json holds each head's new values.

Usage: python -I jaw_add.py <build dir> <pose dir> <out dir> <name>"""
import json, os, sys
import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import dijkstra
from scipy.spatial import cKDTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from jaw_lib import *

bdir, pose_dir, out_dir, name = sys.argv[1:5]
PART_FADE = float(os.environ.get("PART_FADE", "10"))
EXT = float(os.environ.get("EXT", "25"))
HOLD_FADE = float(os.environ.get("HOLD_FADE", "10"))
LIMIT = float(os.environ.get("LIMIT", "40"))
RANGES = json.load(open(need(os.environ["RANGES"])))["values"] if os.environ.get("RANGES") else None
# FAULTS=<jaw_faults.py out.json>: the vertices where the solved heads fold. Every new movement, the base among them, is averaged with its
# neighbours over FAULT_RINGS rings round them, FAULT_ROUNDS times, only where it already moves. One slider's ends cannot show these,
# because they come from several sliders stacked on one head.
FAULTS = json.load(open(need(os.environ["FAULTS"]))) if os.environ.get("FAULTS") else []
FAULT_RINGS, FAULT_ROUNDS = int(os.environ.get("FAULT_RINGS", "2")), int(os.environ.get("FAULT_ROUNDS", "10"))
SMOOTH = int(os.environ.get("SMOOTH", "8"))
NPER = {k: int(v) for k, v in (x.rsplit("=", 1) for x in os.environ.get("NPER", "").split(",") if x)}
# ROUND=<n> marks a later round made on top of a set that already has local sliders (JAWSET): its names end with ", round <n>"
TAG = f", round {os.environ['ROUND']}" if os.environ.get("ROUND") else ""
names = heads()

# the leftover
bm = json.load(open(need(os.path.join(bdir, "meta.json"))))
km = [f"{m['feature']}:{m['name']}" for m in bm["meta"]]
L = []
for h in names:
    vals = dict(zip(km, bm["values"][h]))
    vals.update({f"{m['feature']}:{m['name']}": 1.0 for m in bm["meta"] if m.get("fixed")})
    extra = sum((vals[k] * e for k, e in EXTRA.items() if k in vals), np.zeros((NS, 3)))
    L.append(target(h)[vid] - aligned(f32(os.path.join(bdir, f"{h}.bin")), extra, pose_dir, h))
L = np.array(L)

# the jaw's split mesh, its edges measured on the shared base, and each vertex's mirror partner
ref = ext_all(base(), np.zeros((NS, 3)))
T = triangles()
e = np.r_[T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]]
e = np.unique(np.sort(e, 1), axis=0)
G = coo_matrix((np.linalg.norm(ref[e[:, 0]] - ref[e[:, 1]], axis=1), (e[:, 0], e[:, 1])), shape=(N, N)).tocsr()
G = G + G.T
nb = [[] for _ in range(N)]
for a, b in e:
    nb[a].append(b); nb[b].append(a)
nb = [np.array(x, int) for x in nb]
# each vertex's mirror partner from MakeHuman's own mesh, which is exactly symmetric; a new vertex's partner is the new vertex between its
# parents' partners. Our shared base is itself lopsided by about 4 mm on the back of the jaw and the neck, so a nearest-vertex mirror
# pairs the wrong vertices there.
_raw = np.array(json.load(open(need(os.path.join(DATA, "likeness/head.json"))))["pos"]).reshape(-1, 3)
_mirm = group[cKDTree(_raw).query(_raw * [-1, 1, 1])[1][first]]
_key = {tuple(sorted(p)): N0 + j for j, p in enumerate(PARM.tolist())}
mir = np.r_[_mirm, [_key.get(tuple(sorted((_mirm[a], _mirm[b]))), N0 + j) for j, (a, b) in enumerate(PARM)]]
md = np.linalg.norm(ref - ref[mir] * [-1, 1, 1], axis=1)
along = lambda sel: dijkstra(G, indices=np.nonzero(sel)[0], min_only=True)

# where the movements may not go: the rest of the face (label 0), the mouth and the ears, with the new vertices taking their first parent's zone
zone_n = np.r_[Z[first], Z[first][PARM[:, 0]]]
# STILL=narrow holds only the face's own skin (label 0 in a face zone), the mouth and the ear itself (the ears and sides above EAR_Y mm).
# The wide hold also held the skin below the ear and behind the neck, which the old start shapes moved by 9.5 mm on a typical head, and the
# skin folded where the jaw's parts met it.
FACE_ZONES = ["forehead", "brows", "around the eyes", "eye area", "nose", "cheeks", "mouth", "chin", "jaw"]
if os.environ.get("STILL") == "narrow":
    _ref0 = ext_all(base(), np.zeros((NS, 3)))
    still = ((lab == 0) & np.isin(zone_n, FACE_ZONES)) | ((zone_n == "mouth") & (lab < 1)) \
        | ((zone_n == "ears and sides") & (lab < 1) & (_ref0[:, 1] > float(os.environ.get("EAR_Y", "-42"))))
else:
    still = (lab == 0) | (np.isin(zone_n, ["mouth", "ears and sides"]) & (lab < 1))
d_still = along(still)
d_parts = along(lab >= 1)
on = np.zeros(N, bool); on[vid] = True
skin = np.r_[u8("skin").astype(bool)[first], np.zeros(NS, bool)]
skin[N0:] = skin[PARM].all(1)
FT = T[skin[T].all(1)]
_edges = {}
for t, tri in enumerate(FT):
    for a, b in ((0, 1), (1, 2), (2, 0)):
        _edges.setdefault(tuple(sorted((tri[a], tri[b]))), []).append(t)
PAIRS = np.array([v for v in _edges.values() if len(v) == 2])


def smoothstep(x):
    x = np.clip(x, 0, 1)
    return x * x * (3 - 2 * x)


def field(f_vid, sup, biggest=0.0, symmetric=True):
    """A movement given on the parts' skin (times its support) to every vertex: filled smoothly onto the skin around, mirror-symmetric,
    smoothed, and faded off the still skin. biggest is its largest movement on any head (mm), which sets how far it fades."""
    fade = max(HOLD_FADE, 2.5 * biggest)
    reach = (d_parts <= max(EXT, 2.5 * biggest)) & ~still
    hold = smoothstep(d_still / fade)
    m = np.zeros((N, 3)); m[vid] = f_vid * sup[vid, None]
    fill = reach & ~on
    for _ in range(400):
        avg = np.array([m[k].mean(0) if len(k) else np.zeros(3) for k in nb])
        m[fill] = avg[fill]
    if symmetric:
        m = 0.5 * (m + m[mir] * [-1, 1, 1])
    # the smoothing works only off the parts' skin, so the shape measured on the parts stays as it is (SMOOTH_PARTS=1 smooths it too)
    soft = reach & (~on if os.environ.get("SMOOTH_PARTS") != "1" else True)
    for _ in range(SMOOTH):
        for f in (0.5, -0.53):
            avg = np.array([m[k].mean(0) if len(k) else np.zeros(3) for k in nb])
            m = m + f * (avg - m) * soft[:, None]
    m[~reach] = 0
    m = m * hold[:, None]
    if FAULTS:
        ring = set(FAULTS)
        for _ in range(FAULT_RINGS):
            ring |= set(np.concatenate([nb[u] for u in ring]).tolist())
        ring = np.array(sorted(ring))
        moving = np.abs(m[ring]).max(1) > 0
        ring = ring[moving]
        for _ in range(FAULT_ROUNDS if len(ring) else 0):
            m[ring] = 0.5 * m[ring] + 0.5 * np.array([m[nb[u]].mean(0) for u in ring])
    return m


def normals(V):
    n = np.cross(V[FT[:, 1]] - V[FT[:, 0]], V[FT[:, 2]] - V[FT[:, 0]])
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-15)


n_ref = normals(ref)
a_ref = np.degrees(np.arccos(np.clip((n_ref[PAIRS[:, 0]] * n_ref[PAIRS[:, 1]]).sum(1), -1, 1)))


def faults(m, v):
    n = normals(ref + v * m)
    rise = np.degrees(np.arccos(np.clip((n[PAIRS[:, 0]] * n[PAIRS[:, 1]]).sum(1), -1, 1))) - a_ref
    turned = (n * n_ref).sum(1) < 0
    return set(FT[PAIRS[rise > LIMIT]].ravel().tolist()) | set(FT[turned].ravel().tolist()), float(rise.max()), int(turned.sum())


def repair(m, lo, hi, rounds=60):
    """fix_ends.py's repair on the jaw's split mesh: returns the repaired movement and the (crease, turned) at both ends before and after."""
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


def world(m):
    """Head-frame mm per jaw vertex to world metres: (the 4,750's moves, the new vertices' extra)."""
    w = m @ FR / FSC
    return w[group], w[N0:] - 0.5 * (w[PARM[:, 0]] + w[PARM[:, 1]])


def entry(m, **kw):
    mv, ex = world(m)
    v = np.nonzero(np.abs(mv).max(1) > 1e-9)[0]
    j = np.nonzero(np.abs(ex).max(1) > 1e-9)[0]
    s = {"kind": "after", "zone": "jaw", "vertices": v.tolist(), "moves": [round(float(x), 9) for x in mv[v].ravel()], **kw}
    return s, {"j": j.tolist(), "d": [round(float(x), 9) for x in ex[j].ravel()]}


new, extras, values = [], [], {h: {} for h in names}
mean = L.mean(0)
# the base is not a slider: it may be lopsided, because it corrects the shared base's own lopsidedness
mb = field(mean, np.ones(N), symmetric=False)
mb = field(mean, np.ones(N), float(np.linalg.norm(mb, axis=1).max()), symmetric=False)  # its fade follows its own largest movement
s, x = entry(mb, name="Jaw shared base" + TAG, unit="", low=0.0, high=1.0, fixed=True, group="base",
             hint="The part of KOTOR's jaws that the jaw's sliders miss on every head, once every head starts from the shared base. It is always applied.")
new.append(s); extras.append(x)
var = L - mean
DIRS = ["across", "up", "forward"]
for k, part in enumerate(PARTS):
    sup = np.clip(1 - along(lab == k + 1) / PART_FADE, 0, 1)
    sup = sup * sup * (3 - 2 * sup)
    U, sv, Vt = np.linalg.svd((var * sup[vid][None, :, None]).reshape(len(L), -1), full_matrices=False)
    for q in range(NPER.get(part, 1)):
        nm = f"{part[0].upper()}{part[1:]} pattern {q + 1}{TAG}"
        m = field(Vt[q].reshape(-1, 3), sup)
        biggest = 0.0
        for _ in range(3):
            m = m / np.linalg.norm(m, axis=1).max()
            mv = m[vid].ravel()
            sc = var.reshape(len(L), -1) @ mv / (mv @ mv)
            if RANGES:
                sc = np.array([RANGES[h][f"jaw:{nm}"] for h in names])
            if np.abs(sc).max() <= biggest * 1.05:
                break
            biggest = float(np.abs(sc).max())
            m = field(Vt[q].reshape(-1, 3), sup, biggest)
        m = m / np.linalg.norm(m, axis=1).max()
        lo, hi = float(sc.min()), float(sc.max())
        pad = (0.15 if RANGES else 0.25) * (hi - lo)
        lo, hi = lo - pad, hi + pad
        m, before, after = repair(m, lo, hi)
        mag = np.linalg.norm(m, axis=1)
        big = mag > 0.5 * mag.max()
        dom = np.abs(m[big]).mean(0)
        outside = float(mag[(d_parts > 0) | (lab != k + 1)].sum() / mag.sum())
        s, x = entry(m, name=nm, unit="mm", low=round(lo, 3), high=round(hi, 3), group="local",
                     hint=f"Pattern {q + 1} of what the jaw's sliders leave over on the {part}, at 1 mm per unit at its largest point.")
        new.append(s); extras.append(x)
        for i, h in enumerate(names):
            values[h][f"jaw:{nm}"] = float(sc[i])
        print(f"{nm:32s} holds {sv[q] ** 2 / (sv ** 2).sum():.0%} of what varies there; {outside:.0%} of its movement off its own part; "
              f"moves mostly {DIRS[int(np.argmax(dom))]}; range {lo:.1f} to {hi:.1f}; fades over {max(HOLD_FADE, 2.5 * biggest):.0f} mm; "
              f"ends (crease, turned) {before} -> {after}")
print(f"shared base: peak {np.linalg.norm(mb, axis=1).max():.2f} mm; the shared base's own lopsidedness on the parts: median {np.median(md[vid]):.1f}, worst {md[vid].max():.1f} mm")

os.makedirs(out_dir, exist_ok=True)
base_sl = json.load(open(need(os.path.join(JAWDIR, f"sliders_{JAWSET}.json"))))
base_sl["sliders"] = [s for s in base_sl["sliders"]] + new
json.dump(base_sl, open(os.path.join(out_dir, f"sliders_{name}.json"), "w"))
sp = dict(split); sp["extra"] = list(split["extra"]) + extras
json.dump(sp, open(os.path.join(out_dir, f"split_{name}.json"), "w"))
json.dump(json.load(open(need(os.path.join(JAWDIR, f"round_{JAWSET}.json")))), open(os.path.join(out_dir, f"round_{name}.json"), "w"))
json.dump({"heads": []}, open(os.path.join(out_dir, f"page_{name}.json"), "w"))
json.dump(values, open(os.path.join(out_dir, f"{name}_values.json"), "w"))
print(f"wrote the jaw set {name}: {len(base_sl['sliders'])} sliders, of which {len(new) - 1} local and 1 new fixed base")

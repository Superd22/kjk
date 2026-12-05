"""KOTOR's heads for the jaw's feature sheet: the skin in the head frame (mm), each head's mirror line from its eye centres, and slices.
The eye line is y = 0, x runs to the head's left and z points forward. The meshes come from `zone_kotor` (ZONE_SUB=0 ZONE_ALL=1 into k0,
ZONE_SUB=1 into k1). With JAW_OURS set to a folder of viewer 2 dumps (`dumpmesh.mjs`), the same functions give our head as viewer 2
builds it, so both sides are cut by the same rules."""
import json, os, numpy as np

D = os.path.expanduser("~/.claude/tools/likeness-fit-data/sliders/input")
HERE = os.path.dirname(os.path.abspath(__file__))
# David's calls of 2026-11-24 on the doubtful heads: parts left out of the reading. The chins carry modelled beards or a moustache, pmha06's
# hair and Kreia's hood flaps cover the back of the jaw, and the short neck stubs end too high for the neck to be read.
STUBS = ["comm_b_m", "old_b_f", "old_b_m", "old_w_f", "n_dorakh", "n_admoffh", "pfha05", "pmba01"]
LEFT_OUT = {"n_zezkaiellh": {"jaw_line_front", "chin"}, "pfha06": {"jaw_corner"}, "p_joleeh": {"chin"}, "mod_kyle_katarn": {"chin"},
            "pmha06": {"back of the jaw"}, "p_kreiah": {"back of the jaw"}, **{h: {"neck"} for h in STUBS}}


def names():
    return sorted(os.listdir(f"{D}/heads"))


def obj(path):
    v, t = [], []
    for l in open(path):
        if l.startswith("v "): v.append([float(a) for a in l.split()[1:4]])
        elif l.startswith("f "): t.append([int(a) - 1 for a in l.split()[1:4]])
    return np.array(v), np.array(t, int)


def frame(name, k0):
    """The affine map from KOTOR's metres to the head frame, solved on the unsubdivided export, whose vertices keep KOTOR's order."""
    raw = np.fromfile(f"{D}/heads/{name}/kotor_v.bin", "<f8").reshape(-1, 3)
    loc, _ = obj(f"{k0}/{name}_kotor.obj")
    A = np.c_[raw, np.ones(len(raw))]
    M, *_ = np.linalg.lstsq(A, loc, rcond=None)
    return lambda p: np.c_[p, np.ones(len(p))] @ M


def unframe(name, k0):
    """The inverse of `frame`: from the head frame (mm) back to KOTOR's metres."""
    raw = np.fromfile(f"{D}/heads/{name}/kotor_v.bin", "<f8").reshape(-1, 3)
    loc, _ = obj(f"{k0}/{name}_kotor.obj")
    M, *_ = np.linalg.lstsq(np.c_[loc, np.ones(len(loc))], raw, rcond=None)
    return lambda p: np.c_[p, np.ones(len(p))] @ M


OURS = os.environ.get("JAW_OURS")
# With JAW_FIT set to "wrap" or "fit_smooth", the loader gives that old fit of our base mesh onto the KOTOR head instead: the wrap snaps
# our mesh onto KOTOR's, and fit_smooth is the FLAME fit. They measure each reading's floor. KOTOR's mirror line is kept.
FIT = os.environ.get("JAW_FIT")
# With JAW_MESH set to a path with "{h}" in it, the loader gives that .obj in KOTOR's own coordinates (metres), such as a free fit
# written by `jaw_ceiling`. KOTOR's mirror line is kept.
MESH = os.environ.get("JAW_MESH")


def fit(name):
    m = json.load(open(f"{D}/manifest.json"))["arrays"]
    dt = lambda k: "<f4" if m[k]["dtype"] == "float32" else "<f8"
    v = np.fromfile(f"{D}/heads/{name}/{FIT}.bin", dt(f"heads/{name}/{FIT}")).reshape(-1, 3)
    t = np.fromfile(f"{D}/tris.bin", "<u4").reshape(-1, 3).astype(int)
    return v, t


def ours(name, k0):
    """Our head as viewer 2 builds it for this KOTOR head, in the head frame: its main mesh as (vertices, triangles), and the centres of
    our two eyeballs. Viewer 2 places our head in KOTOR's own coordinates (metres), so KOTOR's map to the head frame serves both."""
    cache = f"{OURS}/{name}.npz"
    if os.path.exists(cache):
        z = np.load(cache)
        return z["v"], z["t"], z["eyes"]
    d = json.load(open(f"{OURS}/{name}.json"))
    meshes = [m for m in d["ours"] if m["visible"]]
    head = max((m for m in meshes if m["index"]), key=lambda m: m["count"])
    to = frame(name, k0)
    v = to(np.array(head["pos"]).reshape(-1, 3))
    t = np.array(head["index"], int).reshape(-1, 3)
    # the eyeballs are the two meshes whose centres lie nearest KOTOR's eye centres
    e = np.fromfile(f"{D}/heads/{name}/eyes.bin", "<f8").reshape(2, 3)
    cen = [np.array(m["pos"]).reshape(-1, 3).mean(0) for m in meshes if m is not head]
    eyes = to(np.array([min(cen, key=lambda c: np.linalg.norm(c - p)) for p in e]))
    np.savez(cache, v=v, t=t, eyes=eyes)
    return v, t, eyes


def mirror_x(name, k0):
    """The head's own middle: halfway between its eye centres."""
    if OURS: return ours(name, k0)[2][:, 0].mean()
    e = np.fromfile(f"{D}/heads/{name}/eyes.bin", "<f8").reshape(2, 3)
    return frame(name, k0)(e)[:, 0].mean()


def kreia_hang(v, t):
    """Drops Kreia's hanging hood: the triangles of `kreia_hang.json` are KOTOR's own, so their vertices are matched by place."""
    j = json.load(open(f"{HERE}/kreia_hang.json"))
    raw = np.fromfile(f"{D}/heads/p_kreiah/kotor_v.bin", "<f8").reshape(-1, 3)
    f = np.fromfile(f"{D}/heads/p_kreiah/kotor_f.bin", "<u4").reshape(-1, 3)
    return set(np.unique(f[j["dropped_triangles"]]))


def load(name, k0, k1):
    """KOTOR's skin, subdivided once, as (vertices, triangles), with Kreia's hanging hood removed. With JAW_OURS, our head instead."""
    if OURS: return ours(name, k0)[:2]
    if MESH:
        v, t = obj(MESH.format(h=name))
        return frame(name, k0)(v), t
    if FIT:
        v, t = fit(name)
        return frame(name, k0)(v), t
    v, t = obj(f"{k1}/{name}_kotor.obj")
    if name == "p_kreiah":
        raw_v, _ = obj(f"{k0}/{name}_kotor.obj")
        gone = raw_v[sorted(kreia_hang(v, t))]
        # a subdivided triangle is dropped when its centre lies within 1 mm of a removed original vertex's triangle fan
        from scipy.spatial import cKDTree
        j = json.load(open(f"{HERE}/kreia_hang.json"))
        f = np.fromfile(f"{D}/heads/p_kreiah/kotor_f.bin", "<u4").reshape(-1, 3)
        cen = raw_v[f[j["dropped_triangles"]]].mean(1)
        keep_cen = raw_v[np.delete(f, j["dropped_triangles"], 0)].mean(1)
        c = v[t].mean(1)
        dg, _ = cKDTree(cen).query(c)
        dk, _ = cKDTree(keep_cen).query(c)
        t = t[dk <= dg]
    return v, t


def slice_plane(v, t, n, d):
    """Segments where the plane n.p = d crosses the triangles, as an (m, 2, 3) array."""
    s = v @ n - d
    out = []
    for tri in t:
        a = s[tri]
        if (a > 0).all() or (a < 0).all(): continue
        pts = []
        for i, j in ((0, 1), (1, 2), (2, 0)):
            if (a[i] > 0) != (a[j] > 0):
                u = a[i] / (a[i] - a[j]); pts.append(v[tri[i]] + u * (v[tri[j]] - v[tri[i]]))
        if len(pts) == 2: out.append(pts)
    return np.array(out).reshape(-1, 2, 3)


def chain(segs, tol=0.05):
    """Joins segments into polylines, longest first."""
    from collections import defaultdict
    key = lambda p: tuple(np.round(p / tol).astype(int))
    adj = defaultdict(list); pos = {}
    for a, b in segs:
        ka, kb = key(a), key(b)
        if ka == kb: continue
        adj[ka].append(kb); adj[kb].append(ka); pos[ka] = a; pos[kb] = b
    seen, lines = set(), []
    starts = [k for k in adj if len(adj[k]) == 1] + list(adj)
    for s in starts:
        if s in seen: continue
        line = [s]; seen.add(s)
        while True:
            nxt = [k for k in adj[line[-1]] if k not in seen]
            if not nxt: break
            line.append(nxt[0]); seen.add(nxt[0])
        lines.append(np.array([pos[k] for k in line]))
    return sorted(lines, key=len, reverse=True)

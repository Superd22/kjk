"""The top of the face's targets, parts, frame and finer triangles, shared by top_solve.py and top_add.py (the port of the top of the face
to the MakeHuman method, head-notes/kjk-makehuman-slider-test-2026-11-25.md, "The top of the face"). Made from jaw_lib.py.

Everything is on the top of the face's solved vertices: our 4,553 merged vertices and the 3,722 new vertices of the brow's finer triangles
after them (brow/split_<set>.json, the same split as the old chain's fits in top_face_v4_inputs/link9/brow57l), in the head frame of
`Frame::head` (mm). TOPSET names the brow set (top23h by default), and TOPDIR its folder. A set made by top_add.py lives in the test stack's
toptest folder.

The targets are the old chain's link 7 targets (top_face_v4_inputs/link9/targets_l): each head's build with link 8's opening plus its free
fit, made symmetric, with KOTOR's brow ridge counted as skin and the forehead fitted up to each head's hairline. The feature's vertices are
those the fit moved freely (flags.json, zone weight 0.9 or more), without the nose's own zone, which belongs to the validated nose, and
without the skin hidden in the eye socket or lining it behind the eyeball, and without the opening's ring (the skin within OPEN_RING, 5,
mm of the opening's edge), which the eye's construction owns. Each head is read only below its own hairline (link9/hairline); a head with no hairline file
takes the median hairline of the others."""
import json, os
import numpy as np
from lib import *

T9 = os.path.join(DATA, "top_face_v4_inputs", "link9")
TOPSET = os.environ.get("TOPSET", "top23h")
TOPDIR = os.environ.get("TOPDIR", os.path.join(WEB, "brow"))
LASTING = os.path.join(DATA, "makehuman_test", "top")
# the parts of the top of the face, numbered from 1 (0 is the rest of the feature); see parts()
PARTS = ["upper lid", "lower lid", "inner corner and the cheek beside the bridge", "outer corner", "brow ridge", "glabella", "temple",
         "forehead"]


def frame():
    """`Frame::head` of measure.rs (as jaw_v4/jaw_design_frame.py): from world metres to head-frame mm, its turn and its scale."""
    e = base_eyes()
    o = e.mean(0); x = e[0] - e[1]; apart = np.linalg.norm(x); x /= apart
    y = np.array([0, 1.0, 0]) - x[1] * x; y /= np.linalg.norm(y)
    z = np.cross(x, y); z = -z if z[2] < 0 else z
    R = np.stack([x, y, z]); sc = 63.0 / apart
    return (lambda p: (p - o) @ R.T * sc), R, sc, o


LOCAL, FR, FSC, FO = frame()
first = np.fromfile(need(os.path.join(INPUT, "first.bin")), np.uint32).astype(np.int64)
group = np.fromfile(need(os.path.join(INPUT, "group.bin")), np.uint32).astype(np.int64)
N0 = len(first)
split = json.load(open(need(os.path.join(TOPDIR, f"split_{TOPSET}.json"))))
if split["n0"] != N0:
    raise SystemExit("the brow's split is not on our merged vertices")
PARM = np.array(split["parents"])
_par0 = np.array(json.load(open(need(os.path.join(T9, "brow57l", "split1_parents.json")))))
if not np.array_equal(PARM, _par0):
    raise SystemExit("the brow's split is not the split of the old chain's fits (brow57l)")
PAR = first[PARM]
NS = len(PAR)
N = N0 + NS
top_sliders = json.load(open(need(os.path.join(TOPDIR, f"sliders_{TOPSET}.json"))))["sliders"]
if len(top_sliders) != len(split["extra"]):
    raise SystemExit(f"sliders_{TOPSET}.json and split_{TOPSET}.json do not have the same sliders")

_fl = json.load(open(need(os.path.join(T9, "brow57l", "flags.json"))))


def ext1(a):
    a = np.asarray(a)
    return np.concatenate([a, a[PARM[:, 0]]])


LABEL = ext1(_fl["label"])  # the fit's zone labels: 1 forehead, 2 brows, 3 around the eyes, 4 nose, 5 cheeks, 0 off the face's zones
WEIGHT = ext1(_fl["zone"])
HIDDEN = np.r_[np.array(_fl["hidden"]), np.array(_fl["hidden"])[PARM].any(1)]


def extra_of(e):
    """One slider's "extra" of the split file: its movement of the new vertices beyond their parents' midpoint, in world metres (NS, 3)."""
    out = np.zeros((NS, 3))
    if e and len(e["j"]):
        out[np.array(e["j"], int)] = np.array(e["d"]).reshape(-1, 3)
    return out


EXTRA = {f"brow:{s['name']}": extra_of(x) for s, x in zip(top_sliders, split["extra"])}
FIXED_EXTRA = sum((EXTRA[f"brow:{s['name']}"] for s in top_sliders if s.get("fixed")), np.zeros((NS, 3)))


def extra_for(vals):
    """The split's extra for a head's values {"brow:<name>": value} (fixed sliders at 1)."""
    out = FIXED_EXTRA.copy()
    for s in top_sliders:
        k = f"brow:{s['name']}"
        if not s.get("fixed") and vals.get(k):
            out = out + vals[k] * EXTRA[k]
    return out


def ext_all(P, extra):
    """The 4,750 world positions P to all N solved vertices in head-frame mm, the new vertices at their parents' midpoint plus extra."""
    return LOCAL(np.concatenate([P[first], 0.5 * (P[PAR[:, 0]] + P[PAR[:, 1]]) + extra]))


def ext_move_all(m, extra):
    """A movement of the 4,750 to all N solved vertices in head-frame mm: no shift, only the turn and the scale."""
    X = np.concatenate([m[first], 0.5 * (m[PAR[:, 0]] + m[PAR[:, 1]]) + extra])
    return X @ FR.T * FSC


def objv(p):
    return np.array([[float(x) for x in l.split()[1:4]] for l in open(need(p)) if l.startswith("v ")])


def _targets():
    c = os.path.join(LASTING, "targets_l.npz")
    if os.path.exists(c):
        d = np.load(c)
        return [str(h) for h in d["heads"]], d["T"]
    # n_admoffh has no target: link 8 left it out (its opening is not to be made)
    hs = [h for h in heads() if os.path.exists(os.path.join(T9, "targets_l", f"{h}_target.obj"))]
    Tg = np.array([LOCAL(objv(os.path.join(T9, "targets_l", f"{h}_target.obj"))) for h in hs])
    if Tg.shape[1] != N:
        raise SystemExit(f"the targets have {Tg.shape[1]} vertices, the split mesh {N}")
    os.makedirs(LASTING, exist_ok=True)
    np.savez_compressed(c, heads=np.array(hs), T=Tg)
    return hs, Tg


_th, _T = _targets()
THEADS = _th  # the 56 heads with a target
MEAN = _T.mean(0)
# the socket's lining: our mesh lines the socket behind each eyeball, which nobody sees; the old chain left it out of its scores. It is
# the skin behind the eyes' centres (z < 0 on the mean target) within 50 mm of the middle and 20 mm of the eyes' line.
LINING = (MEAN[:, 2] < 0) & (np.abs(MEAN[:, 0]) < 50) & (np.abs(MEAN[:, 1]) < 20)


def _margin_distance():
    """Each vertex's distance along the visible skin (on the shared base) from the edge of the eye's opening: the visible vertices of a
    triangle that also has hidden ones, within 22 mm of an eye's centre on the mean target."""
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import dijkstra
    T = triangles()
    mixed = T[HIDDEN[T].any(1) & ~HIDDEN[T].all(1)]
    edge = np.zeros(N, bool)
    edge[np.unique(mixed[~HIDDEN[mixed]])] = True
    edge &= np.min([np.linalg.norm(MEAN - c, axis=1) for c in ([31.5, 0, 0], [-31.5, 0, 0])], 0) < 22
    S = T[~HIDDEN[T].any(1)]
    e = np.unique(np.sort(np.r_[S[:, [0, 1]], S[:, [1, 2]], S[:, [2, 0]]], 1), axis=0)
    ref = ext_all(base(), np.zeros((NS, 3)))
    G = coo_matrix((np.linalg.norm(ref[e[:, 0]] - ref[e[:, 1]], axis=1), (e[:, 0], e[:, 1])), shape=(N, N)).tocsr()
    return edge, dijkstra(G + G.T, indices=np.nonzero(edge)[0], min_only=True)




def target(h):
    return _T[_th.index(h)]


def hairline_y(h, x):
    """The height in mm over the eyes' line of head h's hairline at x mm across (link9/hairline, read by top_v4/hairline.py)."""
    f = os.path.join(T9, "hairline", f"{h}.json")
    if not os.path.exists(f):
        return _median_hairline(x)
    j = json.load(open(f))
    if not len(j["x"]):
        # a bald head where hairline.py found no hair: nothing is cut
        return np.full(np.shape(x), np.inf)
    return np.interp(x, j["x"], j["y"])


def _median_hairline(x):
    ys = []
    for f in sorted(os.listdir(os.path.join(T9, "hairline"))):
        if f.endswith(".json"):
            j = json.load(open(os.path.join(T9, "hairline", f)))
            if len(j["x"]):
                ys.append(np.interp(x, j["x"], j["y"]))
    return np.median(ys, 0)


def below_hairline(h):
    """Which of the feature's vertices (vid) lie below head h's hairline, on its target, with 3 mm to spare."""
    tg = target(h)[vid]
    return tg[:, 1] < hairline_y(h, tg[:, 0]) - 3


def triangles():
    """The brow's split mesh on the N vertices: our merged triangles, with the split ones replaced by the split file's faces."""
    t = group[tris()]
    t = t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 0] != t[:, 2])]
    old = {tuple(sorted(o)) for o in split["old"]}
    keep = np.array([tuple(sorted(x)) not in old for x in t.tolist()])
    return np.r_[t[keep], np.array(split["faces"])]


def line_up(src, dst):
    """The turn R and shift t that line src up on dst: a tilt forward or back and a shift up, down, forward or back, so a symmetric head
    stays symmetric (as jaw_lib.line_up). ALIGN=none gives no line-up."""
    if os.environ.get("ALIGN", "none") == "none":
        return np.eye(3), np.zeros(3)
    r2, t2 = rigid(np.c_[np.zeros(len(src)), src[:, 1:]], np.c_[np.zeros(len(dst)), dst[:, 1:]])
    a = np.arctan2(r2[2, 1] - r2[1, 2], r2[1, 1] + r2[2, 2])
    R = np.array([[1, 0, 0], [0, np.cos(a), -np.sin(a)], [0, np.sin(a), np.cos(a)]])
    t = dst.mean(0) - src.mean(0) @ R.T
    t[0] = 0
    return R, t


MARGIN, D_MARGIN = _margin_distance()
# the opening's ring: the opening is link 8's curve and the skin within OPEN_RING mm of its edge belongs to the eye's construction, read by
# link 8's own readings. The leftover there is mostly the ring itself, placed with a small offset, and sliders fitted to it fold the skin.
OPEN_RING = float(os.environ.get("OPEN_RING", "5"))
vid = np.nonzero((WEIGHT >= 0.9) & ~HIDDEN & (LABEL != 4) & ~LINING & (D_MARGIN >= OPEN_RING))[0]

# Round 2 (the brief's "Round 2, written by the HQ after round 1"):
# CHEEK=1 adds the cheek under the eye to the feature: the skin of the fit's cheek zone from CHEEK_LOW (-30) mm to 14 mm under the eyes'
# line, 14 to 52 mm from the middle, on the mean target. Round 1 held it at the shared base, so the lower lid reached its target while the
# cheek below stayed 1.5 mm behind KOTOR's (median over the heads, up to 6 mm on pmha02), and the skin between read as bags.
CHEEK = os.environ.get("CHEEK") == "1"
CHEEK_LOW = float(os.environ.get("CHEEK_LOW", "-30"))
if CHEEK:
    PARTS = PARTS + ["cheek under the eye"]
    _ax = np.abs(MEAN[:, 0])
    _ck = (LABEL == 5) & (MEAN[:, 1] >= CHEEK_LOW) & (MEAN[:, 1] < -14) & (_ax >= 14) & (_ax < 52) & ~HIDDEN & ~LINING
    vid = np.union1d(vid, np.nonzero(_ck)[0])

# NOSE_TARGET=<build dir> makes the targets near the nose again round the validated nose of decision 85 (the HQ's answer 1 of round 2):
# inside the fit's nose zone the target is what that build (any build of the set at rest, whose nose is the validated nose) has there,
# and outside it the target fades back to the old chain's target over NOSE_FADE (12) mm along the skin. The old targets were fitted with
# the top 20 mm of the nose following the brow (David, 2026-11-25), which the validated nose does not do.
if os.environ.get("NOSE_TARGET"):
    from scipy.sparse import coo_matrix as _coo
    from scipy.sparse.csgraph import dijkstra as _dij
    _NF = float(os.environ.get("NOSE_FADE", "12"))
    _Tt = triangles()
    _Tt = _Tt[~HIDDEN[_Tt].any(1)]
    _e = np.unique(np.sort(np.r_[_Tt[:, [0, 1]], _Tt[:, [1, 2]], _Tt[:, [2, 0]]], 1), axis=0)
    _ref = ext_all(base(), np.zeros((NS, 3)))
    _G = _coo((np.linalg.norm(_ref[_e[:, 0]] - _ref[_e[:, 1]], axis=1), (_e[:, 0], _e[:, 1])), shape=(N, N)).tocsr()
    _nose = (LABEL == 4) & ~HIDDEN
    _d = _dij(_G + _G.T, indices=np.nonzero(_nose)[0], min_only=True)
    _x = np.clip(1 - _d / _NF, 0, 1)
    NOSE_W = _x * _x * (3 - 2 * _x)
    _nb = os.environ["NOSE_TARGET"]
    for _i, _h in enumerate(_th):
        # the new vertices of the brow's finer triangles at their parents' midpoint: no brow slider moves the nose
        _B = ext_all(f32(need(os.path.join(_nb, f"{_h}.bin"))), np.zeros((NS, 3)))
        _T[_i] = _T[_i] + NOSE_W[:, None] * (_B - _T[_i])

def bar_band():
    """The brow band of round 3 (top_bar.py) on the mean target, from 0 to 1: in from 6 to 9 mm over the eyes' line and out from 30 to
    34 mm, out from 46 to 54 mm from the middle and within 5 to 8 mm of the opening's edge, in front of the eyes' centres, off the holes."""
    def ss(t):
        t = np.clip(t, 0, 1)
        return t * t * (3 - 2 * t)
    # BAR_BAND="a,b,c,d" moves the heights (6, 9, 30, 34)
    a, b, c, d = (float(q) for q in os.environ.get("BAR_BAND", "6,9,30,34").split(","))
    x, y = np.abs(MEAN[:, 0]), MEAN[:, 1]
    return ss((y - a) / (b - a)) * ss((d - y) / (d - c)) * ss((54 - x) / 8) * ss((D_MARGIN - 5) / 3) * (MEAN[:, 2] > 0) * ~HIDDEN


def bar_reach(P, e, r, across=None):
    """Each edge's squared reach (mm^2) for a smoothing of reach r on the positions P: r^2, but inside the brow band (bar_band) the share
    of the edge that runs up or forward, across the brow, takes BAR_ACROSS mm instead (round 3: the smoothing spares the brow bar).
    Without BAR_ACROSS, r^2 everywhere. across, when given, takes the place of BAR_ACROSS."""
    if across is None and not os.environ.get("BAR_ACROSS"):
        return np.full(len(e), r * r)
    ra = float(os.environ["BAR_ACROSS"]) if across is None else across
    d = P[e[:, 1]] - P[e[:, 0]]
    l2 = np.maximum((d ** 2).sum(1), 1e-6)
    aniso = d[:, 0] ** 2 / l2 * r * r + (d[:, 1] ** 2 + d[:, 2] ** 2) / l2 * min(ra, r) ** 2
    bb = bar_band()
    beta = 0.5 * (bb[e[:, 0]] + bb[e[:, 1]])
    return (1 - beta) * r * r + beta * aniso


# BAR=1 adds the brow bar that the targets lack, measured on KOTOR's raw skin and smoothed along the brow (top_bar.py, round 3)
if os.environ.get("BAR") == "1":
    _bd = np.load(need(os.path.join(LASTING, "bar_targets.npz")))
    if [str(h) for h in _bd["heads"]] != _th:
        raise SystemExit("bar_targets.npz is not on the targets' heads")
    BAR_D = _bd["D"].astype(float)
    _T = _T + BAR_D

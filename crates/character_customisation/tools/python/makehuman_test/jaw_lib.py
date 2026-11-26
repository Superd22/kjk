"""The jaw's targets, parts, frame and finer triangles, shared by jaw_solve.py and jaw_add.py (the jaw's port to the MakeHuman method).

Everything is on the jaw's solved vertices: our 4,553 merged vertices and the 241 new vertices of the jaw's finer triangles after them
(jaw/split_<set>.json), in the head frame of `Frame::head` (mm). JAWSET names the jaw set (v4zi by default). A set made by jaw_add.py lives
in the test stack's jawtest folder (JAWDIR)."""
import json, os
import numpy as np
from lib import *

JD = os.path.join(DATA, "jaw_v4_scratch")
JAWSET = os.environ.get("JAWSET", "v4zi")
JAWDIR = os.environ.get("JAWDIR", os.path.join(SL, "web", "jaw"))
PARTS = ["chin", "jaw to cheek", "back of the jaw", "under the chin", "under the jaw", "neck"]


def frame():
    """`Frame::head` of measure.rs (as jaw_v4/jaw_design_frame.py): from world metres to head-frame mm, its turn and its scale."""
    e = base_eyes()
    o = e.mean(0); x = e[0] - e[1]; apart = np.linalg.norm(x); x /= apart
    y = np.array([0, 1.0, 0]) - x[1] * x; y /= np.linalg.norm(y)
    z = np.cross(x, y); z = -z if z[2] < 0 else z
    R = np.stack([x, y, z]); sc = 63.0 / apart
    return (lambda p: (p - o) @ R.T * sc), R, sc


LOCAL, FR, FSC = frame()
first = np.fromfile(need(os.path.join(INPUT, "first.bin")), np.uint32).astype(np.int64)
group = np.fromfile(need(os.path.join(INPUT, "group.bin")), np.uint32).astype(np.int64)
N0 = len(first)
split = json.load(open(need(os.path.join(JAWDIR, f"split_{JAWSET}.json"))))
if split["n0"] != N0:
    raise SystemExit("the jaw's split is not on our merged vertices")
PARM = np.array(split["parents"])  # each new vertex's two parents among the merged vertices
PAR = first[PARM]  # the same among the 4,750
NS = len(PAR)
N = N0 + NS
design = np.load(need(os.path.join(JD, "design_h5_3.npz")))
dheads = [str(h) for h in design["heads"]]
lab = np.array(json.load(open(need(os.path.join(JD, "session6", "coverage_targets.json"))))["label"])
if len(lab) != N:
    raise SystemExit("the parts are not on the jaw's split mesh")
Z = zones()
# RING=<mm> adds a seventh region, "around the jaw": the skin within RING mm of the parts, along the skin, that is not the face's own skin.
# Its target is the design's, which there is the earlier fit of each KOTOR head (the old start shapes' build). Without it that skin is only
# filled in smoothly from the parts, and the back of the jaw folds against it below the ear.
FACE_ZONES = ["forehead", "brows", "around the eyes", "eye area", "nose", "cheeks", "mouth", "chin", "jaw"]
if float(os.environ.get("RING", "0")) > 0:
    from scipy.sparse import coo_matrix as _coo
    from scipy.sparse.csgraph import dijkstra as _dij
    _t = group[tris()]
    _t = _t[(_t[:, 0] != _t[:, 1]) & (_t[:, 1] != _t[:, 2]) & (_t[:, 0] != _t[:, 2])]
    _old = {tuple(sorted(o)) for o in split["old"]}
    _t = np.r_[_t[np.array([tuple(sorted(x)) not in _old for x in _t.tolist()])], np.array(split["faces"])]
    _r = LOCAL(np.concatenate([base()[first], 0.5 * (base()[PAR[:, 0]] + base()[PAR[:, 1]])]))
    _e = np.unique(np.sort(np.r_[_t[:, [0, 1]], _t[:, [1, 2]], _t[:, [2, 0]]], 1), axis=0)
    _G = _coo((np.linalg.norm(_r[_e[:, 0]] - _r[_e[:, 1]], axis=1), (_e[:, 0], _e[:, 1])), shape=(N, N)).tocsr()
    _d = _dij(_G + _G.T, indices=np.nonzero(lab >= 1)[0], min_only=True)
    _zn = np.r_[Z[first], Z[first][PARM[:, 0]]]
    _skin = np.r_[u8("skin").astype(bool)[first], np.zeros(NS, bool)]; _skin[N0:] = _skin[PARM].all(1)
    lab = lab.copy()
    lab[(lab < 1) & (_d <= float(os.environ["RING"])) & _skin & ~np.isin(_zn, FACE_ZONES)] = 7
    PARTS = PARTS + ["around the jaw"]
vid = np.nonzero(lab >= 1)[0]
plab = lab[vid]
JAW6 = plab <= 6  # the six parts of the jaw, which every reading reports
pose = np.nonzero(np.isin(Z, ["forehead", "brows", "around the eyes", "cheeks"])[first])[0]
jaw_sliders = json.load(open(need(os.path.join(JAWDIR, f"sliders_{JAWSET}.json"))))["sliders"]
if len(jaw_sliders) != len(split["extra"]):
    raise SystemExit(f"sliders_{JAWSET}.json and split_{JAWSET}.json do not have the same sliders")


def target(h):
    d = dheads.index(h)
    return design["rest"][d] + design["Ts"][d]


def extra_of(e):
    """One slider's "extra" of the split file: its movement of the new vertices beyond their parents' midpoint, in world metres (NS, 3)."""
    out = np.zeros((NS, 3))
    if e and len(e["j"]):
        out[np.array(e["j"], int)] = np.array(e["d"]).reshape(-1, 3)
    return out


EXTRA = {f"jaw:{s['name']}": extra_of(x) for s, x in zip(jaw_sliders, split["extra"])}
FIXED_EXTRA = sum((EXTRA[f"jaw:{s['name']}"] for s in jaw_sliders if s.get("fixed")), np.zeros((NS, 3)))


def ext_all(P, extra):
    """The 4,750 world positions P to all N solved vertices in head-frame mm, the new vertices at their parents' midpoint plus extra."""
    return LOCAL(np.concatenate([P[first], 0.5 * (P[PAR[:, 0]] + P[PAR[:, 1]]) + extra]))


def ext(P, extra):
    return ext_all(P, extra)[vid]


def ext_move_all(m, extra):
    """A movement of the 4,750 to all N solved vertices in head-frame mm: no shift, only the turn and the scale."""
    X = np.concatenate([m[first], 0.5 * (m[PAR[:, 0]] + m[PAR[:, 1]]) + extra])
    return X @ FR.T * FSC


def ext_move(m, extra):
    return ext_move_all(m, extra)[vid]


def pose_ref(pose_dir, h):
    """The face skin used for lining up, from today's build with the old start shapes (see jaw_solve.py)."""
    return LOCAL(f32(os.path.join(pose_dir, f"{h}.bin"))[first])[pose]


def line_up(src, dst):
    """The turn R and shift t that line src up on dst. The turn is only a tilt forward or back and the shift has no part across the face,
    so a symmetric head stays symmetric: a free turn rolls the shared base's jaw sideways to follow a KOTOR head's lopsided upper face.
    ALIGN=free allows any turn and shift."""
    if os.environ.get("ALIGN") == "free":
        return rigid(src, dst)
    r2, t2 = rigid(np.c_[np.zeros(len(src)), src[:, 1:]], np.c_[np.zeros(len(dst)), dst[:, 1:]])
    a = np.arctan2(r2[2, 1] - r2[1, 2], r2[1, 1] + r2[2, 2])
    R = np.array([[1, 0, 0], [0, np.cos(a), -np.sin(a)], [0, np.sin(a), np.cos(a)]])
    t = dst.mean(0) - src.mean(0) @ R.T
    t[0] = 0
    return R, t


def aligned(P, extra, pose_dir, h):
    """A finished build on the solved vertices, lined up on the face."""
    R, t = line_up(LOCAL(P[first])[pose], pose_ref(pose_dir, h))
    return ext(P, extra) @ R.T + t


def triangles():
    """The jaw's split mesh on the N vertices: our merged triangles, with the split ones replaced by the split file's faces."""
    t = group[tris()]
    t = t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 0] != t[:, 2])]
    old = {tuple(sorted(o)) for o in split["old"]}
    keep = np.array([tuple(sorted(x)) not in old for x in t.tolist()])
    return np.r_[t[keep], np.array(split["faces"])]

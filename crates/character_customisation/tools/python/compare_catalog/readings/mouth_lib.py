"""The mouth's port to the MakeHuman method: its frame, skin, slit, parts and KOTOR's lips, shared by the mouth_*.py scripts.

Everything is on our 4,750 vertices in the head frame of `Frame::head` (mm, x out to the head's left, y up, z forward), the frame of the
lip readings (head_sliders/src/lips.rs). The lip readings of KOTOR's heads and of a folder of builds come from `sliders lips dump`."""
import json, os, re
import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import dijkstra
from scipy.spatial import cKDTree
from lib import *

REPO = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../../.."))


def frame():
    """`Frame::head` of measure.rs, as jaw_lib.frame: from world metres to head-frame mm, its turn and its scale."""
    e = base_eyes()
    o = e.mean(0); x = e[0] - e[1]; apart = np.linalg.norm(x); x /= apart
    y = np.array([0, 1.0, 0]) - x[1] * x; y /= np.linalg.norm(y)
    z = np.cross(x, y); z = -z if z[2] < 0 else z
    R = np.stack([x, y, z]); sc = 63.0 / apart
    return (lambda p: (p - o) @ R.T * sc), (lambda q: q / sc @ R + o), R, sc


LOCAL, WORLD, FR, FSC = frame()
T = tris()
SKIN = u8("skin").astype(bool)
Z = zones()
MOUTH = np.nonzero(Z == "mouth")[0]
_e = np.unique(np.sort(np.r_[T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]], 1), axis=0)
EDGES = _e
NB = [[] for _ in range(VC)]
for a, b in _e:
    NB[a].append(b); NB[b].append(a)
NB = [np.array(x, int) for x in NB]
_raw = np.array(json.load(open(need(os.path.join(DATA, "likeness/head.json"))))["pos"]).reshape(-1, 3)
MIR = cKDTree(_raw).query(_raw * [-1, 1, 1])[1]  # MakeHuman's mirror partner of each vertex, exact
REF = LOCAL(base())


def graph(P=REF, sel=None):
    """The mesh's edges as a sparse graph of their lengths (mm) on P, only between vertices of sel when given."""
    e = EDGES if sel is None else EDGES[sel[EDGES].all(1)]
    G = coo_matrix((np.linalg.norm(P[e[:, 0]] - P[e[:, 1]], axis=1), (e[:, 0], e[:, 1])), shape=(VC, VC)).tocsr()
    return G + G.T


def along(src, P=REF, sel=None, limit=np.inf):
    """Each vertex's distance along the skin (sel) from the vertices src (bool or ids), mm."""
    idx = np.nonzero(src)[0] if np.asarray(src).dtype == bool else np.asarray(src)
    return dijkstra(graph(P, sel), indices=idx, min_only=True, limit=limit)


def _anchors(name):
    src = open(os.path.join(REPO, "crates/character_customisation/head/head_paint/src/lips.rs")).read()
    block = src[src.index(f"pub const {name}: [Anchor; 43] = ["):]
    block = block[: block.index("];")]
    out = []
    for m in re.finditer(r"vertices: \[(\d+), (\d+), (\d+)\], weights: \[([-\d.]+), ([-\d.]+), ([-\d.]+)\]", block):
        g = m.groups()
        out.append(([int(g[0]), int(g[1]), int(g[2])], [float(g[3]), float(g[4]), float(g[5])]))
    if len(out) != 43:
        raise SystemExit(f"{name}: {len(out)} anchors read, not 43")
    A = np.zeros((43, VC))
    for i, (v, w) in enumerate(out):
        A[i, v] += w
    return A


# the lip paint's curves as rows of weights over the 4,750 vertices (43 points each, from one corner to the other): its upper and lower
# borders and the upper and lower edges of the opening between the lips; their mean is the line between the lips on our heads
CURVES = {k: _anchors(k) for k in ("UPPER", "LOWER", "OPENING_UPPER", "OPENING_LOWER")}
OPENING = 0.5 * (CURVES["OPENING_UPPER"] + CURVES["OPENING_LOWER"])


def kotor_mesh(h):
    """KOTOR's head mesh in head-frame mm, and its triangles."""
    return LOCAL(head_array(h, "kotor_v").astype(float)), head_array(h, "kotor_f").astype(np.int64)


def lips(path):
    """A `sliders lips dump` file: each head's lips (or None)."""
    return json.load(open(need(path)))


def line_of(l, side):
    """One side's line between the lips as (x, y, z) per column, from the middle out to the corner (side 0 is +x)."""
    c = l["columns"][side]
    return np.array([[cc["x"], cc["line"][1], cc["line"][0]] for cc in c])


def read_dir(d, h):
    return LOCAL(f32(os.path.join(d, f"{h}.bin")))


def write_dir(d, h, P):
    os.makedirs(d, exist_ok=True)
    WORLD(P).astype(np.float32).tofile(os.path.join(d, f"{h}.bin"))

"""The skin the skull's sliders solve and the skin they hold still, on our merged vertices (skull_solve.py, skull_add.py)."""
import os
import numpy as np
from skull_lib import *


LOW_CHEEK = float(os.environ.get("LOW_CHEEK", "66"))


def masks():
    """From the shared base's zones and the jaw's parts. Held: the nose, the brows, the skin round the eyes, the forehead within 45 mm
    of the middle, the mouth, the chin, the jaw, the jaw's six parts and the neck. Solved: the cheeks, the sides, the skull and the
    back of the head and the forehead's outer part, above 75 mm under the eyes, without the ear's flap and the hidden insides, without the
    skin below LOW_CHEEK mm (66) under the eyes in front of the ear's line, skin facing down and skin within 6 mm of the jaw's parts."""
    Z = zones()[first]
    b = LOCAL(base()[first])
    os.environ.setdefault("JAWSET", "jn3")
    import jaw_lib
    jawpart = jaw_lib.lab[:N0] >= 1
    hid = u8("hidden").astype(bool)
    x, y, z = np.abs(b[:, 0]), b[:, 1], b[:, 2]
    ear = (x > 50) & (y > -45) & (y < 22) & (z > -118) & (z < -62)
    held = np.isin(Z, ["nose", "mouth", "chin", "jaw", "eye area", "around the eyes", "brows", "neck"]) | jawpart
    held |= (Z == "forehead") & (x < 45)
    # the skin below LOW_CHEEK mm (66) under the eyes in front of the ear's line belongs to the jaw ("jaw to cheek"), and skin facing down is the
    # jaw's underside; the skull's skin keeps 6 mm clear of the jaw's parts
    from scipy.spatial import cKDTree
    near_jaw = cKDTree(b[jawpart]).query(b)[0] < 6
    t = merged_tris()
    vn = np.zeros_like(b)
    fn = np.cross(b[t[:, 1]] - b[t[:, 0]], b[t[:, 2]] - b[t[:, 0]])
    for k in range(3):
        np.add.at(vn, t[:, k], fn)
    vn /= np.linalg.norm(vn, axis=1, keepdims=True) + 1e-12
    down = vn[:, 1] < -0.6
    solved = np.isin(Z, ["cheeks", "ears and sides", "skull and back", "forehead"]) & ~held & ~ear & ~hid & (y > -75)
    solved &= ((z < -55) | (y > -LOW_CHEEK)) & ~near_jaw & ~down
    return solved, held & ~hid, ear


def ear_flaps():
    """Each ear's flap and its root ring on our merged vertices, from the ear session's ears/ears_v4.json: [(ring, inner), ...]."""
    import json
    d = json.load(open(need(os.path.join(WEB, "ears", "ears_v4.json"))))
    out = []
    for sd in d["sides"]:
        ring = np.unique(group[np.array(sd["ring"])])
        inner = np.setdiff1d(np.unique(group[np.array(sd["inner"])]), ring)
        out.append((ring, inner))
    return out


SOLVED, HELD, EAR = masks()
FLAPS = ear_flaps()
# the ear's flap and the skin within EAR_ROOT mm (8) of its root ring are the ear's own construction, and their targets would be KOTOR's
# ear: they are not solved
EAR_ROOT = float(os.environ.get("EAR_ROOT", "8"))
_b = LOCAL(base()[first])
from scipy.spatial import cKDTree as _T
for _r, _i in FLAPS:
    SOLVED[_i] = False
    EAR[_i] = True
    SOLVED[_T(_b[_r]).query(_b)[0] < EAR_ROOT] = False

"""How rough the skull's skin is: on the skin the skull solves, each vertex's height along its normal over the skin smoothed over about 4 mm
(solving (I + 16 L) on the mesh, L weighted by 1 / edge length^2), minus that height smoothed over about 10 mm. A smooth surface reads near 0 there whatever its size or curve; dents,
streaks and lumps 5 to 15 mm across read high. Each head's roughness is the RMS of it, per region (skull_measure.py's regions plus the
cheek). A build is rougher than another where its RMS is 1.5 times the other's or more and at least FLOOR (0.3 mm), the
smallest roughness that showed as lumps in the pictures.

Usage: python -I skull_rough.py <out.json> name=<build dir> ...   (prints, per build, the median RMS per region and, against the first
build, the heads rougher by 1.5 times)"""
import json, os, sys
import numpy as np
from scipy.spatial import cKDTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skull_measure import *
from skull_solve_masks import SOLVED

out_f = sys.argv[1]
# below this RMS the skin reads smooth in the pictures: MakeHuman's own cheek reads 0.27 mm, and sk6's lumpy cheeks 0.39 mm
FLOOR = float(os.environ.get("FLOOR", "0.3"))
srcs = [a.split("=", 1) for a in sys.argv[2:]]
T = merged_tris()
hid = u8("hidden").astype(bool)
T = T[~hid[T].any(1)]
T = T[SOLVED[T].all(1)]
RG = ["cheek", "temple", "side over the ear", "top", "back", "below the ear"]


ALL = merged_tris()
ALL = ALL[~hid[ALL].any(1)]
_e = np.unique(np.sort(np.r_[ALL[:, [0, 1]], ALL[:, [1, 2]], ALL[:, [2, 0]]], 1), axis=0)
from scipy.sparse import coo_matrix, identity
from scipy.sparse.linalg import factorized
_b = LOCAL(base()[first])
_w = 1.0 / np.maximum(np.linalg.norm(_b[_e[:, 0]] - _b[_e[:, 1]], axis=1), 0.3) ** 2
_A = coo_matrix((np.r_[_w, _w], (np.r_[_e[:, 0], _e[:, 1]], np.r_[_e[:, 1], _e[:, 0]])), shape=(N0, N0)).tocsr()
_L = (coo_matrix((np.asarray(_A.sum(1)).ravel(), (np.arange(N0), np.arange(N0))), shape=(N0, N0)) - _A).tocsc()
SM4 = factorized((identity(N0, format="csc") + 16.0 * _L).tocsc())
SM10 = factorized((identity(N0, format="csc") + 100.0 * _L).tocsc())
_reg = region(_b)
x_, y_, z_ = np.abs(_b[:, 0]), _b[:, 1], _b[:, 2]
_reg[(_reg == "") & (z_ > -60) & (y_ < 5) & (y_ > -66) & (x_ > 30)] = "cheek"
_reg[~SOLVED] = ""


def rough(B):
    n = np.zeros_like(B)
    fn = np.cross(B[ALL[:, 1]] - B[ALL[:, 0]], B[ALL[:, 2]] - B[ALL[:, 0]])
    for k in range(3):
        np.add.at(n, ALL[:, k], fn)
    n /= np.linalg.norm(n, axis=1, keepdims=True) + 1e-12
    S = np.stack([SM4(B[:, c]) for c in range(3)], 1)
    h = np.einsum("ij,ij->i", n, B - S)
    r = h - SM10(h)
    return {g: float(np.sqrt((r[_reg == g] ** 2).mean())) if (_reg == g).sum() > 10 else None for g in RG}


from multiprocessing import Pool
res = {}
for nm, d in srcs:
    res[nm] = {h: rough(build(d, h)) for h in heads()}
json.dump(res, open(out_f, "w"))
first = srcs[0][0]
for nm, _ in srcs:
    print(f"{nm}: median RMS per region (mm): " + ", ".join(f"{g} {np.median([res[nm][h][g] for h in res[nm] if res[nm][h][g]]):.3f}" for g in RG))
    if nm != first:
        print("   rougher than " + first + " by 1.5 times or more, and 0.3 mm or more: " + ", ".join(
            f"{g} {sum(1 for h in res[nm] if res[nm][h][g] and res[first][h][g] and res[nm][h][g] > 1.5 * res[first][h][g] and res[nm][h][g] >= FLOOR)}" for g in RG))

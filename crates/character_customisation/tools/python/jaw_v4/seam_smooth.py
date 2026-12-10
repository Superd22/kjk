"""Smooths the finished build along the passage from the underside to the neck (David, 2026-11-24: "smooth out the crease we still have in our neck
transition"). The weight is 1 on the seam, where skin under the chin or under the jaw meets the neck, and fades to 0 at FADE mm (10) from it. The
smoothing is Taubin's (it does not shrink the surface), on the visible mesh, for a number of rounds.

`seam_smooth.py <coverage_targets.json> <set.npz> [rounds] [fade]`, without JAW_SPLIT: prints how far it moves the heads' own builds, the distance to
the targets per part before and after, and the extra bend along the seam. `seam_smooth.py export <coverage_targets.json> <set.npz> <round json>
[rounds] [fade]` adds the weights to viewer 2's round file. UNDER_CHIN=1 smooths the patch under the chin behind its bottom instead of the seam,
which is where the lumps that David called the crease in the neck transition sit."""
import sys, json
import numpy as np
from scipy.spatial import cKDTree
from scipy.sparse import coo_matrix, diags
from jaw_design_frame import TRIS, HIDDEN, N0

VT = TRIS[~HIDDEN[TRIS].any(1)]


def box_weights(ref, fade=10.0, box=(22.0, -124.0, -112.0, -24.0, 0.0)):
    """The weight for the patch under the chin, behind its bottom, where pmha02, sith_app and pmha04 had lumps (|x| under 22 mm, y -124 to -112,
    z -24 to 0), 1 inside it and fading to 0 at `fade` mm outside."""
    ax, y0, y1, z0, z1 = box
    out = np.maximum.reduce([np.abs(ref[:, 0]) - ax, y0 - ref[:, 1], ref[:, 1] - y1, z0 - ref[:, 2], ref[:, 2] - z1, np.zeros(len(ref))])
    w = np.clip(1 - out / fade, 0, 1)
    on = np.zeros(len(ref), bool); on[np.unique(VT)] = True
    return w * w * (3 - 2 * w) * on


def weights(lab, ref, fade=10.0):
    """The smoothing's weight per vertex: how near it lies to the seam between the underside (parts 4 and 5) and the neck (part 6)."""
    lt = cKDTree(ref[lab >= 1]); full = np.where(lab >= 1, lab, lab[lab >= 1][lt.query(ref)[1]])
    up = np.isin(full, [4, 5]); dn = full == 6
    # the seam is the middles of the visible edges that join the underside to the neck
    e = np.r_[VT[:, [0, 1]], VT[:, [1, 2]], VT[:, [2, 0]]]
    cross = e[(up[e[:, 0]] & dn[e[:, 1]]) | (dn[e[:, 0]] & up[e[:, 1]])]
    d = cKDTree(ref[cross].mean(1)).query(ref)[0]
    w = np.clip(1 - d / fade, 0, 1)
    on = np.zeros(len(ref), bool); on[np.unique(VT)] = True
    return w * w * (3 - 2 * w) * on


def pick(lab, ref, fade):
    """UNDER_CHIN=1 takes the patch under the chin, BOTH=1 the patch and the seam band together (each with its own fade: 6 mm for the patch, `fade`
    for the seam), and neither the seam band alone."""
    import os
    if os.environ.get("BOTH"): return np.maximum(box_weights(ref, 6.0), weights(lab, ref, fade))
    return box_weights(ref, fade) if os.environ.get("UNDER_CHIN") else weights(lab, ref, fade)


def operator(n):
    e = np.r_[VT[:, [0, 1]], VT[:, [1, 2]], VT[:, [2, 0]]]; e = np.r_[e, e[:, ::-1]]
    A = coo_matrix((np.ones(len(e)), (e[:, 0], e[:, 1])), shape=(n, n)).tocsr(); A.data[:] = 1
    return diags(1 / np.maximum(A.sum(1).A1, 1)) @ A


def smooth(v, w, W, rounds=6):
    v = v.copy(); w = w[:, None]
    for _ in range(rounds):
        v = v + 0.5 * w * (W @ v - v); v = v - 0.53 * w * (W @ v - v)
    return v


if __name__ == "__main__" and sys.argv[1] == "export":
    lab = np.array(json.load(open(sys.argv[2]))["label"])[:N0]; ref = np.load(sys.argv[3])["ref"][:N0]
    rounds = int(sys.argv[5]) if len(sys.argv) > 5 else 6; fade = float(sys.argv[6]) if len(sys.argv) > 6 else 10.0
    w = pick(lab, ref, fade); idx = np.flatnonzero(w > 0)
    tri = VT[np.isin(VT, idx).any(1)]
    r = json.load(open(sys.argv[4]))
    r["seam"] = {"rounds": rounds, "vertices": idx.tolist(), "weights": [round(float(x), 4) for x in w[idx]], "tris": tri.tolist()}
    json.dump(r, open(sys.argv[4], "w"))
    print(len(idx), "vertices,", len(tri), "triangles")
elif __name__ == "__main__":
    lab = np.array(json.load(open(sys.argv[1]))["label"])[:N0]
    z = np.load(sys.argv[2]); rounds = int(sys.argv[3]) if len(sys.argv) > 3 else 6; fade = float(sys.argv[4]) if len(sys.argv) > 4 else 10.0
    M, V, rest, Ts, ref = z["M"][:, :N0], z["values"], z["rest"][:, :N0], z["Ts"][:, :N0], z["ref"][:N0]
    w = pick(lab, ref, fade); W = operator(N0)
    print(f"{int((w > 0).sum())} vertices weighted, {int((w > 0.5).sum())} over half")
    names = ["chin", "jaw to cheek", "back of the jaw", "under the chin", "under the jaw", "neck"]
    before, after, moved = [], [], []
    for h in range(len(V)):
        b = rest[h] + np.tensordot(V[h], M, 1); a = smooth(b, w, W, rounds); t = rest[h] + Ts[h]
        before.append([np.linalg.norm(b - t, axis=1)[lab == p].mean() for p in range(1, 7)])
        after.append([np.linalg.norm(a - t, axis=1)[lab == p].mean() for p in range(1, 7)])
        moved.append(np.linalg.norm(a - b, axis=1).max())
    print("distance to the targets, median over heads (mm):")
    for p in range(6): print(f"  {names[p]:16s} {np.median([x[p] for x in before]):.2f} -> {np.median([x[p] for x in after]):.2f}")
    print(f"largest move per head: median {np.median(moved):.2f} mm, max {max(moved):.2f} mm")

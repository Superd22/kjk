"""Keeps the chin's bottom round whatever the sliders do (David, 2026-11-24, after Chin height at its top with Chin depth at its bottom made a beak).
A vertex's peak is the angle by which the triangles around it fall short of a flat 360 degrees: a cone's tip has a large one, a crisp edge a small one.
On KOTOR's free fits no vertex of the chin's region has more than 17 degrees, on the neutral head 8, and the beak 38. `round_peaks` moves every vertex of
the region whose peak is over the cap toward the mean of its ring, by a share that grows with how far it is over, round after round, so only real peaks
change.

`peak_round.py export <set.npz> <out round_<name>.json>` writes viewer 2's file. `peak_round.py <set.npz> <head> [cap]`, without JAW_SPLIT: prints the peaks and the shift of the heads' own builds, and the beak combinations before and
after."""
import sys
import numpy as np
from jaw_design_frame import TRIS, HIDDEN

VT = TRIS[~HIDDEN[TRIS].any(1)]


def region(ref):
    """The chin's bottom and corner and the skin around them, with every triangle of the vertex's fan visible."""
    n = len(ref); cnt = np.bincount(TRIS.ravel(), minlength=n); cv = np.bincount(VT.ravel(), minlength=n)
    return (cnt == cv) & (cnt > 0) & (np.abs(ref[:, 0]) < 30) & (ref[:, 1] < -98) & (ref[:, 1] > -128) & (ref[:, 2] > -20) & (ref[:, 2] < 35)


def peaks(v):
    s = np.zeros(len(v))
    for k in range(3):
        a, b, c = v[VT[:, k]], v[VT[:, (k + 1) % 3]], v[VT[:, (k + 2) % 3]]
        u, w = b - a, c - a
        np.add.at(s, VT[:, k], np.arccos(np.clip((u * w).sum(1) / np.linalg.norm(u, axis=1) / np.linalg.norm(w, axis=1), -1, 1)))
    return np.degrees(2 * np.pi - s)


_ring = None


def ring(n):
    global _ring
    if _ring is None or _ring[0] != n:
        from scipy.sparse import coo_matrix, diags
        e = np.r_[VT[:, [0, 1]], VT[:, [1, 2]], VT[:, [2, 0]]]; e = np.r_[e, e[:, ::-1]]
        A = coo_matrix((np.ones(len(e)), (e[:, 0], e[:, 1])), shape=(n, n)).tocsr(); A.data[:] = 1
        _ring = (n, diags(1 / np.maximum(A.sum(1).A1, 1)) @ A)
    return _ring[1]


def round_peaks(v, reg, cap=17.0, rounds=40, step=0.5):
    v = v.copy(); W = ring(len(v))
    for _ in range(rounds):
        p = peaks(v)
        w = np.clip((p - cap) / cap, 0, 1) * reg
        if not w.any(): break
        v = v + step * w[:, None] * (W @ v - v)
    return v


def export(ref, out, cap=17.0, rounds=40, step=0.5):
    """Viewer 2's file for the rounding: the region's merged vertices and every visible triangle that touches one (merged indices)."""
    import json
    reg = region(ref); idx = np.flatnonzero(reg)
    tri = VT[np.isin(VT, idx).any(1)]
    json.dump({"cap": cap, "rounds": rounds, "step": step, "region": idx.tolist(), "tris": tri.tolist()}, open(out, "w"))


if __name__ == "__main__" and sys.argv[1] == "export":
    from jaw_design_frame import N0
    export(np.load(sys.argv[2])["ref"][:N0], sys.argv[3])
elif __name__ == "__main__":
    from jaw_design_frame import N0
    z = np.load(sys.argv[1]); h = list(z["heads"]).index(sys.argv[2]); cap = float(sys.argv[3]) if len(sys.argv) > 3 else 17.0
    M, V, names = z["M"][:, :N0], z["values"], list(z["names"]); rest = z["rest"][:, :N0]; ref = z["ref"][:N0]
    reg = region(ref)
    shift, before, after = [], [], []
    for i in range(len(V)):
        b = rest[i] + np.tensordot(V[i], M, 1); a = round_peaks(b, reg, cap)
        shift.append(np.linalg.norm(a - b, axis=1).max()); before.append(peaks(b)[reg].max()); after.append(peaks(a)[reg].max())
    print(f"heads' own builds: largest peak {np.median(before):.0f} median / {max(before):.0f} max before, {np.median(after):.0f} / {max(after):.0f} after; "
          f"largest vertex shift {np.median(shift):.2f} mm median, {max(shift):.2f} max, {sum(s > 0.05 for s in shift)} heads moved more than 0.05 mm")
    v0 = np.array([1.0 if n == "Jaw base" else 0 for n in names])
    for c in ({"Chin height": "max", "Chin depth": "min"}, {"Chin height": "max", "Chin depth": "max"}, {"Chin depth": "min"}, {"Chin height": "max"}):
        v = v0.copy()
        for n, e in c.items(): k = names.index(n); v[k] = V[:, k].max() if e == "max" else V[:, k].min()
        b = rest[h] + np.tensordot(v, M, 1); a = round_peaks(b, reg, cap)
        print(f"{' + '.join(f'{n} {e}' for n, e in c.items()):38s} peak {peaks(b)[reg].max():4.0f} -> {peaks(a)[reg].max():4.0f}, largest shift {np.linalg.norm(a - b, axis=1).max():.2f} mm")


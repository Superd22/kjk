"""One head's outline from above, one small panel per cut (skull_measure.py's six planes), with KOTOR's outline and each build's, and the
gap per cut, side and part. The gap is the build's radius minus KOTOR's along skull_measure.py's rays (positive: our skin stands outside).
Each ray's point on the build is also named by the skin it lands on: the part of the skull's local sliders (skull_add.py's parts), and
whether the skull solves that skin or holds it (skull_solve_masks.py).

Usage: python -I skull_cuts.py <out.jpg> <head> name=<build dir> [name=<build dir> ...]   (a dir with <head>.npy from skull_solve.py SAVE_P)"""
import os, sys
import numpy as np
from scipy.spatial import cKDTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skull_measure import *
from skull_solve_masks import SOLVED, HELD
import matplotlib; matplotlib.use("Agg")
import matplotlib.pyplot as plt

out_f, h = sys.argv[1], sys.argv[2]
srcs = [a.split("=", 1) for a in sys.argv[3:]]
T = merged_tris()
hid = u8("hidden").astype(bool)
T = T[~hid[T].any(1)]
COLS = ["#1f77b4", "#d62728", "#2ca02c"]
ref = LOCAL(base()[first])
X, Y, Z = np.abs(ref[:, 0]), ref[:, 1], ref[:, 2]
PART = np.full(N0, "", dtype=object)
PART[(Y > -32) & (Y < 2) & (X > 38) & (Z > -55)] = "cheekbone"
PART[(Y >= -66) & (Y <= -32) & (X > 32) & (Z > -55)] = "lower cheek"
PART[(Y >= 2) & (Y < 48) & (X > 36) & (Z > -58) & (Z < -5)] = "temple"
PART[(Y > -45) & (Y < 25) & (Z <= -55) & (Z > -78) & (X > 45)] = "side of the face"

kv, kt, fl = kotor_surface(h)
builds = [(nm, np.load(os.path.join(d, f"{h}.npy")) if os.path.exists(os.path.join(d, f"{h}.npy")) else build(d, h)) for nm, d in srcs]
deg = np.degrees(ANG)
fig, axs = plt.subplots(2, 3, figsize=(15, 11), dpi=80)
lines = []
for ax, (pl, y) in zip(axs.ravel(), heights(h).items()):
    rk, sk = outline(kv, kt, y)
    for s in sk:
        ax.plot(s[:, 0], s[:, 1], "k", lw=2.2)
    pk = ray_points(rk)
    for (nm, B), c in zip(builds, COLS):
        rb, sb = outline(B, T, y)
        for s in sb:
            ax.plot(s[:, 0], s[:, 1], c, lw=1.2)
        g = rb - rk
        pb = np.c_[ray_points(rb)[:, 0], np.full(len(rb), y), ray_points(rb)[:, 1]]
        ok = np.isfinite(g) & (pk[:, 1] > EAR_Z)
        near = cKDTree(B).query(np.where(np.isfinite(pb), pb, 0))[1]
        for side, sg in (("left", 1), ("right", -1)):
            for part, (a, b) in PARTS.items():
                if pl == "eyes" and part != "side":
                    continue
                sel = ok & (sg * deg >= a) & (sg * deg < b)
                if not sel.any():
                    continue
                vv = near[sel]
                parts = {p: int((PART[vv] == p).sum()) for p in set(PART[vv]) if p}
                held = int(HELD[vv].sum()); solved = int(SOLVED[vv].sum())
                lines.append(f"{nm:>6} {pl:>9} {side:>5} {part:>6}: gap mean {np.mean(g[sel]):+5.1f} mm, largest {g[sel][np.argmax(np.abs(g[sel]))]:+5.1f} mm "
                             f"at {deg[sel][np.argmax(np.abs(g[sel]))]:+4.0f} deg; skin {solved} solved, {held} held, of {sel.sum()} rays; parts {parts}")
        # the gap drawn as ticks from KOTOR's outline, every 4 degrees
        for i in np.nonzero(ok)[0][::2]:
            if abs(g[i]) > 1.5:
                ax.annotate("", xy=ray_points(rb)[i], xytext=pk[i], arrowprops=dict(arrowstyle="-", color=c, lw=0.6))
    yk = pk[np.isfinite(rk) & (pk[:, 1] > EAR_Z - 10)]
    if len(yk):
        ax.set_xlim(-np.nanmax(np.abs(yk[:, 0])) - 12, np.nanmax(np.abs(yk[:, 0])) + 12)
        ax.set_ylim(EAR_Z - 15, np.nanmax(yk[:, 1]) + 10)
    ax.axhline(EAR_Z, color="0.7", lw=0.6, ls="--")
    ax.set_aspect("equal")
    ax.set_title(f"{pl} ({y:+.0f} mm from the eyes' line)", fontsize=12)
    ax.text(0.02, 0.02, "character's right", transform=ax.transAxes, fontsize=9, color="0.4")
    ax.text(0.98, 0.02, "character's left", transform=ax.transAxes, fontsize=9, color="0.4", ha="right")
fig.suptitle(f"{h} from above, front at the top: KOTOR black, " + ", ".join(f"{nm} {['blue', 'red', 'green'][i]}" for i, (nm, _) in enumerate(builds))
             + ".\nThin ticks join each outline to KOTOR's where they differ by over 1.5 mm. Dashed: the outline's end, 80 mm behind the eyes.", fontsize=12)
fig.tight_layout()
fig.savefig(out_f, dpi=80)
print(out_f)
print("\n".join(lines))

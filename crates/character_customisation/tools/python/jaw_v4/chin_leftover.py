"""Reads the chin's leftover of a slider set: `chin_leftover.py <set.npz of jaw_local.py> <design.npz whose Ts are the targets>`. Prints the chin-box leftover per vertex
(mean over heads and vertices), the median over heads, the per-head worst, and for each region of the chin (by |x| and z) the leftover and the first mode's direction."""
import sys
import numpy as np
z = np.load(sys.argv[1]); d = np.load(sys.argv[2])
M, values, Ts, ref, evalv = z["M"], z["values"], d["Ts"], d["ref"], z["evalv"]
pred = np.tensordot(values, M, 1)          # H x N x 3
R = Ts - pred
cx, cy, cz = ref[:, 0], ref[:, 1], ref[:, 2]
chin = (np.abs(cx) < 34) & (cy < -82) & (cz > -6)
ev = np.zeros(len(ref), bool); ev[evalv] = True
cm = chin & ev
n = np.linalg.norm(R, axis=2)
print(f"chin box vertices {cm.sum()}, leftover mean {n[:, cm].mean():.2f} mm, rms {np.sqrt((n[:, cm]**2).mean()):.2f}, per-head median {np.median(n[:, cm].mean(1)):.2f} mm, worst head {n[:, cm].mean(1).max():.2f}")
heads = list(d["heads"]); w = np.argsort(-n[:, cm].mean(1))[:5]
print("worst heads:", [(heads[i], round(float(n[i, cm].mean()), 2)) for i in w])
regs = {}
for xa, xb in [(0, 8), (8, 16), (16, 25), (25, 34)]:
    for za, zb in [(-6, 6), (6, 18), (18, 40)]:
        regs[f"|x| {xa}-{xb}, z {za}..{zb}"] = cm & (np.abs(cx) >= xa) & (np.abs(cx) < xb) & (cz >= za) & (cz < zb)
print(f"{'region':26s} verts  leftover  share   first mode (dir, share of region's variance)  centre")
tot = (n[:, cm] ** 2).sum()
for k, m in regs.items():
    if m.sum() < 3: continue
    X = R[:, m].mean(1)          # H x 3 mean residual of the region: the common movement
    Rm = R[:, m]; Xf = Rm.reshape(len(Rm), -1)
    u, s, vt = np.linalg.svd(Xf - 0, full_matrices=False)
    mode = vt[0].reshape(-1, 3); dirv = (mode * 1).mean(0); dirv /= np.linalg.norm(dirv) + 1e-12
    c = ref[m].mean(0)
    print(f"{k:26s} {m.sum():4d}  {n[:, m].mean():6.2f}   {100*(n[:, m]**2).sum()/tot:4.0f}%   dir {dirv.round(2)} share {100*s[0]**2/(s**2).sum():3.0f}%  at {c.round(0)}")

"""Ripple along the seam between the jaw and the neck, a fault reading of link 3 for David's crimple of 2026-11-24: the bump reading of
`relief.py` with one round of smoothing, over our vertices within 12 mm of the shared seam row of `pins.py`, under the jaw (lower than 75 mm below the eyes and
within 50 mm of the middle, which keeps the ears out), as its 95th percentile in mm.
`seam_ripple.py <scratch> <design.npz> ...` reads each head built from each design's sliders, and the free fits and today's builds."""
import sys, json, numpy as np
from scipy.spatial import cKDTree
import relief as R

S = sys.argv[1]
designs = {f.split("/")[-1][:-4]: np.load(f) for f in sys.argv[2:]}
z0 = next(iter(designs.values())); heads = list(z0["heads"]); ref = z0["ref"]
row = json.load(open(f"{S}/pins/row.json"))
band = cKDTree(ref[row["left"] + row["right"]]).query(ref)[0] < 12
band &= ~R.HIDDEN & (ref[:, 1] < -75) & (np.abs(ref[:, 0]) < 50)
ripple = lambda v: float(np.percentile(np.abs(R.relief(v, 1)[band]), 95))
rows = {"today": [ripple(z0["live"][h]) for h in range(len(heads))], "target": [ripple(z0["rest"][h] + z0["Ts"][h]) for h in range(len(heads))]}
for n, z in designs.items():
    rows[n] = [ripple(z["rest"][h] + np.tensordot(z["values"][h], z["M"], 1)) for h in range(len(heads))]
for n, v in rows.items():
    print(f"{n:16s} median {np.median(v):.3f}  90th {np.percentile(v, 90):.3f}  pmha02 {v[heads.index('pmha02')]:.3f}")

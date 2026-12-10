"""The jaw's stage table on every head: today's build, the target fit and the new sliders' build, each scored by how far its skin lies from
KOTOR's raw skin (median mm per part), its bumps (98th percentile of `relief.py`, one round, mm per part) and the triangles it turns over
against the rest build. `stage_table.py <scratch> <fits dir> <lambda> <sliders dir> <out.json> <head> ...`"""
import sys, json, numpy as np
from scipy.spatial import cKDTree
from common import obj, frame, D
from parts import split
from surface_gap import dense
import relief as R

S, FITS, LAM, SL, OUT = sys.argv[1:6]
out = {}
for h in sys.argv[6:]:
    kv, _, part = split(h, S)
    raw = np.fromfile(f"{D}/heads/{h}/kotor_v.bin", "<f8").reshape(-1, 3)
    rf = np.fromfile(f"{D}/heads/{h}/kotor_f.bin", "<u4").reshape(-1, 3).astype(int)
    rd = dense(frame(h, f"{S}/k0")(raw), rf, 16)
    kp = rd[cKDTree(rd).query(kv)[1]]
    rest = R.load(h, f"live:{S}/ceil/rest/{h}.bin", S)
    lab = None; row = {}
    for tag, path in (("today", f"live:{S}/ceil/live/{h}.bin"), ("fit", f"{FITS}/{h}_split0_l{LAM}.obj"), ("sliders", f"{SL}/{h}.obj")):
        v = R.load(h, path, S)
        if lab is None: lab = R.labels(h, S, v)
        d, _ = cKDTree(dense(v, R.TRIS)).query(kp)
        r = R.relief(v, 1)
        n0 = np.cross(rest[R.TRIS[:, 1]] - rest[R.TRIS[:, 0]], rest[R.TRIS[:, 2]] - rest[R.TRIS[:, 0]])
        n1 = np.cross(v[R.TRIS[:, 1]] - v[R.TRIS[:, 0]], v[R.TRIS[:, 2]] - v[R.TRIS[:, 0]])
        row[tag] = {"gap": [float(np.median(d[part == k])) if (part == k).any() else None for k in range(1, 7)],
                    "bumps": [float(np.percentile(np.abs(r[lab == k]), 98)) if (lab == k).any() else None for k in range(1, 7)],
                    "turned": int(((n0 * n1).sum(1) <= 0).sum())}
    out[h] = row
json.dump(out, open(OUT, "w"))

"""How far a mesh's skin lies from KOTOR's, part by part, on one head: `surface_gap.py <scratch> <head> <obj or "ours"> ...`. For each of
KOTOR's parts, the median and 90th percentile distance in mm from KOTOR's raw skin to the other mesh's surface. The parts are cut on
KOTOR's mesh subdivided twice, which is smoothed and lies up to 2 mm off the raw skin at edges, so its vertices are moved onto the raw
skin before they are measured."""
import sys, os, json, numpy as np
from parts import split, PARTS
from common import obj, frame, D
from scipy.spatial import cKDTree


def dense(v, t, k=10):
    """Points on every triangle at a barycentric grid of `k` steps, which is under 0.5 mm on these meshes."""
    a, b = np.meshgrid(np.arange(k + 1), np.arange(k + 1)); m = a + b <= k
    w = np.c_[a[m], b[m]] / k
    A, B, C = v[t[:, 0]], v[t[:, 1]], v[t[:, 2]]
    return (A[:, None] + w[None, :, :1] * (B - A)[:, None] + w[None, :, 1:] * (C - A)[:, None]).reshape(-1, 3)

if __name__ == "__main__":
    S, h = sys.argv[1:3]
    v, t, part = split(h, S)
    raw = np.fromfile(f"{D}/heads/{h}/kotor_v.bin", "<f8").reshape(-1, 3)
    rf = np.fromfile(f"{D}/heads/{h}/kotor_f.bin", "<u4").reshape(-1, 3).astype(int)
    rd = dense(frame(h, f"{S}/k0")(raw), rf, 16)
    v = rd[cKDTree(rd).query(v)[1]]
    for path in sys.argv[3:]:
        if path == "ours":
            z = np.load(f"{S}/ours/{h}.npz"); ov, ot = z["v"], z["t"]
        else:
            ov, ot = obj(path); ov = frame(h, f"{S}/k0")(ov)
        d, _ = cKDTree(dense(ov, ot)).query(v)
        row = [f"{np.median(d[part == k]):4.2f}/{np.percentile(d[part == k], 90):4.2f}" for k in range(1, 7)]
        print(f"{os.path.basename(path)[:22]:22s} " + "  ".join(row))
    print(" " * 23 + "  ".join(f"{p[:9]:>9s}" for p in PARTS[1:]))

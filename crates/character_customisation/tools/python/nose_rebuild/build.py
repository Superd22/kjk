"""Writes dumps of every head in viewer 2's layout (float32, world, 4,750 vertices): the root-only build plus a movement per head.

Usage: build.py <rebuild dir> <out.bin> <design.npz | fit>
"""
import json, sys
import numpy as np
S, out, src = sys.argv[1:4]
meta = json.load(open(f"{S}/targets/meta.json"))
group = np.array(meta["group"])
axes, scale = np.array(meta["frame"]["axes"]), meta["frame"]["scale"]
root = np.fromfile(f"{S}/root.bin", dtype="<f4").reshape(len(meta["heads"]), -1, 3).astype(float)
if src == "fit":
    lam = float(sys.argv[4])
    n = meta["merged"]
    X = np.array([np.fromfile(f"{S}/targets/{h}.f32", dtype="<f4").reshape(-1, n, 3) for h in meta["heads"]])
    D = X[:, 2 + meta["lambdas"].index(lam)] - X[:, 1]
else:
    d = np.load(src)
    D = np.einsum("hk,knc->hnc", d["values"], d["M"])
world = D @ axes / scale  # local mm to world metres
all_ = root + world[:, group, :]
all_.astype("<f4").tofile(out)
json.dump({"heads": meta["heads"]}, open(out.replace(".bin", ".json"), "w"))
print("wrote", out)

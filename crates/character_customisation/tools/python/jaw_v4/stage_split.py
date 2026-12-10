"""How far each stage's skin lies from KOTOR's raw skin on every head, part by part (median over heads of each head's median mm), for meshes
of any topology: `stage_split.py <scratch> <out.json> <tag>=<path template with {h}> ... -- <head> ...`. A path starting with `live:` is
viewer 2's build (`.bin`, 4,750 vertices); any other is an .obj in KOTOR's own coordinates. Faces come from the .obj, or from the merged
mesh for a `live:` path."""
import sys, json, numpy as np
from scipy.spatial import cKDTree
from common import obj, frame, D
from parts import split
from surface_gap import dense
import relief as R

S, OUT = sys.argv[1:3]
cut = sys.argv.index("--")
stages = [a.split("=", 1) for a in sys.argv[3:cut]]
heads = sys.argv[cut + 1:]
out = {}
for h in heads:
    kv, _, part = split(h, S)
    raw = np.fromfile(f"{D}/heads/{h}/kotor_v.bin", "<f8").reshape(-1, 3)
    rf = np.fromfile(f"{D}/heads/{h}/kotor_f.bin", "<u4").reshape(-1, 3).astype(int)
    rd = dense(frame(h, f"{S}/k0")(raw), rf, 16)
    kp = rd[cKDTree(rd).query(kv)[1]]
    out[h] = {}
    for tag, tpl in stages:
        path = tpl.format(h=h)
        if path.startswith("live:"):
            v, t = R.load(h, path, S), R.TRIS
        else:
            v, t = obj(path); v = frame(h, f"{S}/k0")(v)
        d, _ = cKDTree(dense(v, t)).query(kp)
        out[h][tag] = [float(np.median(d[part == k])) if (part == k).any() else None for k in range(1, 7)]
json.dump(out, open(OUT, "w"))
tags = [t for t, _ in stages]
print("median over heads, mm: chin, jaw to cheek, back of the jaw, under the chin, under the jaw, neck")
for tag in tags:
    print(f"{tag:14s}", " ".join(f"{np.median([out[h][tag][k] for h in heads if out[h][tag][k] is not None]):5.2f}" for k in range(6)))

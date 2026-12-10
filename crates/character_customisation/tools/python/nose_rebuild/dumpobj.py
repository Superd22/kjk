"""Writes .obj files (head frame, mm) of chosen heads from viewer dumps, with viewer 2's own triangles."""
import json, sys, numpy as np
S, out, heads = sys.argv[1], sys.argv[2], sys.argv[3].split(",")
m = json.load(open(f"{S}/targets/meta.json"))
ax, o, sc = np.array(m["frame"]["axes"]), np.array(m["frame"]["origin"]), m["frame"]["scale"]
import os
tris = np.fromfile(os.path.expanduser("~/.claude/tools/likeness-fit/hq/parallel/nosefold/data/web/triangles.bin"), "<u4").reshape(-1, 3)
for spec in sys.argv[4:]:
    name, f = spec.split("=")
    D = np.fromfile(f, "<f4").reshape(len(m["heads"]), -1, 3).astype(float)
    for h in heads:
        p = ((D[m["heads"].index(h)] - o) @ ax.T) * sc
        with open(f"{out}/{h}_{name}.obj", "w") as fo:
            fo.writelines(f"v {a:.4f} {b:.4f} {c:.4f}\n" for a, b, c in p)
            fo.writelines(f"f {a+1} {b+1} {c+1}\n" for a, b, c in tris)

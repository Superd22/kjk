"""One map per slider of the skin it moves, seen from the front on the heads' mean target (link 9, roadmap decision 81).
`JAW_SPLIT=<fits> slider_maps.py <design.npz> <out.png> [<old design.npz>]`, run from `top_face_v4_inputs`.

Each panel colours every vertex by how far the slider moves it at its largest value over the heads, in mm, and marks the handle with a
cross. With an old design, each slider that has the same name in both is drawn twice, the old one on the left."""
import sys, os
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jaw_v4")]
import numpy as np
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from jaw_design_frame import HIDDEN

NEW, OUT = sys.argv[1:3]
OLD = sys.argv[3] if len(sys.argv) > 3 else None
d = np.load(NEW)
o = np.load(OLD) if OLD else None
ref = d["target"].mean(0)
x, y, z = ref.T
show = ~HIDDEN & (z > -10) & (y > -30) & (y < 110) & (np.abs(x) < 70)
old_names = [str(n) for n in o["names"]] if o is not None else []
panels = []
for k, n in enumerate(str(n) for n in d["names"]):
    if n in old_names: panels.append((f"{n}, old", o, old_names.index(n)))
    panels.append((f"{n}, new" if o is not None else n, d, k))
cols = 6
rows = (len(panels) + cols - 1) // cols
fig, axs = plt.subplots(rows, cols, figsize=(3 * cols, 3.2 * rows))
for a in axs.ravel(): a.axis("off")
for a, (title, src, k) in zip(axs.ravel(), panels):
    mv = np.linalg.norm(src["M"][k], axis=1) * np.abs(src["values"][:, k]).max()
    a.scatter(x[show], y[show], c=mv[show], s=2, cmap="inferno", vmin=0, vmax=max(mv[show].max(), 1e-6))
    i = src["handles"][k][0]
    a.scatter([x[i], -x[i]], [y[i], y[i]], marker="+", s=60, c="cyan")
    a.set_title(f"{title}\nlargest {mv[show].max():.1f} mm", fontsize=8)
    a.set_aspect("equal")
plt.tight_layout()
plt.savefig(OUT, dpi=60)

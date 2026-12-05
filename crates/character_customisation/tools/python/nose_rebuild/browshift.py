import sys, json, numpy as np
S = sys.argv[1]; m = json.load(open(f"{S}/targets/meta.json")); ax, o, sc = np.array(m["frame"]["axes"]), np.array(m["frame"]["origin"]), m["frame"]["scale"]
L = lambda f: np.fromfile(f, "<f4").reshape(57, -1, 3).astype(float)
base = L(sys.argv[2]); loc = ((base - o) @ ax.T) * sc
sel = (loc[..., 1] >= 6) & (np.abs(loc[..., 0]) >= 12)
for a in sys.argv[3:]:
    n, f = a.split("="); d = np.where(sel, np.linalg.norm(L(f) - base, axis=2) * sc, 0)
    print(f"{n}: brow moved by the new sliders and the steps after them, largest {d.max():.2f} mm, heads over 0.25 mm {(d.max(1) > 0.25).sum()}")

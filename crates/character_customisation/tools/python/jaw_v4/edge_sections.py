"""Pictures of the jaw edge's cross-section on KOTOR and on each stage (link 8's ceiling picture): `edge_sections.py <scratch> <out.png> <head> ...`.
Each cut is across the stage's own jaw line at 30%, 50% and 70% of its lower edge, drawn around the line's own point, so the edges compare in shape."""
import sys, json, numpy as np, matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from common import obj, frame, load
from edge import cut
from lm import smooth_line
from parts import back_start

S, OUT = sys.argv[1:3]; heads = sys.argv[3:]
JK = json.load(open(f"{S}/lm.json"))
stages = [("KOTOR", None, "black"), ("free fit, penalty 1", ("fit1", "fits/{h}_split0_l1.obj"), "tab:green"), ("free fit, penalty 10 (the target)", ("fit10", "fits/{h}_split0_l10.obj"), "tab:olive"),
          ("18 sliders from penalty 10 (today)", ("g18", "g18/{h}.obj"), "tab:red"), ("18 sliders from penalty 1, split", ("s1", "gs_l1/{h}.obj"), "tab:blue")]


def section(v, t, J, side, frac):
    R = smooth_line(np.array(J[f"jaw_ridge_{side}"])[:, :3]); k = back_start(R, J[f"ear_bottom_{side}"])
    cum = np.r_[0, np.cumsum(np.linalg.norm(np.diff(R, axis=0), axis=1))]; i = int(np.searchsorted(cum, frac * cum[k]))
    tan = R[min(i + 4, len(R) - 1)] - R[max(i - 4, 0)]; p = R[i]
    c = cut(v, t, p, tan)
    if c is None: return None
    L, s = c; u = tan / np.linalg.norm(tan); a = np.cross(u, np.eye(3)[np.argmin(np.abs(u))]); a /= np.linalg.norm(a); b = np.cross(u, a)
    q = (L - p) @ np.c_[a, b]; m = np.abs(s) < 25
    q = q[m]
    # a fixed orientation: the cheek side up
    if q[np.argmax(s[m]), 1] < q[np.argmin(s[m]), 1]: q[:, 1] *= -1
    return q


fig, axes = plt.subplots(len(heads), 3, figsize=(15, 5 * len(heads)))
axes = np.atleast_2d(axes)
for r, h in enumerate(heads):
    for c, frac in enumerate((0.3, 0.5, 0.7)):
        ax = axes[r][c]
        for name, st, col in stages:
            if st is None:
                v, t = load(h, f"{S}/k0", f"{S}/k1all"); J = JK[h]
            else:
                v, t = obj(f"{S}/" + st[1].format(h=h)); v = frame(h, f"{S}/k0")(v); J = json.load(open(f"{S}/lmS_{st[0]}/lm.json"))[h]
            q = section(v, t, J, "left", frac)
            if q is not None: ax.plot(q[:, 0], q[:, 1], color=col, lw=2.2 if st is None else 1.4, label=name)
        ax.set_aspect("equal"); ax.set_title(f"{h}, {int(frac * 100)}% along the lower edge"); ax.grid(alpha=.3)
        if r == 0 and c == 0: ax.legend(fontsize=7)
plt.tight_layout(); plt.savefig(OUT, dpi=75)

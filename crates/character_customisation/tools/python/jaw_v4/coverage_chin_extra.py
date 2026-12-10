"""Two more descriptors for the chin's coverage check (David, 2026-11-24: a cleft and the chin's width will be required). Read on KOTOR's flat
subdivided meshes (`flat/k1all`, which keep the raw skin, so a groove is not smoothed away), with the landmarks of `lm.json`.
- Width: on level slices at 45%, 60% and 75% of the chin's height, the width in mm of the chin's front arc that lies within 5, 10 and 15 mm of its
  front-most point. Noise: the arc's half on the head's left against the half on its right.
- Cleft: on the same slices, how far the middle lies behind the mean of the skin 3 mm to each side of it, in mm. Noise: the mirror line moved by 0.5 mm.
`coverage_chin_extra.py <scratch> <out.json>` writes one row per head."""
import sys, json, numpy as np
from common import obj, frame, slice_plane, chain, LEFT_OUT, names

S, OUT = sys.argv[1:3]
J = json.load(open(f"{S}/lm.json")); out = {}


def arc(L, xm, depth):
    """The part of the chain around its front-most point near the middle that lies within `depth` of that point, as an array, or None."""
    near = np.where(np.abs(L[:, 0] - xm) < 4)[0]
    if len(near) == 0: return None
    i = near[np.argmax(L[near, 2])]; zf = L[i, 2]
    a = b = i
    while a > 0 and L[a - 1, 2] > zf - depth: a -= 1
    while b < len(L) - 1 and L[b + 1, 2] > zf - depth: b += 1
    return L[a:b + 1] if b > a else None


def z_at(L, x):
    o = np.argsort(L[:, 0]); return float(np.interp(x, L[o, 0], L[o, 2], left=np.nan, right=np.nan))


for h in names():
    if "." in h or "chin" in LEFT_OUT.get(h, ()): continue
    v, t = obj(f"{S}/flat/k1all/{h}_kotor.obj")
    P = J[h]; xm = P["mirror_x"]; cb = np.array(P["chin_bottom"]); fold = np.array(P["chin_fold"]) if P.get("chin_fold") is not None else np.array(P["chin_front"]) + [0, 10, 0]
    row = {"width": [], "half_gap": [], "cleft": [], "cleft_moved": []}
    for f in (0.45, 0.6, 0.75):
        y = cb[1] + f * (fold[1] - cb[1]); best = None
        for L in chain(slice_plane(v, t, np.array([0, 1.0, 0]), y)):
            if np.abs(L[:, 0] - xm).min() < 4 and (best is None or L[:, 2].max() > best[:, 2].max()): best = L
        w, g = [], []
        for d in (5.0, 10.0, 15.0):
            A = arc(best, xm, d) if best is not None else None
            if A is None: w.append(np.nan); g.append(np.nan); continue
            w.append(A[:, 0].max() - A[:, 0].min()); g.append(abs((xm - A[:, 0].min()) - (A[:, 0].max() - xm)))
        row["width"].append(w); row["half_gap"].append(g)
        A = arc(best, xm, 12.0) if best is not None else None
        for key, x0 in (("cleft", xm), ("cleft_moved", xm + 0.5)):
            row[key].append(np.nan if A is None else 0.5 * (z_at(A, x0 + 3) + z_at(A, x0 - 3)) - z_at(A, x0))
    out[h] = row
json.dump(out, open(OUT, "w"), default=float)
W = np.array([out[h]["width"] for h in out], float)  # heads x heights x depths
G = np.array([out[h]["half_gap"] for h in out], float)
C = np.array([out[h]["cleft"] for h in out], float); Cm = np.array([out[h]["cleft_moved"] for h in out], float)
print(len(out), "heads")
for j, d in enumerate((5, 10, 15)):
    for i, f in enumerate(("45%", "60%", "75%")):
        x = W[:, i, j]; print(f"width of the front arc within {d:2d} mm of its front, at {f}: mean {np.nanmean(x):5.1f} mm  spread {np.nanstd(x):4.1f}  noise {np.nanmedian(G[:, i, j]):4.2f}  heads {int(np.isfinite(x).sum())}")
for i, f in enumerate(("45%", "60%", "75%")):
    x = C[:, i]; print(f"cleft depth at {f}: mean {np.nanmean(x):5.2f} mm  spread {np.nanstd(x):4.2f}  noise {np.nanmedian(np.abs(C[:, i] - Cm[:, i])):4.2f}  heads {int(np.isfinite(x).sum())}  deeper than 0.5 mm on {int((x > 0.5).sum())}")

"""Which next step a solved nose set calls for: widen a range, tweak a slider or add one (the triage of 2026-11-25).

For each head, the leftover is the nose's target minus the head built with the set's solved values (as in leftover.py).
widen   per slider: the heads whose value sits at a limit, and how much of their leftover points along the slider's own movement.
tweak   per slider: how much of the leftover inside its support grows with its value over the heads (the leftover regressed on the value,
        vertex by vertex, inside the support). That share is a correction of the slider's own shape.
add     per part (nose_add.py's PARTS): what is left after the tweaks, its size and the share of its first pattern.
Usage: python -I triage.py <scratch dir> <set tag, as b_sn_<tag>> <solve json> <sliders dir of the kit>"""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
S, tag, sol_f = sys.argv[1:4]
R3 = "/private/tmp/claude-501/-Users-david-perso-kjk/6d717032-b5f8-4e19-a95f-347008f7a341/scratchpad/rebuild3"
M = json.load(open(need(f"{R3}/targets/meta.json")))
AX, O, SC = np.array(M["frame"]["axes"]), np.array(M["frame"]["origin"]), M["frame"]["scale"]
n = M["merged"]
first = np.fromfile(need(os.path.join(INPUT, "first.bin")), np.uint32).astype(np.int64)
Z = zones()
pose = np.isin(Z, ["forehead", "brows", "around the eyes", "cheeks", "jaw"])
X = {h: np.fromfile(need(f"{R3}/targets/{h}.f32"), "<f4").reshape(-1, n, 3).astype(float) for h in M["heads"]}
rm = np.mean([X[h][1] for h in M["heads"]], 0)
w = np.clip((rm[:, 1] + 8) / 6, 0, 1); w = (w * w * (3 - 2 * w))[:, None]
weight = np.array(M["zone"], float) * ~np.array(M["hidden"], bool) * ~np.array(M["held"], bool)
on = weight > 0.02
L = []
for h in M["heads"]:
    T = w * X[h][0] + (1 - w) * np.fromfile(need(f"{R3}/targets/{h}.clean.f32"), "<f4").reshape(n, 3)
    p, q = f32(f"{S}/b_{tag}/{h}.bin"), f32(f"{S}/b_starts/{h}.bin")
    R, t = rigid(p[pose], q[pose])
    L.append((T - ((((p @ R.T + t) - O) @ AX.T) * SC)[first]) * weight[:, None])
L = np.array(L)
tot = (L[:, on] ** 2).sum()
print(f"leftover RMS {np.sqrt((L[:, on] ** 2).sum(2).mean()):.2f} mm; shared by all heads {np.sqrt((L.mean(0)[on] ** 2).sum(1).mean()):.2f} mm")
sol = json.load(open(need(sol_f)))
vals = sol["values"]; keys = sorted({k for v in vals.values() for k in v})
meta = {f"{m['feature']}:{m['name']}": m for m in json.load(open(need(f"{S}/b_starts_mh/meta.json")))["meta"]}
jobs = json.load(open(need(f"{S}/jobs_resp.json")))
zero = f32(f"{S}/resp/j0000.bin")
var = L - L.mean(0)
rows = []
for k in keys:
    v = np.array([vals[h].get(k, 0.0) for h in M["heads"]])
    f, name = k.split(":", 1)
    j = [x for x in jobs if x["label"] == f"{f}__{name}__1"]
    if not j: continue
    mv = ((f32(f"{S}/resp/{j[0]['name']}.bin") - zero) @ AX.T * SC)[first]
    sup = np.linalg.norm(mv, axis=1) > 0.1 * np.linalg.norm(mv, axis=1).max()
    sup &= on
    lo, hi = (-1, 1) if f.startswith("mh") else (meta[k]["low"], meta[k]["high"])
    at = np.abs(v - lo) < 1e-3 * (hi - lo) + 1e-6
    at |= np.abs(v - hi) < 1e-3 * (hi - lo) + 1e-6
    at &= np.abs(v) > 1e-6
    along = 0.0
    if at.any():
        u = mv[sup].ravel(); u = u / (np.linalg.norm(u) + 1e-12)
        r = var[at][:, sup].reshape(at.sum(), -1) + L.mean(0)[sup].ravel()
        along = float(((r @ u) ** 2).sum() / max((r ** 2).sum(), 1e-12))
    vc = v - v.mean()
    if (vc ** 2).sum() < 1e-9: continue
    beta = np.einsum("h,hvc->vc", vc, var[:, sup]) / (vc ** 2).sum()
    explained = float(((vc[:, None, None] * beta[None]) ** 2).sum() / tot)
    rows.append((k, int(at.sum()), along, explained, int(sup.sum())))
    var[:, sup] -= vc[:, None, None] * beta[None]
print("\nwiden: sliders at a limit on 5 or more heads (heads, share of their leftover along the slider's own movement)")
for r in sorted(rows, key=lambda r: -r[1]):
    if r[1] >= 5: print(f"  {r[0]:45s} {r[1]:3d} heads  {r[2]:.0%}")
print("\ntweak: share of the whole leftover that a correction of the slider's own shape would remove")
for r in sorted(rows, key=lambda r: -r[3])[:10]:
    print(f"  {r[0]:45s} {r[3]:.1%}")
print(f"\n  all tweaks together: {sum(r[3] for r in rows):.0%} of the leftover")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "nose_add.py")).read()
PARTS = eval(src.split("PARTS = [")[1].split("\n]\n")[0].join(["[", "]"]).replace("# name, hint, |x| range, y range, z range", ""))
print("\nadd: what is left after the tweaks, per part (RMS over heads in mm, share of its first pattern)")
left = var
for part in PARTS + [("outside every part", "", None, None, None)]:
    if part[2] is None:
        sel = on.copy()
        for p2 in PARTS:
            xr, yr, zr = p2[2:]
            sel &= ~((np.abs(rm[:, 0]) >= xr[0]) & (np.abs(rm[:, 0]) <= xr[1]) & (rm[:, 1] >= yr[0]) & (rm[:, 1] <= yr[1]) & (rm[:, 2] >= zr[0]) & (rm[:, 2] <= zr[1]))
    else:
        xr, yr, zr = part[2:]
        sel = on & (np.abs(rm[:, 0]) >= xr[0]) & (np.abs(rm[:, 0]) <= xr[1]) & (rm[:, 1] >= yr[0]) & (rm[:, 1] <= yr[1]) & (rm[:, 2] >= zr[0]) & (rm[:, 2] <= zr[1])
    A = left[:, sel].reshape(len(L), -1)
    sv = np.linalg.svd(A, compute_uv=False)
    print(f"  {part[0]:28s} {np.sqrt((left[:, sel] ** 2).sum(2).mean()):.2f} mm over {sel.sum()} vertices, first pattern {sv[0] ** 2 / (sv ** 2).sum():.0%}, second {sv[1] ** 2 / (sv ** 2).sum():.0%}")

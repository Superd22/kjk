"""Which next step a solved set of the top of the face calls for: widen a range, tweak a slider or add one (triage.py's three readings, on
the top of the face's targets and parts, top_lib.py and top_add.py).

The leftover of each head is its target minus its build with the set's solved values (<run>/b_s), below its hairline.
widen   per slider: the heads whose value sits at a limit, and how much of their leftover points along the slider's own movement.
tweak   per slider: how much of the leftover inside its support grows with its value over the heads (the leftover regressed on the
        value, vertex by vertex, inside the support). That share is a correction of the slider's own shape.
add     per part: what is left after the tweaks, its size and the share of its first pattern.
Usage: python -I top_triage.py <run dir of top_run.sh>   (env TOPSET, TOPDIR as for top_solve.py)"""
import json, os, re, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from top_lib import *
from top_add import lab, PARTS

R = sys.argv[1]
bm = json.load(open(need(os.path.join(R, "b_s", "meta.json"))))
km = [f"{m['feature']}:{m['name']}" for m in bm["meta"]]
meta = {f"{m['feature']}:{m['name']}": m for m in bm["meta"]}
L, K = [], []
for h in THEADS:
    vals = dict(zip(km, bm["values"][h]))
    L.append(target(h)[vid] - ext_all(f32(os.path.join(R, "b_s", f"{h}.bin")), extra_for(vals))[vid])
    K.append(below_hairline(h))
L, K = np.array(L), np.array(K)
L = L * K[..., None]
on = K.any(0)
tot = (L ** 2).sum()
print(f"leftover RMS {np.sqrt((L ** 2).sum(2).sum() / K.sum()):.2f} mm; shared by all heads {np.sqrt((L.mean(0) ** 2).sum(1).mean()):.2f} mm")
sol = json.load(open(need(os.path.join(R, "sol.json"))))["values"]
jobs = json.load(open(need(os.path.join(R, "jobs_resp.json"))))
zero = f32(os.path.join(R, "resp", "j0000.bin"))
var = L - L.mean(0)
rows = []
seen = set()
for j in jobs:
    if j["label"] == "zero":
        continue
    f, name, v1 = j["label"].split("__")
    key = f"{f}:{name}"
    if key not in sol[THEADS[0]] or (f.startswith("mh") and v1 != "1"):
        continue
    stem = re.sub(r" \((left|right)\)$", "", key)
    if stem in seen:
        continue
    seen.add(stem)
    v = np.array([sol[h].get(key, 0.0) for h in THEADS])
    mv = ext_move_all(f32(os.path.join(R, "resp", j["name"] + ".bin")) - zero, EXTRA.get(key, np.zeros((NS, 3))))[vid]
    mg = np.linalg.norm(mv, axis=1)
    sup = mg > 0.1 * mg.max()
    lo, hi = meta[key]["low"], meta[key]["high"]
    if f.startswith("mh"):
        lo, hi = (-1.0 if lo < 0 else 0.0), 1.0
    at = (np.abs(v - lo) < 1e-3 * (hi - lo) + 1e-6) | (np.abs(v - hi) < 1e-3 * (hi - lo) + 1e-6)
    at &= np.abs(v) > 1e-6
    along = 0.0
    if at.any():
        u = mv[sup].ravel(); u = u / (np.linalg.norm(u) + 1e-12)
        r = L[at][:, sup].reshape(at.sum(), -1)
        along = float(((r @ u) ** 2).sum() / max((r ** 2).sum(), 1e-12))
    vc = v - v.mean()
    if (vc ** 2).sum() < 1e-9:
        continue
    coef = np.tensordot(vc, var[:, sup], (0, 0)) / (vc ** 2).sum()
    gain = float(((np.einsum("h,nk->hnk", vc, coef)) ** 2).sum() / tot)
    rows.append((stem, int(at.sum()), along, gain))
print("\nwiden: sliders at a limit on 5 or more heads (heads, share of their leftover along the slider)")
for r in sorted(rows, key=lambda r: -r[1]):
    if r[1] >= 5:
        print(f"  {r[0]:55s} {r[1]:3d} heads  {r[2]:.0%}")
print("\ntweak: the share of the whole leftover a correction of the slider's own shape would remove (the largest ten)")
for r in sorted(rows, key=lambda r: -r[3])[:10]:
    print(f"  {r[0]:55s} {r[3]:.1%}")
print("\nadd: per part, what is left (RMS over heads, mm) and the share of its first pattern")
for p in range(1, len(PARTS) + 1):
    sel = lab[vid] == p
    X = var[:, sel].reshape(len(L), -1)
    s = np.linalg.svd(X, compute_uv=False)
    print(f"  {PARTS[p - 1]:45s} {np.sqrt((X ** 2).sum() / max(K[:, sel].sum(), 1)):.2f} mm, first pattern {s[0] ** 2 / (s ** 2).sum():.0%}")

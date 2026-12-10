"""Which next step a solved skull set calls for, as triage.py asks it for the nose: widen a range, correct a slider's shape, or add one.

The leftover of each head is read as skull_add.py reads it: from each solved vertex of the finished build to KOTOR's surface along KOTOR's
normal, where the match is within 12 mm and the normals agree, with skin a bald reference filled counted at 0.2.
widen   per slider: the heads whose value sits within 2% of a limit of its range.
tweak   per slider: how much of the leftover where the slider moves grows with its value over the heads (the leftover regressed on the
        value, vertex by vertex). That share is a correction of the slider's own shape.
add     per part (skull_add.py's parts, plus the top and the back of the head): the leftover's size there, how much of it every head
        shares, and the share of its first pattern.

Usage: python -I skull_triage.py <build dir> <sol.json> <sliders.json of the kit's skull_add, or -> <resp dir>"""
import json, os, sys
import numpy as np
from scipy.spatial import cKDTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skull_measure import *
from skull_solve_masks import SOLVED

bdir, sol_f, sl_f, resp = sys.argv[1:5]
names = heads()
sv = np.nonzero(SOLVED)[0]
T = merged_tris()
hid = u8("hidden").astype(bool)
T = T[~hid[T].any(1)]
L, W = [], []
for h in names:
    v, t, fl = kotor_surface(h)
    S = Surface(v, t, 0.7)
    sfill = fl[cKDTree(v).query(S.p)[1]] if fl is not None else np.zeros(len(S.p), bool)
    P = build(bdir, h)
    vn = np.zeros_like(P)
    fn = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    for k in range(3):
        np.add.at(vn, T[:, k], fn)
    vn /= np.linalg.norm(vn, axis=1, keepdims=True) + 1e-12
    d, i = S.tree.query(P[sv])
    n = S.n[i]
    L.append(np.einsum("ij,ij->i", S.p[i] - P[sv], n)[:, None] * n)
    W.append(np.where(sfill[i], 0.2, 1.0) * (d < 12) * (np.einsum("ij,ij->i", vn[sv], n) > 0.5))
L, W = np.array(L), np.array(W)
rms = np.sqrt((W[:, :, None] * L ** 2).sum() / W.sum() / 1)
shared = (W[:, :, None] * L).sum(0) / np.maximum(W.sum(0), 1e-9)[:, None]
print(f"leftover RMS {rms:.2f} mm; shared by all heads {np.sqrt((np.linalg.norm(shared, axis=1) ** 2 * W.mean(0)).sum() / W.mean(0).sum()):.2f} mm")

sol = json.load(open(sol_f))["values"]
meta = {f"{m['feature']}:{m['name']}": m for m in json.load(open(os.path.join(resp, "meta.json")))["meta"]}
jobs = json.load(open(os.path.join(resp, "..", "jobs_resp.json")))
zero = build(resp, "j0000")
print("\nwiden (heads within 2% of a limit):")
for k in sorted(next(iter(sol.values()))):
    m = meta.get(k)
    if not m:
        continue
    lo, hi = m["low"], m["high"]
    x = np.array([sol[h][k] for h in names])
    at = int(((x - lo) < 0.02 * (hi - lo)).sum() + ((hi - x) < 0.02 * (hi - lo)).sum())
    if at:
        print(f"  {k}: {at} heads")
print("\ntweak (share of the leftover where the slider moves that grows with its value):")
for j in jobs:
    if j["label"] == "zero":
        continue
    f, nm, v = j["label"].split("__")
    if float(v) < 0 and f.startswith("mh"):
        continue
    key = f"{f}:{nm}"
    mv = np.linalg.norm((build(resp, j["name"]) - zero)[sv], axis=1)
    sup = mv > 0.2 * mv.max()
    x = np.array([sol[h].get(key, 0.0) for h in names])
    if x.std() < 1e-9 or not sup.any():
        continue
    xc = (x - x.mean())[:, None, None]
    Ls = L[:, sup]; Ws = W[:, sup]
    beta = (xc * Ls * Ws[:, :, None]).sum(0) / np.maximum((xc ** 2 * Ws[:, :, None]).sum(0), 1e-9)
    tot = (Ws[:, :, None] * (Ls - (Ws[:, :, None] * Ls).sum(0) / np.maximum(Ws.sum(0), 1e-9)[:, None]) ** 2).sum()
    part = (Ws[:, :, None] * (xc * beta[None]) ** 2).sum()
    print(f"  {key}: {part / max(tot, 1e-9):.0%}")
print("\nadd (per part: leftover RMS, the share every head shares, the share of the first pattern of the rest):")
ref = LOCAL(base()[first])[sv]
X, Y, Z = np.abs(ref[:, 0]), ref[:, 1], ref[:, 2]
PARTS = {"cheekbone": (Y > -32) & (Y < 2) & (X > 38) & (Z > -55), "lower cheek": (Y >= -66) & (Y <= -32) & (X > 32) & (Z > -55),
         "temple": (Y >= 2) & (Y < 48) & (X > 36) & (Z > -58) & (Z < -5), "side in front of the ear": (Y > -45) & (Y < 25) & (Z <= -55) & (Z > -78) & (X > 45),
         "below the ear": (Y >= -75) & (Y <= -45) & (Z <= -55) & (Z > -118) & (X > 28), "top": Y >= 60, "back": (Z <= -120) & (Y < 60)}
for p, sel in PARTS.items():
    Lp, Wp = L[:, sel], W[:, sel]
    if Wp.sum() == 0:
        continue
    r = np.sqrt((Wp[:, :, None] * Lp ** 2).sum() / Wp.sum())
    sh = (Wp[:, :, None] * Lp).sum(0) / np.maximum(Wp.sum(0), 1e-9)[:, None]
    var = (Lp - sh[None]) * np.sqrt(Wp)[:, :, None]
    s = np.linalg.svd(var.reshape(len(names), -1), compute_uv=False)
    print(f"  {p}: {r:.2f} mm; shared {np.sqrt((np.linalg.norm(sh, axis=1) ** 2 * Wp.mean(0)).sum() / Wp.mean(0).sum()):.2f} mm; first pattern {s[0] ** 2 / (s ** 2).sum():.0%}")

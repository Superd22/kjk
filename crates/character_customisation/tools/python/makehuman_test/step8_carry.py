"""Step 8: what could carry the start shapes. Measures only, builds nothing.

For each head, the target is its start shape (web/starts_all.bin) lined up on the shared base by a turn and a shift fitted on the face skin,
as in step 1. On the 21 haired heads that have a bald reference (decision 71, top_face_v4_inputs/bald/ref), the skull and the back of the
head are taken from that reference instead, so hair cannot pull the skull up. The reference is brought onto the start by a scale, a turn
and a shift fitted on its real skin in the face zones.

Each slider set is then fitted to (target - base) by bounded least squares with a light pull toward 0, on the skin vertices of every zone
but the eye's own area. The movements are raw offsets added to the base, with no smoothing, because this step only measures.
Sets:
mh        MakeHuman's head shape (17), forehead (4), cheek (8), neck (10) and ear (22) sliders, each side its own column from 0 to 1, and its
          16 macro targets from -1 to 1. Offsets times 0.96.
flame10   FLAME's first 10 shapes, from -3 to 3. Likewise flame20 and flame40.
What is left is reported per zone in mm: the median over the heads of each head's mean, and the worst head's mean.

Usage: python -I step8_carry.py <out.json>"""
import json, os, sys
import numpy as np
from scipy.optimize import lsq_linear
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
sys.path.insert(0, LF)
from head import Head

out_f = sys.argv[1]
B, S, names, Z = base(), starts(), heads(), zones()
skin = u8("skin").astype(bool)
first = np.fromfile(need(os.path.join(INPUT, "first.bin")), np.uint32).astype(np.int64)
group = np.fromfile(need(os.path.join(INPUT, "group.bin")), np.uint32).astype(np.int64)
face = np.isin(Z, ["forehead", "brows", "around the eyes", "nose", "cheeks", "mouth", "chin", "jaw"])
fit_v = skin & (Z != "eye area") & (Z != "hidden")
BALD = os.path.join(DATA, "top_face_v4_inputs/bald/ref")
haired = {f[:-8] for f in os.listdir(need(BALD)) if f.endswith("_ref.bin")}


def similarity(src, dst):
    ms, md = src.mean(0), dst.mean(0)
    a, b = src - ms, dst - md
    U, sig, Vt = np.linalg.svd(a.T @ b)
    d = np.sign(np.linalg.det(Vt.T @ U.T))
    D = np.diag([1, 1, d])
    R = Vt.T @ D @ U.T
    s = (sig * np.diag(D)).sum() / (a ** 2).sum()
    return s, R, md - s * ms @ R.T


targets = []
for i, h in enumerate(names):
    R, t = rigid(S[i][face], B[face])
    T = S[i] @ R.T + t
    if h in haired:
        ref = np.fromfile(need(f"{BALD}/{h}_ref.bin"), np.float64).reshape(-1, 3)[group]
        real = np.fromfile(need(f"{BALD}/{h}_real.bin"), np.uint8).astype(bool)[group]
        sel = real & face & skin
        s, Rr, tr = similarity(ref[sel], T[sel])
        refT = s * ref @ Rr.T + tr
        sk = Z == "skull and back"
        T[sk] = refT[sk]
    targets.append(T - B)

H = Head(os.path.join(DATA, "likeness"))
mh_cols, mh_lo, mh_hi = [], [], []
for m in H.modifiers:
    if m["group"] not in ("head", "forehead", "cheek", "neck", "ears"):
        continue
    for side in ("neg", "pos"):
        if m[side] >= 0:
            mh_cols.append(H.dense(m[side]) * MH_SCALE); mh_lo.append(0.0); mh_hi.append(1.0)
for name, ti in H.macro_index.items():
    mh_cols.append(H.dense(ti) * MH_SCALE); mh_lo.append(-1.0); mh_hi.append(1.0)
F = np.load(need(os.path.join(DATA, "flame/targets.npz")))["deltas"]
sets = {"mh": (np.array(mh_cols), np.array(mh_lo), np.array(mh_hi))}
for k in (10, 20, 40):
    sets[f"flame{k}"] = (F[:k], -3 * np.ones(k), 3 * np.ones(k))
print({k: len(v[0]) for k, v in sets.items()}, f"{len(haired)} haired heads take their bald skull")

res = {"none": {}, **{k: {} for k in sets}}
for i, h in enumerate(names):
    d = targets[i]
    for z in ZONE_ORDER:
        res["none"].setdefault(z, []).append(float(np.linalg.norm(d[Z == z], axis=1).mean() * 1000) if (Z == z).any() else np.nan)
    for k, (C, lo, hi) in sets.items():
        A = C[:, fit_v].reshape(len(C), -1).T
        Am = np.vstack([A, np.sqrt(1e-6) * np.eye(len(C))])
        x = lsq_linear(Am, np.r_[d[fit_v].ravel(), np.zeros(len(C))], bounds=(lo, hi)).x
        left = d - np.tensordot(x, C, 1)
        for z in ZONE_ORDER:
            res[k].setdefault(z, []).append(float(np.linalg.norm(left[Z == z], axis=1).mean() * 1000) if (Z == z).any() else np.nan)
        res[k].setdefault("_at_limit", []).append(int(((np.abs(x - lo) < 1e-6) & (lo != 0)).sum() + (np.abs(x - hi) < 1e-6).sum()))
json.dump(res, open(out_f, "w"), indent=0)
print(f"{'zone':16s}" + "".join(f"{k:>16s}" for k in res))
for z in ZONE_ORDER:
    print(f"{z:16s}" + "".join(f"{np.nanmedian(res[k][z]):8.2f} ({np.nanmax(res[k][z]):5.1f})" for k in res))
print("values at a limit per head, median:", {k: float(np.median(res[k]["_at_limit"])) for k in sets})

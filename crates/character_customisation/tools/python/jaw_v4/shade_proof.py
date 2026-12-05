"""Proofs and gaps of the broad shading reading. `shade_proof.py <scratch>` reads the pictures of `shade.py draw` in shade_k and shade_o."""
import sys, json, numpy as np
from shade import blur, angle
from draw import VIEWS
from parts import PARTS
from common import LEFT_OUT
from proof import VERDICTS

S = sys.argv[1]
H = sorted(f[:-4] for f in __import__("os").listdir(f"{S}/shade_k"))
PARTNAMES = {1: "chin", 2: "jaw to cheek", 3: "back of the jaw", 4: "under the chin", 5: "under the jaw", 6: "neck"}
VIEWNAMES = [v[0] for v in VIEWS]
load = lambda d, h: np.load(f"{S}/{d}/{h}.npz")
K = {h: load("shade_k", h) for h in H}; O = {h: load("shade_o", h) for h in H}
BK = {(h, v): blur(K[h][f"{v}_n"], K[h][f"{v}_p"]) for h in H for v in VIEWNAMES}
BO = {(h, v): blur(O[h][f"{v}_n"], O[h][f"{v}_p"]) for h in H for v in VIEWNAMES}
BM = {h: blur(K[h]["mirror_n"], K[h]["mirror_p"]) for h in H}


def part_gap(A, B, mask):
    return float(angle(A[mask], B[mask]).mean()) if mask.sum() > 50 else np.nan


rows = {}
for p, pn in PARTNAMES.items():
    gaps = {}
    for h in H:
        vals, wts = [], []
        for v in VIEWNAMES:
            m = (K[h][f"{v}_p"] == p) & (O[h][f"{v}_p"] >= 0)
            g = part_gap(BK[h, v], BO[h, v], m)
            if g == g: vals.append(g); wts.append(m.sum())
        gaps[h] = float(np.average(vals, weights=wts)) if vals else np.nan
    # noise: KOTOR against its own mirror image in the front view; identity: each head's mirror image against every head
    noise, best = [], 0
    for h in H:
        m = (K[h]["front_p"] == p) & (K[h]["mirror_p"] >= 0)
        noise.append(part_gap(BK[h, "front"], BM[h], m))
        d = [part_gap(BK[g, "front"], BM[h], (K[g]["front_p"] == p) & (K[h]["mirror_p"] >= 0)) for g in H]
        if np.isfinite(d).any() and H[int(np.nanargmin(d))] == h: best += 1
    spread = np.nanmedian([part_gap(BK[a, "front"], BK[b, "front"], (K[a]["front_p"] == p) & (K[b]["front_p"] >= 0)) for a in H[::3] for b in H[1::3] if a != b])
    g = np.array([gaps[h] for h in H])
    fail = np.nanmean([gaps[h] for h, x in VERDICTS.items() if x == "Fail"]); off = np.nanmean([gaps[h] for h, x in VERDICTS.items() if x == "Bit off"])
    print(f"{pn:16s} mirror noise {np.nanmedian(noise):5.1f} deg | between heads {spread:5.1f} | own mirror nearest {best}/{len(H)} | ours vs KOTOR median {np.nanmedian(g):5.1f} | Fail {fail:5.1f} | Bit off {off:5.1f}")
    rows[pn] = {"noise": float(np.nanmedian(noise)), "spread": float(spread), "own nearest": best, "gaps": gaps}
json.dump(rows, open(f"{S}/shade_readings.json", "w"), indent=1)

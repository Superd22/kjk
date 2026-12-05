"""A peak at the top of the skull: how far the top of the dome stands above a smooth bowl fitted to the dome below it.

What a person sees when it fails: the top of the head comes to a point, from the front or the side, where KOTOR's dome is round.
The skin is sampled every 1.5 mm over its triangles, in the head frame (mm). A quadratic height y = f(x, z) is fitted to the samples from
BAND[1] to BAND[0] mm under the highest point. The peak is the largest height of the samples above that bowl, over the top BAND[0] mm.
A round dome continues the bowl and reads near 0. KOTOR is read the same way, on its bald reference where it has one.

Usage: python -I skull_peak.py <makehuman_test dir> <out.json> <label>=<build dir> ...   env MARK (mm over KOTOR's own peak, 1.5)"""
import sys, os, json, numpy as np
sys.path.insert(0, sys.argv[1])
from skull_lib import *
from skull_measure import kotor_surface
BAND = (6.0, 25.0)
MARK = float(os.environ.get("MARK", "1.5"))
HID = u8("hidden").astype(bool)


def peak(v, t):
    p, _ = sample(v, t, 1.5)
    top = p[:, 1].max()
    d = top - p[:, 1]
    ring, cap = p[(d >= BAND[0]) & (d <= BAND[1])], p[d < BAND[0]]
    A = lambda q: np.stack([np.ones(len(q)), q[:, 0], q[:, 2], q[:, 0] ** 2, q[:, 0] * q[:, 2], q[:, 2] ** 2], 1)
    c, *_ = np.linalg.lstsq(A(ring), ring[:, 1], rcond=None)
    r = cap[:, 1] - A(cap) @ c
    k = int(np.argmax(r))
    return float(r[k]), [round(float(x), 1) for x in cap[k]]


T = merged_tris()
T = T[~HID[T].any(1)]
out = {"kotor": {}}
for h in heads():
    kv, kt, _ = kotor_surface(h)
    out["kotor"][h] = peak(kv, kt)
for lab, d in (x.split("=", 1) for x in sys.argv[3:]):
    out[lab] = {h: peak(build(d, h), T) for h in heads()}
json.dump(out, open(sys.argv[2], "w"), indent=1)
K = out["kotor"]
print(f"kotor: peak median {np.median([v[0] for v in K.values()]):.2f} mm, max {max(v[0] for v in K.values()):.2f}")
for lab in out:
    if lab == "kotor":
        continue
    r = out[lab]
    bad = sorted(((r[h][0], h) for h in r if r[h][0] > K[h][0] + MARK), reverse=True)
    print(f"{lab}: peak median {np.median([v[0] for v in r.values()]):.2f} mm; heads flagged: " + "; ".join(f"{h} ({p:.1f} mm against KOTOR's {K[h][0]:.1f})" for p, h in bad))

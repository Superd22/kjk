"""Which named jaw sliders do the same job as a MakeHuman slider: compares their movements on the skin.

For each named jaw slider at its high end it prints the MakeHuman end that explains most of its movement (R2) and how much all of
MakeHuman's ends explain together, then five suspected pairs on the skin the named slider moves. A pair that looks alike here is only a
double if the solve without one of them reads as well (jaw_run.sh, with MH_DROP for a MakeHuman slider).

Usage: python -I jaw_pairs.py <a jaw_run.sh run folder, such as r_jq1>"""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
R = sys.argv[1]
jobs = json.load(open(f"{R}/jobs_resp.json"))
skin = u8("skin").astype(bool)
z = f32(f"{R}/resp/j0000.bin")
mv = {j["label"]: ((f32(f"{R}/resp/{j['name']}.bin") - z)[skin] * 1000) for j in jobs[1:]}
named = [l for l in mv if l.startswith("jaw__") and "pattern" not in l]
mh = [l for l in mv if l.startswith("mh_chin") or l.startswith("mh_neck") or l.startswith("mh_asym__Jaw")]
def fit(a, b):
    c = (a * b).sum() / (b * b).sum(); r = a - c * b
    return c, 1 - (r * r).sum() / (a * a).sum()
print("each named slider at its high end, the MakeHuman end that explains most of its movement (R2), and all MakeHuman ends together")
B = np.stack([mv[l].ravel() for l in mh], 1)
for a in named:
    A = mv[a].ravel()
    best = max(((fit(A, mv[b].ravel()), b) for b in mh), key=lambda x: x[0][1])
    x, *_ = np.linalg.lstsq(B, A, rcond=None); r2all = 1 - ((A - B @ x) ** 2).sum() / (A * A).sum()
    print(f"{a[5:-3]:38s} max {np.linalg.norm(mv[a],axis=1).max():5.1f} mm | best {best[1]:40s} c={best[0][0]:+.2f} R2={best[0][1]:.2f} | all MH R2={r2all:.2f}")

print()
print("the five suspected pairs, on the skin where the named slider moves more than 10% of its most")
P = [("Chin width", "mh_chin__Width"), ("Chin height", "mh_chin__Height"), ("Chin projection", "mh_chin__Prominent"), ("Neck side width", "mh_neck__Width"), ("Neck fullness", "mh_neck__Double")]
for a, b in P:
    A = mv[f"jaw__{a}__1"]; n = np.linalg.norm(A, axis=1); sup = n > 0.1 * n.max()
    for e in (-1, 1):
        Bm = mv[f"{b}__{e}"]; c, r2 = fit(A[sup].ravel(), Bm[sup].ravel())
        nb = np.linalg.norm(Bm, axis=1)
        cos = (A[sup] * Bm[sup]).sum() / np.linalg.norm(A[sup]) / np.linalg.norm(Bm[sup])
        print(f"{a:18s} vs {b} {e:+d}: cosine {cos:+.2f}, R2 {r2:.2f}; share of the MakeHuman movement inside the named slider's support {(nb[sup]**2).sum()/(nb**2).sum():.2f}")

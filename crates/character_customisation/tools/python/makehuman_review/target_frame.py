import json, os, sys
import numpy as np
LF = os.path.expanduser("~/.claude/tools/likeness-fit")
sys.path.insert(0, LF)
from head import Head
D = os.path.expanduser("~/.claude/tools/likeness-fit-data/")
h = Head(D + "likeness")
first = np.frombuffer(open(D + "sliders/input/first.bin", "rb").read(), dtype="<u4")
base = np.frombuffer(open(D + "sliders/input/base.bin", "rb").read(), dtype="<f8").reshape(-1, 3)
skin = np.frombuffer(open(D + "sliders/input/skin.bin", "rb").read(), dtype="u1").astype(bool)
mh_avg = h.deform(h.target_weights(np.zeros(len(h.modifiers)), 0.5, 0.0, (1/3, 1/3, 1/3)))

def sim(a, b):
    """Scale, rotation and shift that best map a onto b (Umeyama)."""
    ca, cb = a.mean(0), b.mean(0)
    A, B = a - ca, b - cb
    U, S, Vt = np.linalg.svd(B.T @ A)
    d = np.sign(np.linalg.det(U @ Vt))
    E = np.diag([1, 1, d])
    R = U @ E @ Vt
    s = (S * np.diag(E)).sum() / (A ** 2).sum()
    return s, R, cb - s * ca @ R.T

face = first[skin[first] & (base[first, 1] > 0.62)]
for name, src in (("raw MakeHuman base mesh (head.json pos)", h.base), ("MakeHuman average head as kotor_fit.py builds it (gender 0.5, age 0)", mh_avg)):
    s, R, t = sim(src[face], base[face])
    ang = np.degrees(np.arccos(np.clip((np.trace(R) - 1) / 2, -1, 1)))
    print(f"{name} onto the current base: scale {s:.4f}, rotation {ang:.2f} degrees, shift {1000*t[0]:+.1f} {1000*t[1]:+.1f} {1000*t[2]:+.1f} mm")
    ec = h.eye_centres(src)
    print(f"  eye centres {1000*(ec['L'][0]-ec['R'][0]):.1f} mm apart, height of the kept skin {1000*np.ptp(src[face,1]):.1f} mm")
ec = h.eye_centres(base)
print(f"current base: eye centres {1000*(ec['L'][0]-ec['R'][0]):.1f} mm apart, height of the kept skin {1000*np.ptp(base[face,1]):.1f} mm, left eye x {1000*ec['L'][0]:+.1f} mm")
print("MakeHuman's left eye (joint-l-eye) x on the raw mesh", round(1000 * h.eye_centres(h.base)['L'][0], 1), "mm")
i = h.by_name["nose-scale-horiz-decr-incr"]
d = h.dense(h.modifiers[i]["pos"])
print("dense() returns", d.shape, d.dtype, "; nose width increase at 1.0 moves", (np.linalg.norm(d, axis=1) > 1e-6).sum(), "vertices, at most", round(1000*np.linalg.norm(d, axis=1).max(), 2), "mm")

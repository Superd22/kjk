"""KOTOR's meshes subdivided flat: every triangle split in four at its edges' midpoints, once and twice, so the skin keeps KOTOR's raw
surface and its edges, and only gains points for the cuts. `k1all` and `k2all` from `zone_kotor` are smoothing subdivisions, which lie up
to 2 mm off the raw skin at edges. `flat.py <scratch>` writes `<scratch>/flat/` with `k0` linked and `k1all` and `k2all` flat, so that
every tool runs on it unchanged with `<scratch>/flat` as its scratch folder."""
import sys, os, numpy as np
from common import obj


def split(v, t):
    e = np.sort(np.r_[t[:, [0, 1]], t[:, [1, 2]], t[:, [2, 0]]], 1)
    u, inv = np.unique(e, axis=0, return_inverse=True)
    m = len(v) + inv.reshape(3, -1).T
    v = np.r_[v, (v[u[:, 0]] + v[u[:, 1]]) / 2]
    a, b, c = t.T; ab, bc, ca = m.T
    return v, np.r_[np.c_[a, ab, ca], np.c_[ab, b, bc], np.c_[ca, bc, c], np.c_[ab, bc, ca]]


def write(path, v, t):
    with open(path, "w") as f:
        f.write("".join(f"v {x:.5f} {y:.5f} {z:.5f}\n" for x, y, z in v))
        f.write("".join(f"f {a + 1} {b + 1} {c + 1}\n" for a, b, c in t))


if __name__ == "__main__":
    S = sys.argv[1]; F = f"{S}/flat"
    for k in ("k1all", "k2all"): os.makedirs(f"{F}/{k}", exist_ok=True)
    if not os.path.exists(f"{F}/k0"): os.symlink(os.path.realpath(f"{S}/k0"), f"{F}/k0")
    for name in sorted(os.listdir(f"{S}/k0")):
        v, t = obj(f"{S}/k0/{name}")
        v1, t1 = split(v, t); write(f"{F}/k1all/{name}", v1, t1)
        v2, t2 = split(v1, t1); write(f"{F}/k2all/{name}", v2, t2)
    print(len(os.listdir(f"{F}/k2all")), "heads")

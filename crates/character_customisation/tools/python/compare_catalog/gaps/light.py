"""Dark lines in viewer 2's game light, in the three zones of relief.py: the brow, the root of the nose and the skin under the nose (registry
gap 9, second try).

What a person sees when it fails: a dark line along the brow (Male A6 in viewer 2), a dark band across the root of the nose (Bastila), or a
small ridge under the nose (Male A6).

The skin is sampled every 0.7 mm with smooth normals (each vertex's normal is the area-weighted mean of its triangles', and a sample's
normal mixes its triangle's three), on KOTOR's raw face mesh and on the viewer's own mesh of our build. Each sample is shaded with the
viewer's "In game" light: a sky light (white above, 0x444444 below, 0.75) and one key light (0.75) from (-0.5, 0.6, 1.0), diffuse only.
- "brow line" and "nose root": the zone's middle brightness minus its 5th percentile, so a dark line or band reads high.
- "under the nose": the 95th percentile minus the 5th, so a ridge's light and dark sides read high.
The zones, the place of our face and the two marks are relief.py's. A head is ranked by its reading minus its KOTOR head's.

Usage: python -I light.py <label=build dir> ...   env OUT (json), PROOF=1"""
import json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from relief import *

SKY, GROUND, HEMI = 1.0, 0x44 / 255, 0.75
KEY = np.array([-0.5, 0.6, 1.0]) / np.linalg.norm([-0.5, 0.6, 1.0])
KEY_I = 0.75


def vnormals(v, t):
    n = np.zeros_like(v)
    fn = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    for k in range(3):
        np.add.at(n, t[:, k], fn)
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-12)


def shade(n):
    up = (n[:, 1] + 1) / 2
    return HEMI * (GROUND + (SKY - GROUND) * up) + KEY_I * np.clip(n @ KEY, 0, None)


def light(v, t, L):
    B = boxes(L)
    lo = min(b[1][0] for b in B.values()) - 5
    hi = max(b[1][1] for b in B.values()) + 5
    vn = vnormals(v, t)
    keep = ((v[t][:, :, 1] > lo) & (v[t][:, :, 1] < hi) & (np.abs(v[t][:, :, 0]) < 55) & (v[t][:, :, 2] > -40)).any(1)
    t = t[keep]
    P, N = [], []
    for a, b, c in t:
        e = max(np.linalg.norm(v[b] - v[a]), np.linalg.norm(v[c] - v[b]), np.linalg.norm(v[a] - v[c]))
        k = max(1, int(np.ceil(e / STEP)))
        u, w = np.meshgrid(np.arange(k + 1), np.arange(k + 1))
        m = u + w <= k
        u, w = u[m] / k, w[m] / k
        P.append(v[a] + u[:, None] * (v[b] - v[a]) + w[:, None] * (v[c] - v[a]))
        N.append((1 - u - w)[:, None] * vn[a] + u[:, None] * vn[b] + w[:, None] * vn[c])
    p, n = np.concatenate(P), np.concatenate(N)
    n /= np.linalg.norm(n, axis=1, keepdims=True) + 1e-12
    # only skin facing the camera in front of the face shows in the close-ups
    front = n[:, 2] > FRONT
    s = shade(n)
    out = {}
    for z, ((x0, x1), (y0, y1), _) in B.items():
        ax = np.abs(p[:, 0])
        m = front & (ax >= x0) & (ax <= x1) & (p[:, 1] >= y0) & (p[:, 1] <= y1)
        out[z] = {"left": s[m & (p[:, 0] > 0)].tolist(), "right": s[m & (p[:, 0] <= 0)].tolist()}
    return out


def lscore(vals, zone):
    r = np.asarray(vals, float)
    if len(r) < 20:
        return None
    if zone == "under the nose":
        return float(np.percentile(r, 95) - np.percentile(r, 5))
    return float(np.median(r) - np.percentile(r, 5))


def k_one(h):
    v, t = kotor(h)
    return light(v, t, landmarks(h))


def o_one(args):
    d, h, up, fw = args
    v, t = build_full(d, h)
    L = {k: (None if p is None else [p[0], p[1] + up, p[2] + fw]) for k, p in landmarks(h).items()}
    return light(v, t, L)


def main():
    names = heads()
    from multiprocessing import Pool
    f = os.path.join(CAT, "_kotor", "light_kotor.json")
    if os.path.exists(f):
        K = json.load(open(f))
    else:
        with Pool(8) as pool:
            Kl = dict(zip(names, pool.map(k_one, names)))
        S = {h: {z: lscore(Kl[h][z]["left"] + Kl[h][z]["right"], z) for z in ZONES} for h in names}
        noise = {h: {z: (lambda a, b: None if a is None or b is None else abs(a - b))(lscore(Kl[h][z]["left"], z), lscore(Kl[h][z]["right"], z)) for z in ZONES} for h in names}
        pairs = {z: [abs(S[a][z] - S[b][z]) for a in names for b in names if a != b and S[a][z] is not None and S[b][z] is not None] for z in ZONES}
        K = {"score": S, "noise": noise, "pairs": pairs}
        json.dump(K, open(f, "w"))
    S = K["score"]
    BR = broken_marks(K["pairs"])
    med = lambda v: float(np.median([x for x in v if x is not None]))
    print("KOTOR per zone, median: reading, noise (left half against right half), broken mark")
    for z in ZONES:
        print(f"  {z:16s} {med([S[h][z] for h in names]):.3f}   {med([K['noise'][h][z] for h in names]):.3f}   {BR[z]:.3f}")
    out = {}
    for arg in sys.argv[1:]:
        lab, d = arg.split("=", 1)
        P = places(d, names)
        with Pool(8) as pool:
            Ol = dict(zip(names, pool.map(o_one, [(d, h, *P[h]) for h in names])))
        R = {h: {z: (lambda s: None if s is None or S[h][z] is None else s - S[h][z])(lscore(Ol[h][z]["left"] + Ol[h][z]["right"], z)) for z in ZONES} for h in names}
        out[lab] = R
        print(f"{lab}:")
        for z, h in (("brow line", "pmha06"), ("nose root", "p_bastilah"), ("under the nose", "pmha06")):
            order = sorted((x for x in names if R[x][z] is not None), key=lambda x: -R[x][z])
            print(f"  {z:16s} {h} ranks {order.index(h) + 1} of {len(order)} ({R[h][z]:+.3f}); top: " + ", ".join(f"{x} {R[x][z]:+.3f}" for x in order[:6]))
    if os.environ.get("OUT"):
        json.dump(out, open(os.environ["OUT"], "w"))


if __name__ == "__main__":
    main()

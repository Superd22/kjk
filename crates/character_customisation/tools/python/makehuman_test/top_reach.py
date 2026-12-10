"""How far our skin lies from KOTOR's raw skin by height above the eyes' line, on the front of the head within 45 mm of the middle, below
each head's hairline: the old chain's reach.py (top_v4) with HAIRLINE=link9/hairline, read on viewer builds (mhbuild.mjs folders).
KOTOR's raw skin is jaw_v4_scratch/k0, sampled every 0.7 mm; ours is the brow's split mesh (top_lib.py), sampled every 0.5 mm. Heads with
no hairline file are left out, as reach.py leaves them out. Each cell is the median over the heads of each head's median, in mm.

Usage: python -I top_reach.py name=<build dir>[:<brow set>:<brow dir>] ...   (the brow set and its folder give the split's extras;
top23h in sliders/web/brow by default)"""
import json, os, sys
import numpy as np
from scipy.spatial import cKDTree
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

K0 = os.path.join(DATA, "jaw_v4_scratch", "k0")
HL = os.path.join(DATA, "top_face_v4_inputs", "link9", "hairline")
BANDS = [(0, 20), (20, 40), (40, 50), (50, 60), (60, 70), (70, 78), (78, 85), (85, 95)]


def objf(p):
    v, t = [], []
    for l in open(need(p)):
        if l.startswith("v "):
            v.append([float(x) for x in l.split()[1:4]])
        elif l.startswith("f "):
            t.append([int(x.split("/")[0]) - 1 for x in l.split()[1:4]])
    return np.array(v), np.array(t)


def sample(v, t, step):
    out = []
    for a, b, c in v[t]:
        e = max(np.linalg.norm(b - a), np.linalg.norm(c - b), np.linalg.norm(a - c))
        k = max(1, int(np.ceil(e / step)))
        u, w = np.meshgrid(np.arange(k + 1), np.arange(k + 1))
        m = u + w <= k
        u, w = u[m] / k, w[m] / k
        out.append(a + u[:, None] * (b - a) + w[:, None] * (c - a))
    return np.concatenate(out)


srcs = []
for a in sys.argv[1:]:
    n, rest = a.split("=", 1)
    parts = rest.split(":")
    srcs.append((n, parts[0], parts[1] if len(parts) > 1 else "top23h", parts[2] if len(parts) > 2 else os.path.join(WEB, "brow")))
res = {n: {b: [] for b in BANDS} for n, *_ in srcs}
import importlib
for n, bdir, tset, tdir in srcs:
    os.environ["TOPSET"], os.environ["TOPDIR"] = tset, tdir
    import top_lib
    importlib.reload(top_lib)
    TR = top_lib.triangles()
    TR = TR[~top_lib.HIDDEN[TR].any(1)]
    bm = json.load(open(need(os.path.join(bdir, "meta.json"))))
    km = [f"{m['feature']}:{m['name']}" for m in bm["meta"]]
    for h in top_lib.THEADS:
        hf = os.path.join(HL, f"{h}.json")
        if not os.path.exists(hf):
            continue
        kv, kt = objf(os.path.join(K0, f"{h}_kotor.obj"))
        c = kv[kt].mean(1)
        Kp = sample(kv, kt[(c[:, 2] > 0) & (np.abs(c[:, 0]) < 45) & (c[:, 1] > -5)], 0.7)
        j = json.load(open(hf))
        if j["x"]:
            Kp = Kp[Kp[:, 1] <= np.interp(Kp[:, 0], j["x"], j["y"])]
        v = top_lib.ext_all(f32(os.path.join(bdir, f"{h}.bin")), top_lib.extra_for(dict(zip(km, bm["values"][h]))))
        tree = cKDTree(sample(v, TR[v[TR].mean(1)[:, 2] > -20], 0.5))
        for lo, hi in BANDS:
            P = Kp[(Kp[:, 1] >= lo) & (Kp[:, 1] < hi)]
            if len(P) < 20:
                continue
            res[n][(lo, hi)].append(np.median(tree.query(P)[0]))
names = [s[0] for s in srcs]
print("| Height (mm) | " + " | ".join(names) + " | Heads |")
print("|---" * (len(names) + 2) + "|")
for b in BANDS:
    print(f"| {b[0]} to {b[1]} | " + " | ".join(f"{np.median(res[n][b]):.2f}" if res[n][b] else "" for n in names) + f" | {len(res[names[0]][b])} |")

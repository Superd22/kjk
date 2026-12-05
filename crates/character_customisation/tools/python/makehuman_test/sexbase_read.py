"""The sex-base test, step 4: each build's gap to KOTOR's surface, per head and per zone, for sets built with mhbuild.mjs.

The gap is the one sexbase_solve.py makes small: the root mean square, along KOTOR's normal, of the distance from each read vertex to KOTOR's
surface (a haired head's filled skull counts FILL_W). So it favours the solved sets, and the scorecard's readings are the fair test. The
zones are the base's eight face zones and the rest of the head (lib.zones).

Usage: python -I sexbase_read.py <out.json> <set name>=<build dir> ...
Prints, per set, the mean gap per zone, and per head whether the later sets are better, worse or the same as the first (by 0.1 mm)."""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skull_lib import *
from skull_measure import kotor_surface
from skull_solve_masks import FLAPS
from scipy.spatial import cKDTree

FILL_W = float(os.environ.get("FILL_W", "0.2"))
EYE_MM = float(os.environ.get("EYE_MM", "16"))
out_f = sys.argv[1]
sets = dict(a.split("=", 1) for a in sys.argv[2:])
T = merged_tris()
Z = np.array(zones())[first]
hid = u8("hidden").astype(bool)
skin = u8("skin").astype(bool)[first] & ~hid
for ring, inner in FLAPS:
    skin[inner] = False
names = heads()
res = {s: {} for s in sets}
for h in names:
    v, t, fl = kotor_surface(h)
    S = Surface(v, t, 0.7)
    c = np.array([0.0, -20.0, -70.0])
    S.n = S.n * np.sign(np.einsum("ij,ij->i", S.n, S.p - c))[:, None]
    fill = fl[cKDTree(v).query(S.p)[1]] if fl is not None else np.zeros(len(S.p), bool)
    eyes = LOCAL(head_array(h, "eyes").astype(float))
    for s, d in sets.items():
        P = build(d, h)
        sv = skin & (np.min([np.linalg.norm(P - e, axis=1) for e in eyes], 0) > EYE_MM)
        dist, i = S.tree.query(P[sv])
        g = np.einsum("ij,ij->i", S.n[i], P[sv] - S.p[i])
        w = np.where(fill[i], FILL_W, 1.0) * (dist < 12)
        zs = Z[sv]
        row = {"all": float(np.sqrt((w * g * g).sum() / w.sum()))}
        for zn in np.unique(zs):
            m = zs == zn
            if w[m].sum() > 0:
                row[str(zn)] = float(np.sqrt((w[m] * g[m] ** 2).sum() / w[m].sum()))
        res[s][h] = row
json.dump(res, open(out_f, "w"), indent=0)
first_set = list(sets)[0]
zn = sorted({k for s in res for h in res[s] for k in res[s][h]} - {"all"})
print("set".ljust(14), "all".rjust(6), *[z[:10].rjust(10) for z in zn])
for s in sets:
    print(s.ljust(14), f"{np.mean([res[s][h]['all'] for h in names]):6.2f}", *[f"{np.mean([res[s][h].get(z, np.nan) for h in names if z in res[s][h]]):10.2f}" for z in zn])
for s in list(sets)[1:]:
    d = {h: res[s][h]["all"] - res[first_set][h]["all"] for h in names}
    print(f"\n{s} against {first_set}: better {sum(x < -0.1 for x in d.values())}, worse {sum(x > 0.1 for x in d.values())}, same {sum(abs(x) <= 0.1 for x in d.values())}")

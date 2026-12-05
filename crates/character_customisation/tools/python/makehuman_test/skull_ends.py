"""The ends test of the skull's local sliders on the solved heads: each slider at its low and its high end on every head, with every other
value the head's own, read by skull_faults.py's mesh (turned triangles and crease rises over 45 degrees against the head with the skull's
sets at rest).

Usage: python -I skull_ends.py jobs <sliders.json> <values.json> <jobs.json>
       (then: PORT=8788 FULL=1 JOBS_SOLVED=1 QUERY=... JOBS=<jobs.json> node mhbuild.mjs <ends dir>)
       python -I skull_ends.py read <jobs.json> <ends dir> <rest dir> [out.json]"""
import json, os, sys
import numpy as np

if sys.argv[1] == "jobs":
    d = json.load(open(sys.argv[2])); v = json.load(open(sys.argv[3]))
    jobs = []
    for s in d["sliders"]:
        if s.get("fixed"):
            continue
        for end, x in (("low", s["low"]), ("high", s["high"])):
            for h in v:
                jobs.append({"name": f"{s['name'].replace(' ', '_')}__{end}__{h}", "head": h, "values": {**v[h], "skull_add:" + s["name"]: x}})
    json.dump(jobs, open(sys.argv[4], "w"))
    print(f"{len(jobs)} jobs")
    sys.exit(0)
jobs_f, edir, rdir = sys.argv[2:5]
sys.argv = ["x", edir, rdir]
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skull_lib import *
src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "skull_faults.py")).read().split("out = {}")[0]
exec(src.replace("os.path.dirname(os.path.abspath(__file__))", repr(os.path.dirname(os.path.abspath(__file__)))))
res, where = {}, {}
for j in json.load(open(jobs_f)):
    nm, end, h = j["name"].split("__")
    V = LOCAL(f32(os.path.join(edir, j["name"] + ".full.bin")))
    R = build_full(rdir, h)[0]
    n, nr = normals(V), normals(R)
    t = int(((n * nr).sum(1) < 0).sum())
    rise = angles(n) - angles(nr)
    r = res.setdefault((nm, end), [0, 0, 0, []])
    r[0] += t; r[1] += t > 0; r[2] += rise.max() > 45; r[3].append(float(rise.max()))
    for p in Vb[TT[PAIRS[rise > 45, 0]]].mean(1).round(-1):
        where.setdefault((nm, end), {}).setdefault(str(tuple(p.tolist())), 0)
        where[(nm, end)][str(tuple(p.tolist()))] += 1
out = {}
for (nm, end), r in res.items():
    top = sorted(where.get((nm, end), {}).items(), key=lambda x: -x[1])[:2]
    print(f"{nm.replace('_', ' '):18s} {end:4s}: turned {r[0]} on {r[1]} heads, crease rise over 45 degrees on {r[2]} heads, median rise "
          f"{np.median(r[3]):.0f} degrees" + (f"; where (mm, heads): {top}" if top else ""))
    out[f"{nm}:{end}"] = {"turned": r[0], "heads_turned": r[1], "heads_crease": r[2], "median_rise": float(np.median(r[3]))}
if len(sys.argv) > 3:
    pass

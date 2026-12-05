"""The ends test of the top of the face on the viewer's own mesh: each slider of the chosen features alone at the low and the high end of its
range, on a few heads with their eyes placed and every other slider of the sets at rest (a run's v_rest.json), read against the same head
at rest as top_vfaults.py reads (turned triangles and the largest crease rise, on the skin of top_mesh.region).

Usage: python -I top_ends.py <run dir of top_run.sh> <features, e.g. brow or mh_eyes> <out.json> [heads, default pmha02,pfha05]
env QUERY (the run's page options, required), PORT. MakeHuman's sliders are read at -1 and 1 (or 0 and 1)."""
import json, os, subprocess, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
from top_lib import LOCAL

R, feats_s, out_f = sys.argv[1:4]
feats = feats_s.split(",")
hs = (sys.argv[4] if len(sys.argv) > 4 else "pmha02,pfha05").split(",")
HERE = os.path.dirname(os.path.abspath(__file__))
rest = json.load(open(need(os.path.join(R, "v_rest.json"))))
meta = json.load(open(need(os.path.join(R, "b0", "meta.json"))))["meta"]
jobs = []
for h in hs:
    jobs.append({"name": f"{h}__zero", "head": h, "values": rest[h], "label": "zero"})
    for m in meta:
        if m["feature"] not in feats or m.get("fixed"):
            continue
        k = f"{m['feature']}:{m['name']}"
        lo, hi = (m["low"], m["high"]) if not m["feature"].startswith("mh") else ((-1.0 if m["low"] < 0 else 0.0), 1.0)
        for end, v in (("low", lo), ("high", hi)):
            if v == 0:
                continue
            jobs.append({"name": f"{h}__{len(jobs):04d}", "head": h, "values": {**rest[h], k: v}, "label": f"{k}__{end}__{v:.2f}"})
work = os.path.join(R, "ends_" + feats_s.replace(",", "_"))
os.makedirs(work, exist_ok=True)
jf = os.path.join(work, "jobs.json")
json.dump(jobs, open(jf, "w"))
# NOBUILD=1 reads the builds already there
if os.environ.get("NOBUILD") != "1":
    r = subprocess.run(["node", "mhbuild.mjs", work], cwd=HERE, env=dict(os.environ, JOBS=jf, FULL="1"), capture_output=True, text=True)
    if r.returncode:
        raise SystemExit(r.stderr)
from top_mesh import load, region, pairs, normals, angles
T, skin = load(work)


res = []
for h in hs:
    V0 = LOCAL(f32(os.path.join(work, f"{h}__zero.full.bin")))
    F = region(T, skin, V0)
    P = pairs(F)
    n0 = normals(V0, F)
    A0 = angles(n0, P)
    for j in jobs:
        if j["head"] != h or j["label"] == "zero":
            continue
        V = LOCAL(f32(os.path.join(work, j["name"] + ".full.bin")))
        n = normals(V, F)
        rise = angles(n, P) - A0
        k = int(np.argmax(rise))
        res.append({"head": h, "label": j["label"], "turned": int(((n * n0).sum(1) < 0).sum()), "crease": float(rise[k]),
                    "at": V0[F[P[k, 0]]].mean(0).round(1).tolist(), "peak": float(np.linalg.norm(V - V0, axis=1).max())})
json.dump(res, open(out_f, "w"), indent=1)
bad = [x for x in res if x["crease"] > 40 or x["turned"]]
print(f"{len(res)} ends on {len(hs)} heads; {len(bad)} crease by more than 40 degrees or turn a triangle")
for x in sorted(bad, key=lambda x: -x["crease"]):
    print(f"  {x['head']:8s} {x['label']:60s} crease {x['crease']:5.1f} at {x['at']}, turned {x['turned']}, peak {x['peak']:.1f} mm")
